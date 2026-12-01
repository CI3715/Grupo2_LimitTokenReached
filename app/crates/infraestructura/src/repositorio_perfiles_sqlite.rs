use std::sync::Mutex;

use chrono::Utc;
use rusqlite::{Connection, OptionalExtension, params};
use uuid::Uuid;

use crate::bd::{self, PERFIL_LEGADO_ID};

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
