use std::collections::BTreeMap;

use aplicacion::puertos::{Reloj, RepositorioPresupuestos};
use chrono::NaiveDate;
use contrato::presupuesto::{
    DefinirPresupuestoRequest, EliminarPresupuestoRequest, PresupuestoDTO,
};
use rusqlite::{Connection, OptionalExtension, Transaction, params};
use serde_json::json;
use std::sync::Mutex;

use crate::bd;

pub struct RepositorioPresupuestosSqlite {
    conexion: Mutex<Connection>,
    reloj: Box<dyn Reloj>,
}

impl RepositorioPresupuestosSqlite {
    pub fn new(conexion: Connection) -> Self {
        Self::nuevo_con_reloj(conexion, Box::new(crate::RelojSistema))
    }

    pub fn nuevo_con_reloj(conexion: Connection, reloj: Box<dyn Reloj>) -> Self {
        Self {
            conexion: Mutex::new(conexion),
            reloj,
        }
    }

    fn validar_mes(mes: &str) -> Result<(), String> {
        let fecha = NaiveDate::parse_from_str(&format!("{mes}-01"), "%Y-%m-%d")
            .map_err(|_| "El mes debe tener el formato AAAA-MM.".to_string())?;
        if fecha.format("%Y-%m").to_string() != mes {
            return Err("El mes debe tener el formato AAAA-MM.".to_string());
        }
        Ok(())
    }

    fn leer_activos(
        conexion: &Connection,
        perfil_id: &str,
        mes: &str,
    ) -> Result<Vec<PresupuestoDTO>, String> {
        let mut consulta = conexion
            .prepare(
                "SELECT pe.evento_id, pe.categoria_id, c.nombre, pe.limite,
                        pe.umbral_porcentaje, pe.moneda_base, pe.mes,
                        pe.registrado_en, pe.accion
                 FROM presupuesto_evento pe
                 JOIN categoria c ON c.id = pe.categoria_id
                 WHERE pe.perfil_id = ?1
                   AND pe.mes <= ?2
                 ORDER BY pe.categoria_id, pe.mes, pe.registrado_en,
                          pe.dispositivo, pe.evento_id",
            )
            .map_err(|e| e.to_string())?;
        let filas = consulta
            .query_map(params![perfil_id, mes], |fila| {
                Ok((
                    fila.get::<_, String>(0)?,
                    fila.get::<_, String>(1)?,
                    fila.get::<_, String>(2)?,
                    fila.get::<_, Option<i64>>(3)?,
                    fila.get::<_, Option<i64>>(4)?,
                    fila.get::<_, Option<String>>(5)?,
                    fila.get::<_, String>(6)?,
                    fila.get::<_, String>(7)?,
                    fila.get::<_, String>(8)?,
                ))
            })
            .map_err(|e| e.to_string())?;

        let mut por_categoria = BTreeMap::new();
        for fila in filas {
            let fila = fila.map_err(|e| e.to_string())?;
            if fila.8 == "eliminar" {
                por_categoria.remove(&fila.1);
                continue;
            }
            let limite = fila
                .3
                .ok_or_else(|| format!("El presupuesto {} no tiene límite.", fila.0))?;
            let umbral = fila
                .4
                .ok_or_else(|| format!("El presupuesto {} no tiene umbral de aviso.", fila.0))?;
            let moneda_base = fila
                .5
                .ok_or_else(|| format!("El presupuesto {} no tiene moneda base.", fila.0))?;
            let umbral_porcentaje = u8::try_from(umbral)
                .map_err(|_| format!("El presupuesto {} tiene umbral inválido.", fila.0))?;
            por_categoria.insert(
                fila.1.clone(),
                PresupuestoDTO {
                    id: fila.0,
                    categoria_id: fila.1,
                    categoria_nombre: fila.2,
                    limite,
                    moneda_base,
                    umbral_porcentaje,
                    mes: fila.6,
                    creado_en: fila.7,
                },
            );
        }

        Ok(por_categoria.into_values().collect())
    }

    fn insertar_proyeccion(
        tx: &Transaction<'_>,
        evento_id: &str,
        perfil_id: &str,
        categoria_id: &str,
        mes: &str,
        accion: &str,
        limite: Option<i64>,
        umbral_porcentaje: Option<u8>,
        moneda_base: Option<&str>,
    ) -> Result<(), String> {
        let (registrado_en, dispositivo): (String, String) = tx
            .query_row(
                "SELECT registrado_en, dispositivo FROM eventos WHERE id = ?1",
                [evento_id],
                |fila| Ok((fila.get(0)?, fila.get(1)?)),
            )
            .map_err(|e| e.to_string())?;
        tx.execute(
            "INSERT INTO presupuesto_evento
             (evento_id, perfil_id, categoria_id, mes, accion, limite,
              umbral_porcentaje, moneda_base, registrado_en, dispositivo)
             VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10)",
            params![
                evento_id,
                perfil_id,
                categoria_id,
                mes,
                accion,
                limite,
                umbral_porcentaje,
                moneda_base,
                registrado_en,
                dispositivo,
            ],
        )
        .map_err(|e| e.to_string())?;
        Ok(())
    }
}

