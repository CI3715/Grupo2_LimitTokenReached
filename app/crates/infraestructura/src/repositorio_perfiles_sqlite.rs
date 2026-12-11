use std::collections::HashSet;
use std::sync::Mutex;

use argon2::{
    Argon2,
    password_hash::{PasswordHash, PasswordHasher, PasswordVerifier, SaltString, rand_core::OsRng},
};
use contrato::cuenta::{CuentaDTO, TipoCuentaDTO};
use rusqlite::{Connection, OptionalExtension, params};
use rust_decimal::Decimal;
use serde_json::Value;
use uuid::Uuid;

use crate::autenticacion_http::UsuarioHttp;
use crate::bd::{self, PERFIL_LEGADO_ID};
use aplicacion::puertos::Reloj;

const CLAVE_SESION_LOCAL: &str = "sesion_local";
const CLAVE_PERSISTIR_SESION: &str = "persistir_sesion";
const CLAVE_PERFIL_ACTIVO: &str = "perfil_activo";

fn hashear_contrasena(contrasena: &str) -> Result<String, String> {
    let sal = SaltString::generate(&mut OsRng);
    Argon2::default()
        .hash_password(contrasena.as_bytes(), &sal)
        .map(|hash| hash.to_string())
        .map_err(|_| "No se pudo proteger la contraseña local.".to_string())
}

fn contrasena_coincide(hash: &str, contrasena: &str) -> bool {
    PasswordHash::new(hash).is_ok_and(|hash| {
        Argon2::default()
            .verify_password(contrasena.as_bytes(), &hash)
            .is_ok()
    })
}

fn leer_meta(conexion: &Connection, clave: &str) -> Result<Option<String>, String> {
    conexion
        .query_row("SELECT valor FROM meta WHERE clave = ?1", [clave], |fila| {
            fila.get(0)
        })
        .optional()
        .map_err(|e| e.to_string())
}

fn guardar_meta(conexion: &Connection, clave: &str, valor: &str) -> Result<(), String> {
    conexion
        .execute(
            "INSERT INTO meta (clave, valor) VALUES (?1, ?2)
             ON CONFLICT(clave) DO UPDATE SET valor = excluded.valor",
            params![clave, valor],
        )
        .map(|_| ())
        .map_err(|e| e.to_string())
}

fn leer_meta_booleana(conexion: &Connection, clave: &str) -> Result<bool, String> {
    Ok(leer_meta(conexion, clave)?.as_deref() == Some("1"))
}

fn usuario_desde_fila(fila: &rusqlite::Row<'_>) -> rusqlite::Result<UsuarioHttp> {
    Ok(UsuarioHttp {
        id: fila.get(0)?,
        correo: fila.get(1)?,
        nombre_usuario: fila.get(2)?,
        nombre_visible: fila.get(3)?,
        fecha_alta: fila.get(4)?,
    })
}

fn perfil_autenticado(
    conexion: &Connection,
    perfil_id: &str,
) -> Result<Option<UsuarioHttp>, String> {
    conexion
        .query_row(
            "SELECT usuario_auth_id, correo, nombre_usuario, nombre_visible,
                    fecha_alta
             FROM perfiles_locales
             WHERE id = ?1
               AND usuario_auth_id IS NOT NULL
               AND correo IS NOT NULL
               AND nombre_usuario IS NOT NULL
               AND nombre_visible IS NOT NULL
               AND fecha_alta IS NOT NULL",
            [perfil_id],
            usuario_desde_fila,
        )
        .optional()
        .map_err(|e| e.to_string())
}

fn escalado_a_texto(valor: i64) -> String {
    Decimal::new(valor, 8).normalize().to_string()
}

fn tipo_cuenta_desde_texto(tipo: &str) -> TipoCuentaDTO {
    serde_json::from_str(&format!("\"{tipo}\"")).unwrap_or(TipoCuentaDTO::Efectivo)
}

fn registrar_revision(
    conexion: &Connection,
    perfil_id: &str,
    resultado: &str,
    reloj: &dyn Reloj,
) -> Result<(), String> {
    conexion
        .execute(
            "INSERT INTO revision_cuentas_default (perfil_id, revisada_en, resultado)
             VALUES (?1, ?2, ?3)
             ON CONFLICT(perfil_id) DO UPDATE SET
                 revisada_en = excluded.revisada_en,
                 resultado = excluded.resultado",
            params![perfil_id, reloj.ahora().to_rfc3339(), resultado],
        )
        .map(|_| ())
        .map_err(|e| e.to_string())
}

struct EventoLegado {
    id: String,
    tipo: String,
    datos: Value,
}

