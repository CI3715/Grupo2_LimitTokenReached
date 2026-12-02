use std::sync::Mutex;

use argon2::{
    Argon2,
    password_hash::{PasswordHash, PasswordHasher, PasswordVerifier, SaltString, rand_core::OsRng},
};
use chrono::Utc;
use rusqlite::{Connection, OptionalExtension, params};
use uuid::Uuid;

use crate::autenticacion_http::UsuarioHttp;
use crate::bd::{self, PERFIL_LEGADO_ID};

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

pub struct RepositorioPerfilesSqlite {
    conexion: Mutex<Connection>,
}

impl RepositorioPerfilesSqlite {
    pub fn new(conexion: Connection) -> Self {
        Self {
            conexion: Mutex::new(conexion),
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
                    params![id, usuario_auth_id, Utc::now().to_rfc3339()],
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

    fn guardar_perfil(
        conexion: &Connection,
        usuario: &UsuarioHttp,
        hash_contrasena: Option<&str>,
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
        let actualizado_en = Utc::now().to_rfc3339();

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
        let perfil_id = Self::guardar_perfil(&transaccion, usuario, Some(&hash_contrasena))?;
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
        let perfil_id = Self::guardar_perfil(&transaccion, usuario, None)?;
        guardar_meta(&transaccion, CLAVE_PERFIL_ACTIVO, &perfil_id)?;
        guardar_meta(&transaccion, CLAVE_SESION_LOCAL, "1")?;
        transaccion.commit().map_err(|e| e.to_string())?;
        Ok(perfil_id)
    }

    /// Verifica correo y contraseña contra el perfil local y activa la sesión
    /// sin depender del servidor.
    pub fn autenticar_local(
        &self,
        correo: &str,
        contrasena: &str,
    ) -> Result<UsuarioHttp, String> {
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
        let Some(perfil_id) =
            bd::obtener_perfil_activo(&conexion).map_err(|e| e.to_string())?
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

    pub fn obtener_persistir_sesion(&self) -> Result<bool, String> {
        let conexion = self.conexion.lock().map_err(|e| e.to_string())?;
        leer_meta_booleana(&conexion, CLAVE_PERSISTIR_SESION)
    }

    pub fn guardar_persistir_sesion(&self, valor: bool) -> Result<(), String> {
        let conexion = self.conexion.lock().map_err(|e| e.to_string())?;
        guardar_meta(
            &conexion,
            CLAVE_PERSISTIR_SESION,
            if valor { "1" } else { "0" },
        )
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
                let consulta = format!(
                    "UPDATE {tabla} SET perfil_id = ?1 WHERE perfil_id = ?2"
                );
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