impl RepositorioPresupuestos for RepositorioPresupuestosSqlite {
    fn definir(
        &self,
        request: &DefinirPresupuestoRequest,
        moneda_base: &str,
    ) -> Result<PresupuestoDTO, String> {
        Self::validar_mes(&request.mes)?;
        if request.limite <= 0 {
            return Err("El límite debe ser mayor que cero.".to_string());
        }
        if !(1..=99).contains(&request.umbral_porcentaje) {
            return Err("El umbral debe estar entre 1% y 99%.".to_string());
        }
        let mut conexion = self.conexion.lock().map_err(|e| e.to_string())?;
        let tx = conexion.transaction().map_err(|e| e.to_string())?;
        let perfil_id = bd::exigir_perfil_activo(&tx)?;
        let categoria: Option<(String, i64)> = tx
            .query_row(
                "SELECT c.nombre, c.archivada
                 FROM categoria c
                 LEFT JOIN categoria_propietario cp ON cp.categoria_id = c.id
                 WHERE c.id = ?1 AND c.tipo = 'Gasto'
                   AND (cp.perfil_id IS NULL OR cp.perfil_id = ?2)",
                params![request.categoria_id, perfil_id],
                |fila| Ok((fila.get(0)?, fila.get(1)?)),
            )
            .optional()
            .map_err(|e| e.to_string())?;
        let (categoria_nombre, archivada) = categoria
            .ok_or_else(|| "El presupuesto requiere una categoría de gasto válida.".to_string())?;
        if archivada != 0 {
            return Err("No se puede presupuestar una categoría archivada.".to_string());
        }
        let moneda_base = moneda_base.trim().to_uppercase();
        let existe_moneda: bool = tx
            .query_row(
                "SELECT EXISTS(SELECT 1 FROM moneda WHERE codigo = ?1)",
                [&moneda_base],
                |fila| fila.get(0),
            )
            .map_err(|e| e.to_string())?;
        if !existe_moneda {
            return Err("La moneda base no existe en el catálogo.".to_string());
        }

        let evento_datos = json!({
            "categoria_id": request.categoria_id,
            "mes": request.mes,
            "limite": request.limite,
            "umbral_porcentaje": request.umbral_porcentaje,
            "moneda_base": moneda_base,
        });
        let evento_id = bd::insertar_evento(
            &tx,
            "PresupuestoDefinido",
            &evento_datos,
            self.reloj.as_ref(),
        )
        .map_err(|e| format!("No se pudo registrar el evento del presupuesto: {e}"))?;
        let creado_en: String = tx
            .query_row(
                "SELECT registrado_en FROM eventos WHERE id = ?1",
                [&evento_id],
                |fila| fila.get(0),
            )
            .map_err(|e| e.to_string())?;
        Self::insertar_proyeccion(
            &tx,
            &evento_id,
            &perfil_id,
            &request.categoria_id,
            &request.mes,
            "definir",
            Some(request.limite),
            Some(request.umbral_porcentaje),
            Some(&moneda_base),
        )?;
        tx.commit().map_err(|e| e.to_string())?;

        Ok(PresupuestoDTO {
            id: evento_id,
            categoria_id: request.categoria_id.clone(),
            categoria_nombre,
            limite: request.limite,
            moneda_base,
            umbral_porcentaje: request.umbral_porcentaje,
            mes: request.mes.clone(),
            creado_en,
        })
    }

    fn eliminar(&self, request: &EliminarPresupuestoRequest, mes: &str) -> Result<(), String> {
        Self::validar_mes(mes)?;
        let mut conexion = self.conexion.lock().map_err(|e| e.to_string())?;
        let tx = conexion.transaction().map_err(|e| e.to_string())?;
        let perfil_id = bd::exigir_perfil_activo(&tx)?;
        let activo = Self::leer_activos(&tx, &perfil_id, mes)?
            .into_iter()
            .find(|presupuesto| presupuesto.id == request.presupuesto_id)
            .ok_or_else(|| "El presupuesto ya no está activo para este mes.".to_string())?;
        let datos = json!({
            "categoria_id": activo.categoria_id,
            "mes": mes,
        });
        let evento_id =
            bd::insertar_evento(&tx, "PresupuestoEliminado", &datos, self.reloj.as_ref())
                .map_err(|e| format!("No se pudo registrar el evento de eliminación: {e}"))?;
        Self::insertar_proyeccion(
            &tx,
            &evento_id,
            &perfil_id,
            &activo.categoria_id,
            mes,
            "eliminar",
            None,
            None,
            None,
        )?;
        tx.commit().map_err(|e| e.to_string())
    }

    fn obtener_para_mes(&self, mes: &str) -> Result<Vec<PresupuestoDTO>, String> {
        Self::validar_mes(mes)?;
        let conexion = self.conexion.lock().map_err(|e| e.to_string())?;
        let perfil_id = bd::exigir_perfil_activo(&conexion)?;
        Self::leer_activos(&conexion, &perfil_id, mes)
    }
}
