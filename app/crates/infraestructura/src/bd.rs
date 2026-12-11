use aplicacion::puertos::Reloj;
use rusqlite::Connection;
use rusqlite::OptionalExtension;
use std::{path::Path, sync::Mutex};
use uuid::Uuid;

//Las migraciones deben aplicarse siempre EN ORDEN

const MIGRACIONES: &[&str] = &[
    include_str!("../migrations/001_events.sql"),
    include_str!("../migrations/002_bd_v1.sql"),
    include_str!("../migrations/003_movements.sql"),
    include_str!("../migrations/004_categoria_unica.sql"),
    include_str!("../migrations/005_tasas_cambio.sql"),
    include_str!("../migrations/006_tasas_y_saldos_historicos.sql"),
    include_str!("../migrations/007_eliminacion_tasas.sql"),
    include_str!("../migrations/008_decimales_moneda.sql"),
    include_str!("../migrations/009_correcion_decimales_USDT.sql"),
    include_str!("../migrations/010_corregir_direccion_tasas.sql"),
    include_str!("../migrations/011_orden_ajustes.sql"),
    include_str!("../migrations/012_sincronizacion_grupos.sql"),
    include_str!("../migrations/013_montos_enteros_escalados.sql"),
    include_str!("../migrations/014_eventos_y_dispositivo.sql"),
    include_str!("../migrations/015_perfiles_locales.sql"),
    include_str!("../migrations/016_presupuestos.sql"),
    include_str!("../migrations/017_credenciales_locales.sql"),
    include_str!("../migrations/018_jerarquia_categorias.sql"),
    include_str!("../migrations/019_categoria_por_grupo.sql"),
    include_str!("../migrations/020_categoria_por_padre.sql"),
    include_str!("../migrations/021_sync_por_perfil.sql"),
    include_str!("../migrations/022_respaldo_por_perfil.sql"),
];

pub struct BaseDatos(pub Mutex<Connection>);

/// Devuelve el id único de este dispositivo; lo crea en `meta` la primera vez.
pub fn obtener_o_crear_dispositivo_id(conn: &Connection) -> Result<String, rusqlite::Error> {
    let existente: Option<String> = conn
        .query_row(
            "SELECT valor FROM meta WHERE clave = 'dispositivo'",
            [],
            |f| f.get(0),
        )
        .optional()?;

    if let Some(id) = existente {
        return Ok(id);
    }
    let nuevo = Uuid::new_v4().to_string();
    conn.execute(
        "INSERT INTO meta (clave, valor) VALUES ('dispositivo', ?1)",
        [&nuevo],
    )?;
    Ok(nuevo)
}

pub const PERFIL_LEGADO_ID: &str = "perfil-legado";

pub fn obtener_perfil_activo(conn: &Connection) -> Result<Option<String>, rusqlite::Error> {
    conn.query_row(
        "SELECT valor FROM meta WHERE clave = 'perfil_activo'",
        [],
        |fila| fila.get(0),
    )
    .optional()
}

pub fn exigir_perfil_activo(conn: &Connection) -> Result<String, String> {
    obtener_perfil_activo(conn)
        .map_err(|e| e.to_string())?
        .ok_or_else(|| "Inicia sesión para acceder a tus datos locales.".to_string())
}

pub fn insertar_perfil_evento(conn: &Connection, evento_id: &str) -> Result<(), rusqlite::Error> {
    let perfil_id = obtener_perfil_activo(conn)?.unwrap_or_else(|| PERFIL_LEGADO_ID.to_string());
    conn.execute(
        "INSERT OR IGNORE INTO evento_perfil (evento_id, perfil_id) VALUES (?1, ?2)",
        (evento_id, perfil_id),
    )?;
    Ok(())
}

pub fn perfil_de_evento(conn: &Connection, evento_id: &str) -> Result<String, String> {
    conn.query_row(
        "SELECT perfil_id FROM evento_perfil WHERE evento_id = ?1",
        [evento_id],
        |fila| fila.get(0),
    )
    .optional()
    .map(|perfil| perfil.unwrap_or_else(|| PERFIL_LEGADO_ID.to_string()))
    .map_err(|e| e.to_string())
}

pub fn propietario_de_cuenta(
    conn: &Connection,
    cuenta_id: &str,
) -> Result<Option<String>, rusqlite::Error> {
    conn.query_row(
        "SELECT perfil_id FROM cuenta_propietario WHERE cuenta_id = ?1",
        [cuenta_id],
        |fila| fila.get(0),
    )
    .optional()
}