fn eventos_legado(conexion: &Connection) -> Result<Vec<EventoLegado>, String> {
    let mut consulta = conexion
        .prepare(
            "SELECT e.id, e.tipo, e.datos
             FROM eventos e
             LEFT JOIN evento_perfil ep ON ep.evento_id = e.id
             WHERE COALESCE(ep.perfil_id, ?1) = ?1
             ORDER BY e.registrado_en, e.dispositivo, e.id",
        )
        .map_err(|e| e.to_string())?;
    let filas = consulta
        .query_map([PERFIL_LEGADO_ID], |fila| {
            Ok((
                fila.get::<_, String>(0)?,
                fila.get::<_, String>(1)?,
                fila.get::<_, String>(2)?,
            ))
        })
        .map_err(|e| e.to_string())?;

    let mut eventos = Vec::new();
    for fila in filas {
        let (id, tipo, crudo) = fila.map_err(|e| e.to_string())?;
        let datos = serde_json::from_str(&crudo)
            .map_err(|e| format!("El evento {id} tiene datos corruptos: {e}"))?;
        eventos.push(EventoLegado { id, tipo, datos });
    }
    Ok(eventos)
}

/// Destino de respaldo configurado por un perfil local.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DestinoRespaldoGuardado {
    pub tipo: String,
    pub ruta_o_url: String,
    pub ruta_llave_ssh: Option<String>,
    pub tiene_frase_llave: bool,
}

pub struct RepositorioPerfilesSqlite {
    conexion: Mutex<Connection>,
    reloj: Box<dyn Reloj>,
}

impl RepositorioPerfilesSqlite {
    pub fn new(conexion: Connection) -> Self {
        Self::nuevo_con_reloj(conexion, Box::new(crate::RelojSistema))
    }

    pub fn nuevo_con_reloj(conexion: Connection, reloj: Box<dyn Reloj>) -> Self {
        Self {
            conexion: Mutex::new(conexion),
            reloj,
        }
    }

    pub fn activar_usuario(&self, usuario_auth_id: &str) -> Result<String, String> {
        if usuario_auth_id.trim().is_empty() {
            return Err("El servidor no devolvió un identificador de usuario válido.".to_string());
        }

        let mut conexion = self.conexion.lock().map_err(|e| e.to_string())?;
        let transaccion = conexion.transaction().map_err(|e| e.to_string())?;
        let existente: Option<String> = transaccion
            .query_row(
                "SELECT id FROM perfiles_locales WHERE usuario_auth_id = ?1",
                [usuario_auth_id],
                |fila| fila.get(0),
            )
            .optional()
            .map_err(|e| e.to_string())?;

        let perfil_id = if let Some(id) = existente {
            id
        } else {
            let id = Uuid::new_v4().to_string();
            transaccion
                .execute(
                    "INSERT INTO perfiles_locales (id, usuario_auth_id, creado_en)
                     VALUES (?1, ?2, ?3)",
                    params![id, usuario_auth_id, self.reloj.ahora().to_rfc3339()],
                )
                .map_err(|e| e.to_string())?;
            id
        };

        transaccion
            .execute(
                "INSERT INTO meta (clave, valor) VALUES ('perfil_activo', ?1)
                 ON CONFLICT(clave) DO UPDATE SET valor = excluded.valor",
                [&perfil_id],
            )
            .map_err(|e| e.to_string())?;
        transaccion.commit().map_err(|e| e.to_string())?;
        Ok(perfil_id)
    }

    pub fn obtener_perfil_activo(&self) -> Result<Option<String>, String> {
        let conexion = self.conexion.lock().map_err(|e| e.to_string())?;
        bd::obtener_perfil_activo(&conexion).map_err(|e| e.to_string())
    }

    /// Devuelve el destino de respaldo del perfil activo. El perfil default
    /// también puede tener uno propio y nunca se comparte con otros perfiles.
    pub fn obtener_destino_respaldo(&self) -> Result<Option<DestinoRespaldoGuardado>, String> {
        let conexion = self.conexion.lock().map_err(|e| e.to_string())?;
        let perfil_id = bd::obtener_perfil_activo(&conexion)
            .map_err(|e| e.to_string())?
            .unwrap_or_else(|| PERFIL_LEGADO_ID.to_string());

        conexion
            .query_row(
                "SELECT tipo, ruta_o_url, ruta_llave_ssh, tiene_frase_llave
                 FROM destino_respaldo_perfil
                 WHERE perfil_id = ?1",
                [&perfil_id],
                |fila| {
                    Ok(DestinoRespaldoGuardado {
                        tipo: fila.get(0)?,
                        ruta_o_url: fila.get(1)?,
                        ruta_llave_ssh: fila.get(2)?,
                        tiene_frase_llave: fila.get::<_, i64>(3)? != 0,
                    })
                },
            )
            .optional()
            .map_err(|e| e.to_string())
    }

    /// Guarda el destino de respaldo del perfil activo. La frase de la llave
    /// SSH no se guarda en esta tabla: solo se registra si existe.
    pub fn guardar_destino_respaldo(
        &self,
        tipo: &str,
        ruta_o_url: &str,
        ruta_llave_ssh: Option<&str>,
        tiene_frase_llave: bool,
    ) -> Result<(), String> {
        let conexion = self.conexion.lock().map_err(|e| e.to_string())?;
        let perfil_id = bd::obtener_perfil_activo(&conexion)
            .map_err(|e| e.to_string())?
            .unwrap_or_else(|| PERFIL_LEGADO_ID.to_string());

        conexion
            .execute(
                "INSERT INTO destino_respaldo_perfil
                 (perfil_id, tipo, ruta_o_url, ruta_llave_ssh, tiene_frase_llave,
                  actualizado_en)
                 VALUES (?1, ?2, ?3, ?4, ?5, ?6)
                 ON CONFLICT(perfil_id) DO UPDATE SET
                     tipo = excluded.tipo,
                     ruta_o_url = excluded.ruta_o_url,
                     ruta_llave_ssh = excluded.ruta_llave_ssh,
                     tiene_frase_llave = excluded.tiene_frase_llave,
                     actualizado_en = excluded.actualizado_en",
                params![
                    perfil_id,
                    tipo,
                    ruta_o_url,
                    ruta_llave_ssh,
                    i64::from(tiene_frase_llave),
                    self.reloj.ahora().to_rfc3339(),
                ],
            )
            .map(|_| ())
            .map_err(|e| e.to_string())
    }