pub fn cuenta_pertenece_a_perfil(
    conn: &Connection,
    cuenta_id: &str,
    perfil_id: &str,
) -> Result<bool, rusqlite::Error> {
    let propietario = propietario_de_cuenta(conn, cuenta_id)?;
    Ok(propietario.as_deref() == Some(perfil_id)
        || (propietario.is_none() && perfil_id == PERFIL_LEGADO_ID))
}

pub fn categoria_visible_para_perfil(
    conn: &Connection,
    categoria_id: &str,
    perfil_id: &str,
) -> Result<bool, rusqlite::Error> {
    let propietario: Option<String> = conn
        .query_row(
            "SELECT perfil_id FROM categoria_propietario WHERE categoria_id = ?1",
            [categoria_id],
            |fila| fila.get(0),
        )
        .optional()?;
    Ok(propietario.as_deref().map_or(true, |id| id == perfil_id))
}

fn id_dispositivo(conn: &Connection) -> Result<String, rusqlite::Error> {
    obtener_o_crear_dispositivo_id(conn)
}

/// Registra un evento nuevo generado localmente y devuelve su id.
pub fn insertar_evento(
    conn: &Connection,
    tipo: &str,
    datos: &serde_json::Value,
    reloj: &dyn Reloj,
) -> Result<String, rusqlite::Error> {
    let id = Uuid::new_v4().to_string();
    let registrado_en = reloj.ahora().to_rfc3339();
    let dispositivo = id_dispositivo(conn)?;

    conn.execute(
        "INSERT INTO eventos (id, tipo, registrado_en, dispositivo, datos)
         VALUES (?1, ?2, ?3, ?4, ?5)",
        (&id, tipo, registrado_en, &dispositivo, datos.to_string()),
    )?;
    insertar_perfil_evento(conn, &id)?;
    Ok(id)
}

/// Inserta un evento conservando su `id`, `registrado_en` y `dispositivo` explícitos
/// (usado para eventos determinísticos de grupos y fusión de respaldos).
pub fn insertar_evento_con_id(
    conn: &Connection,
    id: &str,
    tipo: &str,
    registrado_en: &str,
    dispositivo: &str,
    datos: &serde_json::Value,
) -> Result<(), rusqlite::Error> {
    conn.execute(
        "INSERT INTO eventos (id, tipo, registrado_en, dispositivo, datos)
         VALUES (?1, ?2, ?3, ?4, ?5)",
        (id, tipo, registrado_en, dispositivo, datos.to_string()),
    )?;
    insertar_perfil_evento(conn, id)?;
    Ok(())
}

pub fn abrir(ruta: &Path) -> Result<Connection, rusqlite::Error> {
    let mut conn = Connection::open(ruta)?;
    conn.pragma_update(None, "journal_mode", "WAL")?;
    conn.pragma_update(None, "foreign_keys", "ON")?;
    migrar(&mut conn)?;
    obtener_o_crear_dispositivo_id(&conn)?;
    Ok(conn)
}

pub fn migrar(conn: &mut Connection) -> Result<(), rusqlite::Error> {
    let aplicadas: i64 = conn.pragma_query_value(None, "user_version", |f| f.get(0))?;

    for (i, sql) in MIGRACIONES.iter().enumerate().skip(aplicadas as usize) {
        // SQLite solo permite cambiar foreign_keys fuera de una transacción.
        // Aplica para 008 (índice 7) y 013 (índice 12), que recrean tablas padre con DROP TABLE.
        let recrea_tablas = matches!(i, 7 | 12 | 14);
        if recrea_tablas {
            conn.pragma_update(None, "foreign_keys", "OFF")?;
        }

        let resultado = (|| {
            let tx = conn.transaction()?;
            tx.execute_batch(sql)?;
            tx.pragma_update(None, "user_version", (i + 1) as i64)?;
            tx.commit()
        })();

        if recrea_tablas {
            conn.pragma_update(None, "foreign_keys", "ON")?;

            let mut verificacion = conn.prepare("PRAGMA foreign_key_check")?;
            if verificacion.query([])?.next()?.is_some() {
                return Err(rusqlite::Error::InvalidQuery);
            }
        }

        resultado?;
    }
    Ok(())
}

#[cfg(test)]
mod pruebas {
    use super::*;