    fn guardar_perfil(
        conexion: &Connection,
        usuario: &UsuarioHttp,
        hash_contrasena: Option<&str>,
        reloj: &dyn Reloj,
    ) -> Result<String, String> {
        let existente: Option<String> = conexion
            .query_row(
                "SELECT id FROM perfiles_locales
                 WHERE usuario_auth_id = ?1
                    OR (correo IS NOT NULL AND lower(correo) = lower(?2))",
                params![usuario.id, usuario.correo],
                |fila| fila.get(0),
            )
            .optional()
            .map_err(|e| e.to_string())?;
        let actualizado_en = reloj.ahora().to_rfc3339();

        if let Some(perfil_id) = existente {
            conexion
                .execute(
                    "UPDATE perfiles_locales
                     SET usuario_auth_id = ?1,
                         correo = ?2,
                         nombre_usuario = ?3,
                         nombre_visible = ?4,
                         fecha_alta = ?5,
                         hash_contrasena = COALESCE(?6, hash_contrasena),
                         actualizado_en = ?7
                     WHERE id = ?8",
                    params![
                        usuario.id,
                        usuario.correo,
                        usuario.nombre_usuario,
                        usuario.nombre_visible,
                        usuario.fecha_alta,
                        hash_contrasena,
                        actualizado_en,
                        perfil_id,
                    ],
                )
                .map_err(|e| e.to_string())?;
            return Ok(perfil_id);
        }

        let perfil_id = Uuid::new_v4().to_string();
        conexion
            .execute(
                "INSERT INTO perfiles_locales
                 (id, usuario_auth_id, creado_en, correo, nombre_usuario,
                  nombre_visible, fecha_alta, hash_contrasena, actualizado_en)
                 VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?3)",
                params![
                    perfil_id,
                    usuario.id,
                    actualizado_en,
                    usuario.correo,
                    usuario.nombre_usuario,
                    usuario.nombre_visible,
                    usuario.fecha_alta,
                    hash_contrasena,
                ],
            )
            .map_err(|e| e.to_string())?;
        Ok(perfil_id)
    }

    /// Guarda la identidad y el verificador Argon2id tras un login online y
    /// deja la sesión local activa.
    pub fn guardar_sesion(
        &self,
        usuario: &UsuarioHttp,
        contrasena: &str,
    ) -> Result<String, String> {
        let hash_contrasena = hashear_contrasena(contrasena)?;
        let mut conexion = self.conexion.lock().map_err(|e| e.to_string())?;
        let transaccion = conexion.transaction().map_err(|e| e.to_string())?;
        let perfil_id = Self::guardar_perfil(
            &transaccion,
            usuario,
            Some(&hash_contrasena),
            self.reloj.as_ref(),
        )?;
        guardar_meta(&transaccion, CLAVE_PERFIL_ACTIVO, &perfil_id)?;
        guardar_meta(&transaccion, CLAVE_SESION_LOCAL, "1")?;
        transaccion.commit().map_err(|e| e.to_string())?;
        Ok(perfil_id)
    }

    /// Actualiza los datos del perfil con la respuesta del servidor sin tocar
    /// el verificador local ya guardado.
    pub fn sincronizar_perfil(&self, usuario: &UsuarioHttp) -> Result<String, String> {
        let mut conexion = self.conexion.lock().map_err(|e| e.to_string())?;
        let transaccion = conexion.transaction().map_err(|e| e.to_string())?;
        let perfil_id = Self::guardar_perfil(&transaccion, usuario, None, self.reloj.as_ref())?;
        guardar_meta(&transaccion, CLAVE_PERFIL_ACTIVO, &perfil_id)?;
        guardar_meta(&transaccion, CLAVE_SESION_LOCAL, "1")?;
        transaccion.commit().map_err(|e| e.to_string())?;
        Ok(perfil_id)
    }

    /// Verifica correo y contraseña contra el perfil local y activa la sesión
    /// sin depender del servidor.
    pub fn autenticar_local(&self, correo: &str, contrasena: &str) -> Result<UsuarioHttp, String> {
        let mut conexion = self.conexion.lock().map_err(|e| e.to_string())?;
        let transaccion = conexion.transaction().map_err(|e| e.to_string())?;
        let fila: Option<(String, UsuarioHttp, String)> = transaccion
            .query_row(
                "SELECT id, usuario_auth_id, correo, nombre_usuario,
                        nombre_visible, fecha_alta, hash_contrasena
                 FROM perfiles_locales
                 WHERE correo IS NOT NULL
                   AND lower(correo) = lower(?1)
                   AND usuario_auth_id IS NOT NULL
                   AND hash_contrasena IS NOT NULL
                   AND nombre_usuario IS NOT NULL
                   AND nombre_visible IS NOT NULL
                   AND fecha_alta IS NOT NULL",
                [correo],
                |fila| {
                    Ok((
                        fila.get(0)?,
                        UsuarioHttp {
                            id: fila.get(1)?,
                            correo: fila.get(2)?,
                            nombre_usuario: fila.get(3)?,
                            nombre_visible: fila.get(4)?,
                            fecha_alta: fila.get(5)?,
                        },
                        fila.get(6)?,
                    ))
                },
            )
            .optional()
            .map_err(|e| e.to_string())?;

        let Some((perfil_id, usuario, hash_contrasena)) = fila else {
            return Err(
                "No hay un inicio de sesión previo para este correo en este dispositivo. \
                 Conéctate al servidor para iniciar sesión por primera vez."
                    .to_string(),
            );
        };
        if !contrasena_coincide(&hash_contrasena, contrasena) {
            return Err("Correo o contraseña incorrectos.".to_string());
        }

        guardar_meta(&transaccion, CLAVE_PERFIL_ACTIVO, &perfil_id)?;
        guardar_meta(&transaccion, CLAVE_SESION_LOCAL, "1")?;
        transaccion.commit().map_err(|e| e.to_string())?;
        Ok(usuario)
    }

    /// Devuelve el perfil cacheado solo si hay una sesión local autenticada.
    pub fn perfil_local_autenticado(&self) -> Result<Option<UsuarioHttp>, String> {
        let conexion = self.conexion.lock().map_err(|e| e.to_string())?;
        if !leer_meta_booleana(&conexion, CLAVE_SESION_LOCAL)? {
            return Ok(None);
        }
        let Some(perfil_id) = bd::obtener_perfil_activo(&conexion).map_err(|e| e.to_string())?
        else {
            return Ok(None);
        };
        perfil_autenticado(&conexion, &perfil_id)
    }

    pub fn cerrar_sesion_local(&self) -> Result<(), String> {
        let mut conexion = self.conexion.lock().map_err(|e| e.to_string())?;
        let transaccion = conexion.transaction().map_err(|e| e.to_string())?;
        guardar_meta(&transaccion, CLAVE_SESION_LOCAL, "0")?;
        guardar_meta(&transaccion, CLAVE_PERFIL_ACTIVO, PERFIL_LEGADO_ID)?;
        transaccion.commit().map_err(|e| e.to_string())
    }

    /// Aplica la política de inicio: por defecto se vuelve al perfil default y
    /// se descarta la sesión local. Devuelve si la sesión debe conservarse.
    pub fn preparar_inicio(&self) -> Result<bool, String> {
        let mut conexion = self.conexion.lock().map_err(|e| e.to_string())?;
        let transaccion = conexion.transaction().map_err(|e| e.to_string())?;
        let persistir = leer_meta_booleana(&transaccion, CLAVE_PERSISTIR_SESION)?;
        if !persistir {
            guardar_meta(&transaccion, CLAVE_SESION_LOCAL, "0")?;
            guardar_meta(&transaccion, CLAVE_PERFIL_ACTIVO, PERFIL_LEGADO_ID)?;
        }
        transaccion.commit().map_err(|e| e.to_string())?;
        Ok(persistir)
    }

    /// Lista las cuentas que todavía pertenecen al perfil default. Son las que
    /// el usuario puede reclamar desde la ventana de adopción o desde el botón
    /// "Traer cuentas locales".
    pub fn listar_cuentas_default(&self) -> Result<Vec<CuentaDTO>, String> {
        let conexion = self.conexion.lock().map_err(|e| e.to_string())?;
        let perfil_id = bd::exigir_perfil_activo(&conexion)?;
        if perfil_id == PERFIL_LEGADO_ID {
            return Ok(Vec::new());
        }

        let mut consulta = conexion
            .prepare(
                "SELECT c.id, c.nombre, c.tipo, c.moneda_codigo, c.saldo,
                        c.creada_en, c.activa
                 FROM cuenta c
                 LEFT JOIN cuenta_propietario cp ON cp.cuenta_id = c.id
                 WHERE COALESCE(cp.perfil_id, ?1) = ?1
                 ORDER BY c.creada_en, c.id",
            )
            .map_err(|e| e.to_string())?;
        let filas = consulta
            .query_map([PERFIL_LEGADO_ID], |fila| {
                Ok(CuentaDTO {
                    id: fila.get(0)?,
                    nombre: fila.get(1)?,
                    tipo: tipo_cuenta_desde_texto(&fila.get::<_, String>(2)?),
                    moneda_codigo: fila.get(3)?,
                    saldo: escalado_a_texto(fila.get(4)?),
                    creada_en: fila.get(5)?,
                    activa: fila.get::<_, i64>(6)? != 0,
                })
            })
            .map_err(|e| e.to_string())?;

        let mut cuentas = Vec::new();
        for fila in filas {
            cuentas.push(fila.map_err(|e| e.to_string())?);
        }
        Ok(cuentas)
    }

    /// Indica si corresponde ofrecer automáticamente la ventana de adopción.
    /// Una vez registrada la decisión del perfil, no se vuelve a ofrecer sola.
    pub fn hay_cuentas_default_pendientes(&self) -> Result<bool, String> {
        let conexion = self.conexion.lock().map_err(|e| e.to_string())?;
        let perfil_id = bd::exigir_perfil_activo(&conexion)?;
        if perfil_id == PERFIL_LEGADO_ID {
            return Ok(false);
        }

        let ya_revisada: i64 = conexion
            .query_row(
                "SELECT EXISTS(
                    SELECT 1 FROM revision_cuentas_default WHERE perfil_id = ?1
                 )",
                [&perfil_id],
                |fila| fila.get(0),
            )
            .map_err(|e| e.to_string())?;
        if ya_revisada != 0 {
            return Ok(false);
        }

        let hay_default: i64 = conexion
            .query_row(
                "SELECT EXISTS(
                    SELECT 1
                    FROM cuenta c
                    LEFT JOIN cuenta_propietario cp ON cp.cuenta_id = c.id
                    WHERE COALESCE(cp.perfil_id, ?1) = ?1
                 )",
                [PERFIL_LEGADO_ID],
                |fila| fila.get(0),
            )
            .map_err(|e| e.to_string())?;
        Ok(hay_default != 0)
    }

    /// Registra que el usuario decidió no adoptar ninguna cuenta por ahora.
    pub fn omitir_cuentas_default(&self) -> Result<(), String> {
        let mut conexion = self.conexion.lock().map_err(|e| e.to_string())?;
        let transaccion = conexion.transaction().map_err(|e| e.to_string())?;
        let perfil_id = bd::exigir_perfil_activo(&transaccion)?;
        if perfil_id == PERFIL_LEGADO_ID {
            return Err("Inicia sesión con un usuario antes de omitir cuentas.".to_string());
        }
        registrar_revision(&transaccion, &perfil_id, "omitida", self.reloj.as_ref())?;
        transaccion.commit().map_err(|e| e.to_string())
    }

    /// Mueve al perfil activo las cuentas default seleccionadas y todo lo que
    /// de ellas depende: eventos, correcciones, categorías y presupuestos.
    /// Los grupos siguen siendo online: solo se reasigna la cuenta elegida en
    /// cada grupo.
    pub fn adoptar_cuentas_default(&self, cuenta_ids: &[String]) -> Result<(), String> {
        let mut conexion = self.conexion.lock().map_err(|e| e.to_string())?;
        let transaccion = conexion.transaction().map_err(|e| e.to_string())?;
        let perfil_id = bd::exigir_perfil_activo(&transaccion)?;
        if perfil_id == PERFIL_LEGADO_ID {
            return Err("Inicia sesión con un usuario antes de adoptar cuentas.".to_string());
        }

        let mut ids = Vec::new();
        let mut vistos = HashSet::new();
        for id in cuenta_ids {
            let id = id.trim();
            if !id.is_empty() && vistos.insert(id.to_string()) {
                ids.push(id.to_string());
            }
        }

        if ids.is_empty() {
            registrar_revision(&transaccion, &perfil_id, "omitida", self.reloj.as_ref())?;
            transaccion.commit().map_err(|e| e.to_string())?;
            return Ok(());
        }

        for id in &ids {
            let existe: i64 = transaccion
                .query_row("SELECT COUNT(*) FROM cuenta WHERE id = ?1", [id], |fila| {
                    fila.get(0)
                })
                .map_err(|e| e.to_string())?;
            if existe == 0 {
                return Err(format!("La cuenta {id} ya no existe."));
            }
            let propietario: Option<String> = transaccion
                .query_row(
                    "SELECT perfil_id FROM cuenta_propietario WHERE cuenta_id = ?1",
                    [id],
                    |fila| fila.get(0),
                )
                .optional()
                .map_err(|e| e.to_string())?;
            if propietario.as_deref().unwrap_or(PERFIL_LEGADO_ID) != PERFIL_LEGADO_ID {
                return Err(format!("La cuenta {id} ya pertenece a otro perfil."));
            }
        }

        let seleccionadas: HashSet<String> = ids.iter().cloned().collect();
        let eventos = eventos_legado(&transaccion)?;

        let mut eventos_mover = HashSet::new();
        let mut movimientos = HashSet::new();
        let mut categorias_usadas = HashSet::new();

        for evento in &eventos {
            match evento.tipo.as_str() {
                "CuentaCreada" | "CuentaRenombrada" | "CuentaArchivada" => {
                    if evento.datos["id"]
                        .as_str()
                        .is_some_and(|id| seleccionadas.contains(id))
                    {
                        eventos_mover.insert(evento.id.clone());
                    }
                }
                "MovimientoRegistrado" => {
                    if let Some(cuenta_id) = evento.datos["cuenta_id"].as_str()
                        && seleccionadas.contains(cuenta_id)
                    {
                        eventos_mover.insert(evento.id.clone());
                        if let Some(movimiento_id) = evento.datos["id"].as_str() {
                            movimientos.insert(movimiento_id.to_string());
                        }
                        if let Some(categoria_id) = evento.datos["categoria_id"].as_str() {
                            categorias_usadas.insert(categoria_id.to_string());
                        }
                    }
                }
                _ => {}
            }
        }

        // Las correcciones pueden no traer `cuenta_id`; en ese caso se vinculan
        // por el movimiento original. Los gastos de grupo se mueven con su
        // movimiento, aunque la sincronización de grupos siga siendo online.
        for evento in &eventos {
            match evento.tipo.as_str() {
                "MovimientoCorregido" => {
                    let cuenta_propia = evento.datos["cuenta_id"]
                        .as_str()
                        .is_some_and(|id| seleccionadas.contains(id));
                    let original = evento.datos["movimiento_original_id"]
                        .as_str()
                        .or_else(|| evento.datos["movimiento_id"].as_str())
                        .is_some_and(|id| movimientos.contains(id));
                    if cuenta_propia || original {
                        eventos_mover.insert(evento.id.clone());
                    }
                }
                "GastoDeGrupoAplicado" => {
                    if evento.datos["movimiento_id"]
                        .as_str()
                        .is_some_and(|id| movimientos.contains(id))
                    {
                        eventos_mover.insert(evento.id.clone());
                    }
                }
                _ => {}
            }
        }

        // Una categoría propia del perfil default que también usan cuentas que
        // se quedan no puede moverse sin ocultársela al perfil default.
        let mut categorias_compartidas = HashSet::new();
        for evento in &eventos {
            if evento.tipo != "MovimientoRegistrado" {
                continue;
            }
            let cuenta_id = evento.datos["cuenta_id"].as_str().unwrap_or_default();
            if seleccionadas.contains(cuenta_id) {
                continue;
            }
            if let Some(categoria_id) = evento.datos["categoria_id"].as_str()
                && categorias_usadas.contains(categoria_id)
            {
                categorias_compartidas.insert(categoria_id.to_string());
            }
        }
        for categoria_id in &categorias_compartidas {
            let propietario: Option<String> = transaccion
                .query_row(
                    "SELECT perfil_id FROM categoria_propietario WHERE categoria_id = ?1",
                    [categoria_id],
                    |fila| fila.get(0),
                )
                .optional()
                .map_err(|e| e.to_string())?;
            if propietario.as_deref() == Some(PERFIL_LEGADO_ID) {
                let nombre: String = transaccion
                    .query_row(
                        "SELECT nombre FROM categoria WHERE id = ?1",
                        [categoria_id],
                        |fila| fila.get(0),
                    )
                    .unwrap_or_else(|_| categoria_id.clone());
                return Err(format!(
                    "La categoría \"{nombre}\" se comparte con cuentas que no seleccionaste. \
                     Selecciona también esas cuentas o cambia esos movimientos de categoría."
                ));
            }
        }

        let categorias_movidas: HashSet<String> = categorias_usadas
            .difference(&categorias_compartidas)
            .cloned()
            .collect();
        for evento in &eventos {
            match evento.tipo.as_str() {
                "CategoriaCreada"
                | "CategoriaRenombrada"
                | "CategoriaArchivada"
                | "CategoriaDesarchivada" => {
                    if evento.datos["id"]
                        .as_str()
                        .is_some_and(|id| categorias_movidas.contains(id))
                    {
                        eventos_mover.insert(evento.id.clone());
                    }
                }
                "PresupuestoDefinido" | "PresupuestoEliminado" => {
                    if evento.datos["categoria_id"]
                        .as_str()
                        .is_some_and(|id| categorias_movidas.contains(id))
                    {
                        eventos_mover.insert(evento.id.clone());
                    }
                }
                _ => {}
            }
        }

        for cuenta_id in &ids {
            transaccion
                .execute(
                    "INSERT INTO cuenta_propietario (cuenta_id, perfil_id)
                     VALUES (?1, ?2)
                     ON CONFLICT(cuenta_id) DO UPDATE SET perfil_id = excluded.perfil_id",
                    params![cuenta_id, perfil_id],
                )
                .map_err(|e| e.to_string())?;
        }

        for categoria_id in &categorias_movidas {
            transaccion
                .execute(
                    "INSERT OR IGNORE INTO categoria_por_grupo
                     (perfil_id, grupo_id, categoria_id, actualizada_en)
                     SELECT ?1, grupo_id, categoria_id, actualizada_en
                     FROM categoria_por_grupo
                     WHERE perfil_id = ?2 AND categoria_id = ?3",
                    params![perfil_id, PERFIL_LEGADO_ID, categoria_id],
                )
                .map_err(|e| e.to_string())?;
            transaccion
                .execute(
                    "DELETE FROM categoria_por_grupo
                     WHERE perfil_id = ?1 AND categoria_id = ?2",
                    params![PERFIL_LEGADO_ID, categoria_id],
                )
                .map_err(|e| e.to_string())?;
        }

        for categoria_id in &categorias_movidas {
            transaccion
                .execute(
                    "UPDATE categoria_propietario
                     SET perfil_id = ?1
                     WHERE categoria_id = ?2 AND perfil_id = ?3",
                    params![perfil_id, categoria_id, PERFIL_LEGADO_ID],
                )
                .map_err(|e| e.to_string())?;
        }

        for evento_id in &eventos_mover {
            transaccion
                .execute(
                    "INSERT INTO evento_perfil (evento_id, perfil_id) VALUES (?1, ?2)
                     ON CONFLICT(evento_id) DO UPDATE SET perfil_id = excluded.perfil_id",
                    params![evento_id, perfil_id],
                )
                .map_err(|e| e.to_string())?;
            // Los presupuestos almacenan su perfil en la proyección; las
            // proyecciones de cuentas y movimientos derivan visibilidad del propietario.
            transaccion
                .execute(
                    "UPDATE presupuesto_evento SET perfil_id = ?1 WHERE evento_id = ?2",
                    params![perfil_id, evento_id],
                )
                .map_err(|e| e.to_string())?;
        }

        for cuenta_id in &ids {
            transaccion
                .execute(
                    "INSERT OR IGNORE INTO cuenta_por_grupo
                     (perfil_id, grupo_id, cuenta_id, moneda, actualizada_en)
                     SELECT ?1, grupo_id, cuenta_id, moneda, actualizada_en
                     FROM cuenta_por_grupo
                     WHERE perfil_id = ?2 AND cuenta_id = ?3",
                    params![perfil_id, PERFIL_LEGADO_ID, cuenta_id],
                )
                .map_err(|e| e.to_string())?;
            transaccion
                .execute(
                    "DELETE FROM cuenta_por_grupo
                     WHERE perfil_id = ?1 AND cuenta_id = ?2",
                    params![PERFIL_LEGADO_ID, cuenta_id],
                )
                .map_err(|e| e.to_string())?;
        }

        registrar_revision(&transaccion, &perfil_id, "adoptada", self.reloj.as_ref())?;
        transaccion.commit().map_err(|e| e.to_string())
    }

    pub fn hay_datos_heredados_pendientes(&self) -> Result<bool, String> {
        let conexion = self.conexion.lock().map_err(|e| e.to_string())?;
        let perfil_id = bd::exigir_perfil_activo(&conexion)?;
        if perfil_id == PERFIL_LEGADO_ID {
            return Ok(false);
        }

        conexion
            .query_row(
                "SELECT
                    NOT EXISTS (
                        SELECT 1 FROM decisiones_migracion_perfil
                        WHERE perfil_id = ?1
                    )
                    AND (
                        EXISTS (
                            SELECT 1 FROM cuenta_propietario
                            WHERE perfil_id = ?2
                        )
                        OR EXISTS (
                            SELECT 1 FROM categoria_propietario
                            WHERE perfil_id = ?2
                        )
                    )",
                params![perfil_id, PERFIL_LEGADO_ID],
                |fila| fila.get(0),
            )
            .map_err(|e| e.to_string())
    }

    pub fn resolver_datos_heredados(&self, asignar_al_perfil: bool) -> Result<(), String> {
        let mut conexion = self.conexion.lock().map_err(|e| e.to_string())?;
        let transaccion = conexion.transaction().map_err(|e| e.to_string())?;
        let perfil_id = bd::exigir_perfil_activo(&transaccion)?;
        if perfil_id == PERFIL_LEGADO_ID {
            return Err("Inicia sesión con un usuario antes de resolver la migración.".to_string());
        }

        let resultado = if asignar_al_perfil {
            for tabla in [
                "cuenta_propietario",
                "categoria_propietario",
                "evento_perfil",
            ] {
                let consulta = format!("UPDATE {tabla} SET perfil_id = ?1 WHERE perfil_id = ?2");
                transaccion
                    .execute(&consulta, params![perfil_id, PERFIL_LEGADO_ID])
                    .map_err(|e| e.to_string())?;
            }
            transaccion
                .execute(
                    "INSERT OR IGNORE INTO cuenta_por_grupo
                     (perfil_id, grupo_id, cuenta_id, moneda, actualizada_en)
                     SELECT ?1, grupo_id, cuenta_id, moneda, actualizada_en
                     FROM cuenta_por_grupo WHERE perfil_id = ?2",
                    params![perfil_id, PERFIL_LEGADO_ID],
                )
                .map_err(|e| e.to_string())?;
            transaccion
                .execute(
                    "DELETE FROM cuenta_por_grupo WHERE perfil_id = ?1",
                    [PERFIL_LEGADO_ID],
                )
                .map_err(|e| e.to_string())?;
            transaccion
                .execute(
                    "INSERT OR IGNORE INTO categoria_por_grupo
                     (perfil_id, grupo_id, categoria_id, actualizada_en)
                     SELECT ?1, grupo_id, categoria_id, actualizada_en
                     FROM categoria_por_grupo WHERE perfil_id = ?2",
                    params![perfil_id, PERFIL_LEGADO_ID],
                )
                .map_err(|e| e.to_string())?;
            transaccion
                .execute(
                    "DELETE FROM categoria_por_grupo WHERE perfil_id = ?1",
                    [PERFIL_LEGADO_ID],
                )
                .map_err(|e| e.to_string())?;
            "asignada"
        } else {
            "conservada"
        };

        transaccion
            .execute(
                "INSERT INTO decisiones_migracion_perfil (perfil_id, resultado)
                 VALUES (?1, ?2)
                 ON CONFLICT(perfil_id) DO UPDATE SET resultado = excluded.resultado",
                params![perfil_id, resultado],
            )
            .map_err(|e| e.to_string())?;
        transaccion.commit().map_err(|e| e.to_string())
    }
}