    #[test]
    fn migra_y_repetir_no_cambia_nada() {
        let mut conn = Connection::open_in_memory().unwrap();
        conn.pragma_update(None, "foreign_keys", "ON").unwrap();
        migrar(&mut conn).unwrap();
        migrar(&mut conn).unwrap();

        let version: i64 = conn
            .pragma_query_value(None, "user_version", |f| f.get(0))
            .unwrap();
        assert_eq!(version, MIGRACIONES.len() as i64);

        let claves_foraneas_activadas: bool = conn
            .pragma_query_value(None, "foreign_keys", |f| f.get(0))
            .unwrap();
        assert!(claves_foraneas_activadas);

        let monedas: i64 = conn
            .query_row("SELECT COUNT(*) FROM moneda", [], |f| f.get(0))
            .unwrap();
        assert_eq!(monedas, 4); // VES, USD, EUR, USDT
    }

    #[test]
    fn los_eventos_son_inmutables() {
        let mut conn = Connection::open_in_memory().unwrap();
        migrar(&mut conn).unwrap();
        conn.execute(
            "INSERT INTO eventos (id, tipo, registrado_en, dispositivo, datos)
             VALUES ('e1', 'CuentaCreada', '2026-10-15T00:00:00Z', 'd1', '{}')",
            [],
        )
        .unwrap();

        assert!(conn.execute("UPDATE eventos SET tipo = 'X'", []).is_err());
        assert!(conn.execute("DELETE FROM eventos", []).is_err());
    }

    #[test]
    fn migracion_de_perfiles_asigna_los_datos_previos_al_perfil_legado() {
        let mut conn = Connection::open_in_memory().unwrap();
        conn.pragma_update(None, "foreign_keys", "ON").unwrap();

        for (i, sql) in MIGRACIONES.iter().take(14).enumerate() {
            let recrea_tablas = matches!(i, 7 | 12);
            if recrea_tablas {
                conn.pragma_update(None, "foreign_keys", "OFF").unwrap();
            }
            let tx = conn.transaction().unwrap();
            tx.execute_batch(sql).unwrap();
            tx.pragma_update(None, "user_version", (i + 1) as i64)
                .unwrap();
            tx.commit().unwrap();
            if recrea_tablas {
                conn.pragma_update(None, "foreign_keys", "ON").unwrap();
            }
        }

        conn.execute(
            "INSERT INTO cuenta
             (id, nombre, tipo, moneda_codigo, saldo, creada_en, activa)
             VALUES ('cuenta-anterior', 'Anterior', 'Efectivo', 'VES', 100, '2026-11-01', 1)",
            [],
        )
        .unwrap();
        conn.execute(
            "INSERT INTO categoria (id, nombre, tipo)
             VALUES ('categoria-anterior', 'Anterior', 'Gasto')",
            [],
        )
        .unwrap();
        conn.execute(
            "INSERT INTO eventos (id, tipo, registrado_en, dispositivo, datos)
             VALUES ('evento-anterior', 'CuentaCreada', '2026-11-01', 'd1', '{}')",
            [],
        )
        .unwrap();

        migrar(&mut conn).unwrap();

        let cuenta_perfil: String = conn
            .query_row(
                "SELECT perfil_id FROM cuenta_propietario
                 WHERE cuenta_id = 'cuenta-anterior'",
                [],
                |fila| fila.get(0),
            )
            .unwrap();
        let categoria_perfil: String = conn
            .query_row(
                "SELECT perfil_id FROM categoria_propietario
                 WHERE categoria_id = 'categoria-anterior'",
                [],
                |fila| fila.get(0),
            )
            .unwrap();
        let evento_perfil: String = conn
            .query_row(
                "SELECT perfil_id FROM evento_perfil WHERE evento_id = 'evento-anterior'",
                [],
                |fila| fila.get(0),
            )
            .unwrap();

        assert_eq!(cuenta_perfil, PERFIL_LEGADO_ID);
        assert_eq!(categoria_perfil, PERFIL_LEGADO_ID);
        assert_eq!(evento_perfil, PERFIL_LEGADO_ID);
        assert_eq!(
            obtener_perfil_activo(&conn).unwrap().as_deref(),
            Some(PERFIL_LEGADO_ID)
        );
    }

    #[test]
    fn abrir_genera_y_persiste_device_id_unico() {
        let ruta =
            std::env::temp_dir().join(format!("cuentas-claras-device-id-{}.db", Uuid::new_v4()));

        let id_primera_vez = {
            let conn = abrir(&ruta).unwrap();
            obtener_o_crear_dispositivo_id(&conn).unwrap()
        };

        assert!(Uuid::parse_str(&id_primera_vez).is_ok());

        let id_segunda_vez = {
            let conn = abrir(&ruta).unwrap();
            obtener_o_crear_dispositivo_id(&conn).unwrap()
        };

        assert_eq!(id_primera_vez, id_segunda_vez);
        let _ = std::fs::remove_file(&ruta);
    }
}
