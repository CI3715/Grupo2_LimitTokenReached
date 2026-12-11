use std::collections::{BTreeMap, HashMap, HashSet};
use std::sync::Mutex;

use aplicacion::puertos::{ReporteIntegridad, RepositorioEventos};
use chrono::{DateTime, NaiveDate};
use dominio::libro::{EventoLibro, EventoRechazado, ResumenFusion, evaluar_fusion_lote};
use rusqlite::{Connection, OptionalExtension, Transaction, params};
use rust_decimal::Decimal;
use rust_decimal::prelude::ToPrimitive;
use serde_json::Value;

const ESCALA_MONTOS: i64 = 100_000_000; // 10^8

fn decimal_str_a_escalado(texto: &str) -> Result<i64, String> {
    let monto = texto
        .trim()
        .parse::<Decimal>()
        .map_err(|e| format!("Monto inválido '{texto}': {e}"))?;
    let escalado = monto
        .checked_mul(Decimal::from(ESCALA_MONTOS))
        .ok_or_else(|| "Desbordamiento al escalar monto".to_string())?;
    escalado
        .trunc()
        .to_i64()
        .ok_or_else(|| "Monto fuera de rango i64".to_string())
}

fn decimal_escalado_a_str(valor: i64) -> String {
    Decimal::new(valor, 8).normalize().to_string()
}

fn normalizar_fecha_evento(fecha: &str, evento_id: &str) -> Result<String, String> {
    if let Ok(fecha) = NaiveDate::parse_from_str(fecha, "%Y-%m-%d") {
        return Ok(fecha.to_string());
    }

    DateTime::parse_from_rfc3339(fecha)
        .map(|fecha| fecha.date_naive().to_string())
        .map_err(|error| format!("Evento {evento_id} tiene una fecha inválida ({fecha}): {error}"))
}

/// Normaliza recursivamente un `serde_json::Value` ordenando las claves de todos los objetos
/// para que dos JSON semánticamente iguales produzcan exactamente la misma cadena canónica.
pub fn canonizar_json(valor: &Value) -> Value {
    match valor {
        Value::Object(mapa) => {
            let mut ordenado = BTreeMap::new();
            for (k, v) in mapa {
                ordenado.insert(k.clone(), canonizar_json(v));
            }
            let mut salida = serde_json::Map::new();
            for (k, v) in ordenado {
                salida.insert(k, v);
            }
            Value::Object(salida)
        }
        Value::Array(items) => Value::Array(items.iter().map(canonizar_json).collect()),
        otro => otro.clone(),
    }
}

pub fn canonizar_json_str(crudo: &str) -> Result<String, String> {
    let valor: Value =
        serde_json::from_str(crudo).map_err(|e| format!("JSON de evento inválido: {e}"))?;
    serde_json::to_string(&canonizar_json(&valor))
        .map_err(|e| format!("No se pudo serializar JSON canónico: {e}"))
}

pub struct RepositorioEventosSqlite {
    conexion: Mutex<Connection>,
}

impl RepositorioEventosSqlite {
    pub fn new(conexion: Connection) -> Self {
        Self {
            conexion: Mutex::new(conexion),
        }
    }

    fn insertar_evento_heredado_en_tx(
        tx: &Transaction<'_>,
        id: &str,
        tipo: &str,
        registrado_en: &str,
        datos: &Value,
        perfil_id: &str,
    ) -> Result<(), String> {
        let datos = serde_json::to_string(datos)
            .map_err(|error| format!("No se pudo serializar el evento heredado {tipo}: {error}"))?;
        tx.execute(
            "INSERT INTO eventos (id, tipo, registrado_en, dispositivo, datos)
             VALUES (?1, ?2, ?3, 'migracion-legado', ?4)",
            params![id, tipo, registrado_en, datos],
        )
        .map_err(|error| format!("No se pudo registrar el evento heredado {tipo} {id}: {error}"))?;
        tx.execute(
            "INSERT INTO evento_perfil (evento_id, perfil_id) VALUES (?1, ?2)",
            params![id, perfil_id],
        )
        .map_err(|error| format!("No se pudo asociar el evento heredado {tipo} {id}: {error}"))?;
        Ok(())
    }

    fn materializar_eventos_de_proyecciones_heredadas_en_tx(
        tx: &Transaction<'_>,
    ) -> Result<(), String> {
        let eventos = Self::leer_eventos_ordenados_tx(tx)?;
        let mut cuentas_con_evento = HashSet::new();
        let mut cuentas_archivadas = HashSet::new();
        let mut movimientos_con_evento = HashSet::new();
        let mut ajustes_con_evento = HashSet::new();

        for evento in eventos {
            let datos: Value = serde_json::from_str(&evento.datos_canonicos)
                .map_err(|error| format!("Evento {} corrupto: {error}", evento.id))?;
            match evento.tipo.as_str() {
                "CuentaCreada" => {
                    cuentas_con_evento
                        .insert(datos["id"].as_str().unwrap_or(&evento.id).to_string());
                }
                "CuentaArchivada" => {
                    if let Some(id) = datos["id"].as_str() {
                        cuentas_archivadas.insert(id.to_string());
                    }
                }
                "MovimientoRegistrado" => {
                    if let Some(id) = datos["id"].as_str() {
                        movimientos_con_evento.insert(id.to_string());
                    }
                }
                "MovimientoCorregido" => {
                    if let Some(id) = datos["id"].as_str() {
                        ajustes_con_evento.insert(id.to_string());
                    }
                }
                _ => {}
            }
        }

        let cuentas = {
            let mut sentencia = tx
                .prepare(
                    "SELECT c.id, c.nombre, c.tipo, c.moneda_codigo, c.saldo, c.creada_en,
                            c.activa, COALESCE(cp.perfil_id, ?1)
                     FROM cuenta c
                     LEFT JOIN cuenta_propietario cp ON cp.cuenta_id = c.id",
                )
                .map_err(|error| error.to_string())?;
            let filas = sentencia
                .query_map([crate::bd::PERFIL_LEGADO_ID], |fila| {
                    Ok((
                        fila.get::<_, String>(0)?,
                        fila.get::<_, String>(1)?,
                        fila.get::<_, String>(2)?,
                        fila.get::<_, String>(3)?,
                        fila.get::<_, i64>(4)?,
                        fila.get::<_, String>(5)?,
                        fila.get::<_, i64>(6)?,
                        fila.get::<_, String>(7)?,
                    ))
                })
                .map_err(|error| error.to_string())?;
            filas
                .collect::<Result<Vec<_>, _>>()
                .map_err(|error| error.to_string())?
        };
        let movimientos = {
            let mut sentencia = tx
                .prepare(
                    "SELECT id, cuenta_id, tipo, monto, fecha, categoria_id, nota
                     FROM movimiento",
                )
                .map_err(|error| error.to_string())?;
            let filas = sentencia
                .query_map([], |fila| {
                    Ok((
                        fila.get::<_, String>(0)?,
                        fila.get::<_, String>(1)?,
                        fila.get::<_, String>(2)?,
                        fila.get::<_, i64>(3)?,
                        fila.get::<_, String>(4)?,
                        fila.get::<_, String>(5)?,
                        fila.get::<_, Option<String>>(6)?,
                    ))
                })
                .map_err(|error| error.to_string())?;
            filas
                .collect::<Result<Vec<_>, _>>()
                .map_err(|error| error.to_string())?
        };
        let ajustes = {
            let mut sentencia = tx
                .prepare(
                    "SELECT id, movimiento_original_id, cuenta_id, tipo_original,
                            variacion_monto, fecha
                     FROM ajuste",
                )
                .map_err(|error| error.to_string())?;
            let filas = sentencia
                .query_map([], |fila| {
                    Ok((
                        fila.get::<_, String>(0)?,
                        fila.get::<_, String>(1)?,
                        fila.get::<_, String>(2)?,
                        fila.get::<_, String>(3)?,
                        fila.get::<_, i64>(4)?,
                        fila.get::<_, Option<String>>(5)?,
                    ))
                })
                .map_err(|error| error.to_string())?;
            filas
                .collect::<Result<Vec<_>, _>>()
                .map_err(|error| error.to_string())?
        };

        let mut actividad_por_cuenta = HashMap::<String, i64>::new();
        let mut fecha_por_movimiento = HashMap::new();
        for (id, cuenta_id, tipo, monto, fecha, _, _) in &movimientos {
            let efecto = match tipo.as_str() {
                "Ingreso" => *monto,
                "Gasto" => monto.checked_neg().ok_or_else(|| {
                    format!("El movimiento heredado {id} excede la precisión admitida.")
                })?,
                _ => {
                    return Err(format!(
                        "El movimiento heredado {id} tiene un tipo no soportado: {tipo}."
                    ));
                }
            };
            let actividad = actividad_por_cuenta.entry(cuenta_id.clone()).or_default();
            *actividad = actividad.checked_add(efecto).ok_or_else(|| {
                format!("La actividad heredada de la cuenta {cuenta_id} excede la precisión.")
            })?;
            fecha_por_movimiento.insert(id.clone(), fecha.clone());
        }
        for (id, _, cuenta_id, tipo_original, variacion, _) in &ajustes {
            let efecto = match tipo_original.as_str() {
                "Ingreso" => *variacion,
                "Gasto" => variacion.checked_neg().ok_or_else(|| {
                    format!("El ajuste heredado {id} excede la precisión admitida.")
                })?,
                _ => {
                    return Err(format!(
                        "El ajuste heredado {id} tiene un tipo no soportado: {tipo_original}."
                    ));
                }
            };
            let actividad = actividad_por_cuenta.entry(cuenta_id.clone()).or_default();
            *actividad = actividad.checked_add(efecto).ok_or_else(|| {
                format!("La actividad heredada de la cuenta {cuenta_id} excede la precisión.")
            })?;
        }
        let perfil_por_cuenta: HashMap<String, String> = cuentas
            .iter()
            .map(|cuenta| (cuenta.0.clone(), cuenta.7.clone()))
            .collect();

        for (id, nombre, tipo, moneda, saldo, creada_en, activa, perfil_id) in &cuentas {
            if !cuentas_con_evento.contains(id) {
                let actividad = actividad_por_cuenta.get(id).copied().unwrap_or_default();
                let saldo_inicial = saldo.checked_sub(actividad).ok_or_else(|| {
                    format!("No se pudo reconstruir el saldo inicial de la cuenta heredada {id}.")
                })?;
                let evento_id = format!("legacy-backfill:CuentaCreada:{id}");
                Self::insertar_evento_heredado_en_tx(
                    tx,
                    &evento_id,
                    "CuentaCreada",
                    "0001-01-01T00:00:00Z",
                    &serde_json::json!({
                        "id": id,
                        "nombre": nombre,
                        "tipo": tipo,
                        "moneda_codigo": moneda,
                        "saldo_inicial": decimal_escalado_a_str(saldo_inicial),
                        "creada_en": creada_en,
                    }),
                    perfil_id,
                )?;
            }
            if *activa == 0 && !cuentas_archivadas.contains(id) {
                let evento_id = format!("legacy-backfill:CuentaArchivada:{id}");
                Self::insertar_evento_heredado_en_tx(
                    tx,
                    &evento_id,
                    "CuentaArchivada",
                    "0001-01-01T00:00:01Z",
                    &serde_json::json!({"id": id}),
                    perfil_id,
                )?;
            }
        }

        for (id, cuenta_id, tipo, monto, fecha, categoria_id, nota) in &movimientos {
            if movimientos_con_evento.contains(id) {
                continue;
            }
            let perfil_id = perfil_por_cuenta
                .get(cuenta_id)
                .map(String::as_str)
                .unwrap_or(crate::bd::PERFIL_LEGADO_ID);
            let evento_id = format!("legacy-backfill:MovimientoRegistrado:{id}");
            Self::insertar_evento_heredado_en_tx(
                tx,
                &evento_id,
                "MovimientoRegistrado",
                fecha,
                &serde_json::json!({
                    "id": id,
                    "cuenta_id": cuenta_id,
                    "tipo": tipo,
                    "monto": decimal_escalado_a_str(*monto),
                    "fecha": fecha,
                    "categoria_id": categoria_id,
                    "nota": nota,
                }),
                perfil_id,
            )?;
        }

        for (id, movimiento_original_id, cuenta_id, tipo_original, variacion, fecha) in &ajustes {
            if ajustes_con_evento.contains(id) {
                continue;
            }
            let perfil_id = perfil_por_cuenta
                .get(cuenta_id)
                .map(String::as_str)
                .unwrap_or(crate::bd::PERFIL_LEGADO_ID);
            let fecha_evento = fecha
                .as_deref()
                .or_else(|| {
                    fecha_por_movimiento
                        .get(movimiento_original_id)
                        .map(String::as_str)
                })
                .unwrap_or("0001-01-01T00:00:02Z");
            let evento_id = format!("legacy-backfill:MovimientoCorregido:{id}");
            Self::insertar_evento_heredado_en_tx(
                tx,
                &evento_id,
                "MovimientoCorregido",
                fecha_evento,
                &serde_json::json!({
                    "id": id,
                    "movimiento_original_id": movimiento_original_id,
                    "cuenta_id": cuenta_id,
                    "tipo_original": tipo_original,
                    "variacion_monto": decimal_escalado_a_str(*variacion),
                    "fecha": fecha,
                }),
                perfil_id,
            )?;
        }

        Ok(())
    }

    fn leer_eventos_ordenados_tx(conn: &Connection) -> Result<Vec<EventoLibro>, String> {
        let mut stmt = conn
            .prepare(
                "SELECT id, tipo, registrado_en, dispositivo, datos
                 FROM eventos
                 ORDER BY registrado_en ASC, dispositivo ASC, id ASC",
            )
            .map_err(|e| e.to_string())?;

        let filas = stmt
            .query_map([], |row| {
                Ok((
                    row.get::<_, String>(0)?,
                    row.get::<_, String>(1)?,
                    row.get::<_, String>(2)?,
                    row.get::<_, String>(3)?,
                    row.get::<_, String>(4)?,
                ))
            })
            .map_err(|e| e.to_string())?;

        let mut eventos = Vec::new();
        for fila in filas {
            let (id, tipo, registrado_en, dispositivo, datos_raw) =
                fila.map_err(|e| e.to_string())?;
            let datos_canonicos = canonizar_json_str(&datos_raw).unwrap_or(datos_raw);
            eventos.push(EventoLibro {
                id,
                tipo,
                registrado_en,
                dispositivo,
                datos_canonicos,
            });
        }
        Ok(eventos)
    }

    fn leer_eventos_perfil_tx(
        conn: &Connection,
        perfil_id: &str,
    ) -> Result<Vec<EventoLibro>, String> {
        let mut stmt = conn
            .prepare(
                "SELECT e.id, e.tipo, e.registrado_en, e.dispositivo, e.datos
                 FROM eventos e
                 JOIN evento_perfil ep ON ep.evento_id = e.id
                 WHERE ep.perfil_id = ?1
                 ORDER BY e.registrado_en ASC, e.dispositivo ASC, e.id ASC",
            )
            .map_err(|e| e.to_string())?;
        let filas = stmt
            .query_map([perfil_id], |row| {
                Ok((
                    row.get::<_, String>(0)?,
                    row.get::<_, String>(1)?,
                    row.get::<_, String>(2)?,
                    row.get::<_, String>(3)?,
                    row.get::<_, String>(4)?,
                ))
            })
            .map_err(|e| e.to_string())?;
        filas
            .map(|fila| {
                let (id, tipo, registrado_en, dispositivo, datos_raw) =
                    fila.map_err(|e| e.to_string())?;
                let datos_canonicos = canonizar_json_str(&datos_raw).unwrap_or(datos_raw);
                Ok(EventoLibro {
                    id,
                    tipo,
                    registrado_en,
                    dispositivo,
                    datos_canonicos,
                })
            })
            .collect()
    }

    /// Reconstruye las tablas de proyección recorriendo todos los eventos
    /// en orden determinista `(registrado_en, dispositivo, id)` dentro de la transacción.
    pub(crate) fn reconstruir_en_tx(tx: &Transaction<'_>) -> Result<(), String> {
        Self::materializar_eventos_de_proyecciones_heredadas_en_tx(tx)?;
        let eventos = Self::leer_eventos_ordenados_tx(tx)?;

        // `cuenta_por_grupo` es configuración del usuario y referencia `cuenta`.
        // Se guarda antes de limpiar y se reinserta después de reconstruir las
        // cuentas; si no, borrar `cuenta` violaría la llave foránea.
        let selecciones_grupo: Vec<(String, String, String, String, String)> = {
            let mut sentencia = tx
                .prepare(
                    "SELECT perfil_id, grupo_id, cuenta_id, moneda, actualizada_en
                     FROM cuenta_por_grupo",
                )
                .map_err(|e| e.to_string())?;
            let filas = sentencia
                .query_map([], |fila| {
                    Ok((
                        fila.get::<_, String>(0)?,
                        fila.get::<_, String>(1)?,
                        fila.get::<_, String>(2)?,
                        fila.get::<_, String>(3)?,
                        fila.get::<_, String>(4)?,
                    ))
                })
                .map_err(|e| e.to_string())?;
            filas
                .collect::<Result<Vec<_>, _>>()
                .map_err(|e| e.to_string())?
        };
        tx.execute("DELETE FROM cuenta_por_grupo", [])
            .map_err(|e| e.to_string())?;

        // Limpiar tablas de proyección derivadas (la tabla `eventos` es inmutable y NO se toca)
        tx.execute("DELETE FROM movimiento_grupo", [])
            .map_err(|e| e.to_string())?;
        tx.execute("DELETE FROM eventos_grupo_aplicados", [])
            .map_err(|e| e.to_string())?;
        tx.execute("DELETE FROM ajuste", [])
            .map_err(|e| e.to_string())?;
        tx.execute("DELETE FROM movimiento", [])
            .map_err(|e| e.to_string())?;
        tx.execute("DELETE FROM presupuesto_evento", [])
            .map_err(|e| e.to_string())?;
        tx.execute("DELETE FROM cuenta", [])
            .map_err(|e| e.to_string())?;

        // Los catálogos sembrados por las migraciones (monedas, categorías y
        // tasas iniciales) no se borran: los eventos solo los complementan o
        // sobrescriben por identificador. Así una fusión no vacía el catálogo.
        // 1. Catálogos primero: monedas y categorías deben existir antes de
        //    proyectar tasas, cuentas y movimientos que las referencian.
        let mut eventos_tasa: Vec<(&EventoLibro, Value)> = Vec::new();
        let mut eventos_presupuesto: Vec<(&EventoLibro, Value)> = Vec::new();
        for ev in &eventos {
            let datos: Value = serde_json::from_str(&ev.datos_canonicos)
                .map_err(|e| format!("Evento {} corrupto: {e}", ev.id))?;

            match ev.tipo.as_str() {
                "MonedaCreada" => {
                    if let (Some(codigo), Some(nombre), Some(simbolo), Some(decimales)) = (
                        datos["codigo"].as_str(),
                        datos["nombre"].as_str(),
                        datos["simbolo"].as_str(),
                        datos["decimales"].as_i64(),
                    ) {
                        tx.execute(
                            "INSERT OR REPLACE INTO moneda (codigo, nombre, simbolo, decimales)
                             VALUES (?1, ?2, ?3, ?4)",
                            params![codigo, nombre, simbolo, decimales],
                        )
                        .map_err(|e| format!("Error proyectando MonedaCreada {}: {e}", ev.id))?;
                    }
                }
                "MonedaEliminada" => {
                    if let Some(codigo) = datos["codigo"].as_str() {
                        tx.execute("DELETE FROM moneda WHERE codigo = ?1", params![codigo])
                            .map_err(|e| {
                                format!("Error proyectando MonedaEliminada {}: {e}", ev.id)
                            })?;
                    }
                }
                "CategoriaCreada" => {
                    if let (Some(id), Some(nombre), Some(tipo)) = (
                        datos["id"].as_str(),
                        datos["nombre"].as_str(),
                        datos["tipo"].as_str(),
                    ) {
                        let perfil_evento = crate::bd::perfil_de_evento(tx, &ev.id)?;
                        let creada_en = datos["creada_en"].as_str().unwrap_or(&ev.registrado_en);
                        let padre_id = datos["padre_id"].as_str();
                        if let Some(padre_id) = padre_id {
                            let padre: Option<(String, Option<String>, i64)> = tx
                                .query_row(
                                    "SELECT tipo, padre_id, archivada FROM categoria WHERE id = ?1",
                                    [padre_id],
                                    |fila| Ok((fila.get(0)?, fila.get(1)?, fila.get(2)?)),
                                )
                                .optional()
                                .map_err(|e| e.to_string())?;
                            let Some((tipo_padre, padre_del_padre, archivada)) = padre else {
                                return Err(format!(
                                    "CategoriaCreada {} referencia una categoría padre inexistente",
                                    ev.id
                                ));
                            };
                            if tipo_padre != tipo || padre_del_padre.is_some() || archivada != 0 {
                                return Err(format!(
                                    "CategoriaCreada {} viola las reglas de jerarquía",
                                    ev.id
                                ));
                            }
                        }
                        tx.execute(
                            "INSERT INTO categoria
                             (id, nombre, tipo, padre_id, archivada, creada_en)
                             VALUES (?1, ?2, ?3, ?4, 0, ?5)
                             ON CONFLICT(id) DO UPDATE SET
                                nombre = excluded.nombre,
                                tipo = excluded.tipo,
                                padre_id = excluded.padre_id,
                                archivada = 0,
                                creada_en = excluded.creada_en",
                            params![id, nombre, tipo, padre_id, creada_en],
                        )
                        .map_err(|e| format!("Error proyectando CategoriaCreada {}: {e}", ev.id))?;
                        tx.execute(
                            "INSERT OR IGNORE INTO categoria_propietario (categoria_id, perfil_id)
                             VALUES (?1, ?2)",
                            params![id, perfil_evento],
                        )
                        .map_err(|e| e.to_string())?;
                    }
                }
                "CategoriaRenombrada" => {
                    if let (Some(id), Some(nuevo_nombre)) =
                        (datos["id"].as_str(), datos["nuevo_nombre"].as_str())
                    {
                        tx.execute(
                            "UPDATE categoria SET nombre = ?1 WHERE id = ?2",
                            params![nuevo_nombre, id],
                        )
                        .map_err(|e| {
                            format!("Error proyectando CategoriaRenombrada {}: {e}", ev.id)
                        })?;
                    }
                }
                "CategoriaArchivada" => {
                    if let Some(id) = datos["id"].as_str() {
                        tx.execute(
                            "WITH RECURSIVE arbol(id) AS (
                                SELECT ?1
                                UNION ALL
                                SELECT hija.id FROM categoria hija
                                JOIN arbol padre ON hija.padre_id = padre.id
                             )
                             UPDATE categoria SET archivada = 1
                             WHERE id IN (SELECT id FROM arbol)",
                            [id],
                        )
                        .map_err(|e| {
                            format!("Error proyectando CategoriaArchivada {}: {e}", ev.id)
                        })?;
                    }
                }
                "CategoriaDesarchivada" => {
                    if let Some(id) = datos["id"].as_str() {
                        tx.execute(
                            "WITH RECURSIVE arbol(id) AS (
                                SELECT ?1
                                UNION ALL
                                SELECT hija.id FROM categoria hija
                                JOIN arbol padre ON hija.padre_id = padre.id
                             )
                             UPDATE categoria SET archivada = 0
                             WHERE id IN (SELECT id FROM arbol)",
                            [id],
                        )
                        .map_err(|e| {
                            format!("Error proyectando CategoriaDesarchivada {}: {e}", ev.id)
                        })?;
                    }
                }
                "CategoriaEliminada" => {
                    if let Some(id) = datos["id"].as_str() {
                        let ids_descendentes: Vec<String> = {
                            let mut consulta = tx
                                .prepare(
                                    "WITH RECURSIVE arbol(id, profundidad) AS (
                                        SELECT ?1, 0
                                        UNION ALL
                                        SELECT hija.id, arbol.profundidad + 1
                                        FROM categoria hija
                                        JOIN arbol ON hija.padre_id = arbol.id
                                     )
                                     SELECT id FROM arbol ORDER BY profundidad DESC",
                                )
                                .map_err(|e| e.to_string())?;
                            consulta
                                .query_map([id], |fila| fila.get(0))
                                .map_err(|e| e.to_string())?
                                .collect::<Result<Vec<_>, _>>()
                                .map_err(|e| e.to_string())?
                        };
                        for categoria_id in ids_descendentes {
                            tx.execute(
                                "DELETE FROM categoria_propietario WHERE categoria_id = ?1",
                                [&categoria_id],
                            )
                            .map_err(|e| e.to_string())?;
                            tx.execute("DELETE FROM categoria WHERE id = ?1", [&categoria_id])
                                .map_err(|e| {
                                    format!("Error proyectando CategoriaEliminada {}: {e}", ev.id)
                                })?;
                        }
                    }
                }
                "TasaRegistrada" | "TasaEliminada" => {
                    eventos_tasa.push((ev, datos));
                }
                "PresupuestoDefinido" | "PresupuestoEliminado" => {
                    eventos_presupuesto.push((ev, datos));
                }
                _ => {}
            }
        }

        for (ev, datos) in eventos_tasa {
            let tasa_id = datos["tasa_id"]
                .as_str()
                .ok_or_else(|| format!("{} {} sin tasa_id", ev.tipo, ev.id))?
                .parse::<i64>()
                .map_err(|_| format!("{} {} con tasa_id inválido", ev.tipo, ev.id))?;
            match ev.tipo.as_str() {
                "TasaRegistrada" => {
                    let entrada = datos["moneda_origen"]
                        .as_str()
                        .ok_or_else(|| format!("TasaRegistrada {} sin moneda_origen", ev.id))?;
                    let salida = datos["moneda_destino"]
                        .as_str()
                        .ok_or_else(|| format!("TasaRegistrada {} sin moneda_destino", ev.id))?;
                    let valor = datos["valor"]
                        .as_str()
                        .ok_or_else(|| format!("TasaRegistrada {} sin valor", ev.id))?;
                    let fecha = datos["fecha"]
                        .as_str()
                        .ok_or_else(|| format!("TasaRegistrada {} sin fecha", ev.id))?;
                    let fuente = datos["fuente"]
                        .as_str()
                        .ok_or_else(|| format!("TasaRegistrada {} sin fuente", ev.id))?;

                    tx.execute(
                        "INSERT OR REPLACE INTO tasas
                         (tasa_id, moneda_entrada, moneda_salida, valor, fecha, fuente, eliminada)
                         VALUES (?1, ?2, ?3, ?4, ?5, ?6, 0)",
                        params![tasa_id, entrada, salida, valor, fecha, fuente],
                    )
                    .map_err(|e| format!("Error proyectando TasaRegistrada {}: {e}", ev.id))?;
                }
                "TasaEliminada" => {
                    tx.execute(
                        "UPDATE tasas SET eliminada = 1 WHERE tasa_id = ?1",
                        params![tasa_id],
                    )
                    .map_err(|e| format!("Error proyectando TasaEliminada {}: {e}", ev.id))?;
                }
                _ => {}
            }
        }

        for (ev, datos) in eventos_presupuesto {
            let categoria_id = datos["categoria_id"]
                .as_str()
                .ok_or_else(|| format!("{} {} sin categoria_id", ev.tipo, ev.id))?;
            let mes = datos["mes"]
                .as_str()
                .ok_or_else(|| format!("{} {} sin mes", ev.tipo, ev.id))?;
            let fecha_mes = NaiveDate::parse_from_str(&format!("{mes}-01"), "%Y-%m-%d")
                .map_err(|_| format!("{} {} con mes inválido", ev.tipo, ev.id))?;
            if fecha_mes.format("%Y-%m").to_string() != mes {
                return Err(format!("{} {} con mes inválido", ev.tipo, ev.id));
            }
            let perfil_id = crate::bd::perfil_de_evento(tx, &ev.id)?;
            if !crate::bd::categoria_visible_para_perfil(tx, categoria_id, &perfil_id)
                .map_err(|e| e.to_string())?
            {
                return Err(format!(
                    "{} {} usa una categoría de otro perfil.",
                    ev.tipo, ev.id
                ));
            }
            let tipo_categoria: String = tx
                .query_row(
                    "SELECT tipo FROM categoria WHERE id = ?1",
                    [categoria_id],
                    |fila| fila.get(0),
                )
                .map_err(|_| {
                    format!("{} {} referencia una categoría inexistente", ev.tipo, ev.id)
                })?;
            if tipo_categoria != "Gasto" {
                return Err(format!(
                    "{} {} requiere una categoría de gasto",
                    ev.tipo, ev.id
                ));
            }

            match ev.tipo.as_str() {
                "PresupuestoDefinido" => {
                    let limite = datos["limite"]
                        .as_i64()
                        .filter(|limite| *limite > 0)
                        .ok_or_else(|| {
                            format!("PresupuestoDefinido {} con límite inválido", ev.id)
                        })?;
                    let umbral = datos["umbral_porcentaje"]
                        .as_u64()
                        .filter(|umbral| (1..=99).contains(umbral))
                        .ok_or_else(|| {
                            format!("PresupuestoDefinido {} con umbral inválido", ev.id)
                        })?;
                    let moneda_base = datos["moneda_base"]
                        .as_str()
                        .ok_or_else(|| format!("PresupuestoDefinido {} sin moneda_base", ev.id))?;
                    let moneda_existe: bool = tx
                        .query_row(
                            "SELECT EXISTS(SELECT 1 FROM moneda WHERE codigo = ?1)",
                            [moneda_base],
                            |fila| fila.get(0),
                        )
                        .map_err(|e| e.to_string())?;
                    if !moneda_existe {
                        return Err(format!(
                            "PresupuestoDefinido {} referencia una moneda inexistente",
                            ev.id
                        ));
                    }
                    tx.execute(
                        "INSERT INTO presupuesto_evento
                         (evento_id, perfil_id, categoria_id, mes, accion, limite,
                          umbral_porcentaje, moneda_base, registrado_en, dispositivo)
                         VALUES (?1, ?2, ?3, ?4, 'definir', ?5, ?6, ?7, ?8, ?9)",
                        params![
                            ev.id,
                            perfil_id,
                            categoria_id,
                            mes,
                            limite,
                            umbral,
                            moneda_base,
                            ev.registrado_en,
                            ev.dispositivo,
                        ],
                    )
                    .map_err(|e| format!("Error proyectando PresupuestoDefinido {}: {e}", ev.id))?;
                }
                "PresupuestoEliminado" => {
                    tx.execute(
                        "INSERT INTO presupuesto_evento
                         (evento_id, perfil_id, categoria_id, mes, accion, limite,
                          umbral_porcentaje, moneda_base, registrado_en, dispositivo)
                         VALUES (?1, ?2, ?3, ?4, 'eliminar', NULL, NULL, NULL, ?5, ?6)",
                        params![
                            ev.id,
                            perfil_id,
                            categoria_id,
                            mes,
                            ev.registrado_en,
                            ev.dispositivo,
                        ],
                    )
                    .map_err(|e| {
                        format!("Error proyectando PresupuestoEliminado {}: {e}", ev.id)
                    })?;
                }
                _ => {}
            }
        }

        // 2. Cuentas y movimientos primero. Los ajustes y las marcas de gasto de grupo
        //    referencian movimientos, y el orden determinista por id puede colocarlos
        //    antes que su `MovimientoRegistrado`: se difer hasta una segunda pasada.
        let mut ajustes_pendientes: Vec<(&EventoLibro, Value)> = Vec::new();
        let mut grupos_pendientes: Vec<(&EventoLibro, Value)> = Vec::new();

        for ev in &eventos {
            let datos: Value = serde_json::from_str(&ev.datos_canonicos)
                .map_err(|e| format!("Evento {} corrupto: {e}", ev.id))?;

            match ev.tipo.as_str() {
                "CuentaCreada" => {
                    let id = datos["id"].as_str().unwrap_or(&ev.id);
                    let nombre = datos["nombre"]
                        .as_str()
                        .ok_or_else(|| format!("CuentaCreada {} sin nombre", ev.id))?;
                    let tipo = datos["tipo"].as_str().unwrap_or("Efectivo");
                    let moneda = datos["moneda_codigo"]
                        .as_str()
                        .ok_or_else(|| format!("CuentaCreada {} sin moneda_codigo", ev.id))?;
                    let saldo_str = datos["saldo_inicial"]
                        .as_str()
                        .or_else(|| datos["saldo"].as_str())
                        .unwrap_or("0");
                    let saldo_escalado = decimal_str_a_escalado(saldo_str)?;
                    let creada_en = datos["creada_en"].as_str().unwrap_or(&ev.registrado_en);
                    let perfil_evento = crate::bd::perfil_de_evento(tx, &ev.id)?;
                    if let Some(propietario) =
                        crate::bd::propietario_de_cuenta(tx, id).map_err(|e| e.to_string())?
                        && propietario != perfil_evento
                    {
                        return Err(format!(
                            "CuentaCreada {} no coincide con el perfil local de la cuenta.",
                            ev.id
                        ));
                    }

                    tx.execute(
                        "INSERT OR REPLACE INTO cuenta
                         (id, nombre, tipo, moneda_codigo, saldo, creada_en, activa)
                         VALUES (?1, ?2, ?3, ?4, ?5, ?6, 1)",
                        params![id, nombre, tipo, moneda, saldo_escalado, creada_en],
                    )
                    .map_err(|e| format!("Error proyectando CuentaCreada {}: {e}", ev.id))?;
                    tx.execute(
                        "INSERT OR IGNORE INTO cuenta_propietario (cuenta_id, perfil_id)
                         VALUES (?1, ?2)",
                        params![id, perfil_evento],
                    )
                    .map_err(|e| e.to_string())?;
                }

                "CuentaRenombrada" => {
                    if let (Some(id), Some(nombre)) =
                        (datos["id"].as_str(), datos["nombre"].as_str())
                    {
                        let perfil_evento = crate::bd::perfil_de_evento(tx, &ev.id)?;
                        if !crate::bd::cuenta_pertenece_a_perfil(tx, id, &perfil_evento)
                            .map_err(|e| e.to_string())?
                        {
                            return Err(format!(
                                "CuentaRenombrada {} no pertenece al perfil del evento.",
                                ev.id
                            ));
                        }
                        tx.execute(
                            "UPDATE cuenta SET nombre = ?1 WHERE id = ?2",
                            params![nombre, id],
                        )
                        .map_err(|e| e.to_string())?;
                    }
                }

                "CuentaArchivada" => {
                    if let Some(id) = datos["id"].as_str() {
                        let perfil_evento = crate::bd::perfil_de_evento(tx, &ev.id)?;
                        if !crate::bd::cuenta_pertenece_a_perfil(tx, id, &perfil_evento)
                            .map_err(|e| e.to_string())?
                        {
                            return Err(format!(
                                "CuentaArchivada {} no pertenece al perfil del evento.",
                                ev.id
                            ));
                        }
                        tx.execute("UPDATE cuenta SET activa = 0 WHERE id = ?1", params![id])
                            .map_err(|e| e.to_string())?;
                    }
                }

                "MovimientoRegistrado" => {
                    let id = datos["id"]
                        .as_str()
                        .ok_or_else(|| format!("MovimientoRegistrado {} sin id", ev.id))?;
                    let cuenta_id = datos["cuenta_id"]
                        .as_str()
                        .ok_or_else(|| format!("MovimientoRegistrado {} sin cuenta_id", ev.id))?;
                    let tipo = datos["tipo"]
                        .as_str()
                        .ok_or_else(|| format!("MovimientoRegistrado {} sin tipo", ev.id))?;
                    let monto_str = datos["monto"]
                        .as_str()
                        .ok_or_else(|| format!("MovimientoRegistrado {} sin monto", ev.id))?;
                    let monto_escalado = decimal_str_a_escalado(monto_str)?;
                    let fecha = normalizar_fecha_evento(
                        datos["fecha"].as_str().unwrap_or(&ev.registrado_en),
                        &ev.id,
                    )?;
                    let categoria_id = datos["categoria_id"]
                        .as_str()
                        .unwrap_or("00000000-0000-0000-0000-000000000001");
                    let nota = datos["nota"].as_str();
                    let perfil_evento = crate::bd::perfil_de_evento(tx, &ev.id)?;
                    if !crate::bd::cuenta_pertenece_a_perfil(tx, cuenta_id, &perfil_evento)
                        .map_err(|e| e.to_string())?
                    {
                        return Err(format!(
                            "MovimientoRegistrado {} no pertenece al perfil de la cuenta.",
                            ev.id
                        ));
                    }
                    if !crate::bd::categoria_visible_para_perfil(tx, categoria_id, &perfil_evento)
                        .map_err(|e| e.to_string())?
                    {
                        return Err(format!(
                            "MovimientoRegistrado {} usa una categoría de otro perfil.",
                            ev.id
                        ));
                    }

                    tx.execute(
                        "INSERT INTO movimiento
                         (id, cuenta_id, tipo, monto, fecha, categoria_id, nota)
                         VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7)",
                        params![
                            id,
                            cuenta_id,
                            tipo,
                            monto_escalado,
                            fecha,
                            categoria_id,
                            nota
                        ],
                    )
                    .map_err(|e| {
                        format!("Error proyectando MovimientoRegistrado {}: {e}", ev.id)
                    })?;

                    let delta = if tipo.eq_ignore_ascii_case("Ingreso") {
                        monto_escalado
                    } else {
                        -monto_escalado
                    };

                    tx.execute(
                        "UPDATE cuenta SET saldo = saldo + ?1 WHERE id = ?2",
                        params![delta, cuenta_id],
                    )
                    .map_err(|e| format!("Error actualizando saldo en {}: {e}", ev.id))?;
                }

                "MovimientoCorregido" => ajustes_pendientes.push((ev, datos)),
                "GastoDeGrupoAplicado" => grupos_pendientes.push((ev, datos)),

                // Los tipos futuros desconocidos se conservan en `eventos` sin
                // romper la reconstrucción de las proyecciones conocidas.
                _ => {}
            }
        }

        for (ev, datos) in ajustes_pendientes {
            let id = datos["id"].as_str().unwrap_or(&ev.id);
            let movimiento_id = datos["movimiento_original_id"]
                .as_str()
                .or_else(|| datos["movimiento_id"].as_str())
                .ok_or_else(|| {
                    format!("MovimientoCorregido {} sin movimiento_original_id", ev.id)
                })?;
            let variacion_str = datos["variacion_monto"]
                .as_str()
                .ok_or_else(|| format!("MovimientoCorregido {} sin variacion_monto", ev.id))?;
            let tipo_original = datos["tipo_original"]
                .as_str()
                .ok_or_else(|| format!("MovimientoCorregido {} sin tipo_original", ev.id))?;
            let variacion_escalada = decimal_str_a_escalado(variacion_str)?;
            let perfil_evento = crate::bd::perfil_de_evento(tx, &ev.id)?;

            let cuenta_id = match datos["cuenta_id"].as_str() {
                Some(cuenta_id) => cuenta_id.to_string(),
                None => tx
                    .query_row(
                        "SELECT cuenta_id FROM movimiento WHERE id = ?1",
                        params![movimiento_id],
                        |fila| fila.get::<_, String>(0),
                    )
                    .map_err(|e| {
                        format!(
                            "MovimientoCorregido {} no encontró el movimiento {}: {e}",
                            ev.id, movimiento_id
                        )
                    })?,
            };
            if !crate::bd::cuenta_pertenece_a_perfil(tx, &cuenta_id, &perfil_evento)
                .map_err(|e| e.to_string())?
            {
                return Err(format!(
                    "MovimientoCorregido {} no pertenece al perfil de la cuenta.",
                    ev.id
                ));
            }

            let orden: i64 = tx
                .query_row(
                    "SELECT COALESCE(MAX(orden) + 1, 1) FROM ajuste
                     WHERE movimiento_original_id = ?1",
                    params![movimiento_id],
                    |fila| fila.get::<_, i64>(0),
                )
                .unwrap_or(1);
            let fecha = normalizar_fecha_evento(
                datos["fecha"].as_str().unwrap_or(&ev.registrado_en),
                &ev.id,
            )?;

            tx.execute(
                "INSERT INTO ajuste
                 (id, movimiento_original_id, cuenta_id, tipo_original, variacion_monto, fecha, orden)
                 VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7)",
                params![
                    id,
                    movimiento_id,
                    cuenta_id,
                    tipo_original,
                    variacion_escalada,
                    fecha,
                    orden
                ],
            )
            .map_err(|e| {
                format!("Error proyectando MovimientoCorregido {}: {e}", ev.id)
            })?;

            // `variacion_monto` se guarda con el signo del movimiento original: un gasto
            // corregido a la baja (-5,00) aumenta el saldo en 5,00.
            let efecto = if tipo_original.eq_ignore_ascii_case("Ingreso") {
                variacion_escalada
            } else {
                -variacion_escalada
            };
            tx.execute(
                "UPDATE cuenta SET saldo = saldo + ?1 WHERE id = ?2",
                params![efecto, cuenta_id],
            )
            .map_err(|e| format!("Error aplicando ajuste {}: {e}", ev.id))?;
        }

        for (perfil_id, grupo_id, cuenta_id, moneda, actualizada_en) in selecciones_grupo {
            tx.execute(
                "INSERT INTO cuenta_por_grupo
                 (perfil_id, grupo_id, cuenta_id, moneda, actualizada_en)
                 VALUES (?1, ?2, ?3, ?4, ?5)",
                params![perfil_id, grupo_id, cuenta_id, moneda, actualizada_en],
            )
            .map_err(|e| e.to_string())?;
        }

        for (ev, datos) in grupos_pendientes {
            if let (Some(id_evento), Some(movimiento_id), Some(grupo_id), Some(gasto_id)) = (
                datos["id_evento"].as_str(),
                datos["movimiento_id"].as_str(),
                datos["grupo_id"].as_str(),
                datos["gasto_id"].as_str(),
            ) {
                tx.execute(
                    "INSERT OR IGNORE INTO eventos_grupo_aplicados
                     (id_evento, movimiento_id, aplicado_en)
                     VALUES (?1, ?2, ?3)",
                    params![id_evento, movimiento_id, ev.registrado_en],
                )
                .map_err(|e| e.to_string())?;

                tx.execute(
                    "INSERT OR IGNORE INTO movimiento_grupo
                     (movimiento_id, id_evento, grupo_id, gasto_id, concepto_grupo, moneda)
                     SELECT m.id, ?1, ?2, ?3, m.nota, c.moneda_codigo
                     FROM movimiento m
                     JOIN cuenta c ON c.id = m.cuenta_id
                     WHERE m.id = ?4",
                    params![id_evento, grupo_id, gasto_id, movimiento_id],
                )
                .map_err(|e| e.to_string())?;
            }
        }

        Ok(())
    }
}

impl RepositorioEventos for RepositorioEventosSqlite {
    fn obtener_device_id(&self) -> Result<String, String> {
        let conn = self.conexion.lock().map_err(|e| e.to_string())?;
        crate::bd::obtener_o_crear_dispositivo_id(&conn).map_err(|e| e.to_string())
    }

    fn listar_eventos_ordenados(&self) -> Result<Vec<EventoLibro>, String> {
        let conn = self.conexion.lock().map_err(|e| e.to_string())?;
        let perfil_id = crate::bd::exigir_perfil_activo(&conn)?;
        Self::leer_eventos_perfil_tx(&conn, &perfil_id)
    }

    fn fusionar_lote_transaccional(
        &self,
        eventos: &[EventoLibro],
    ) -> Result<ResumenFusion, String> {
        let mut conn = self.conexion.lock().map_err(|e| e.to_string())?;
        let tx = conn.transaction().map_err(|e| e.to_string())?;

        // 1. Cargar eventos existentes indexados por `id`
        let existentes_lista = Self::leer_eventos_ordenados_tx(&tx)?;
        let mut existentes_mapa: HashMap<String, EventoLibro> =
            HashMap::with_capacity(existentes_lista.len());
        for ev in existentes_lista {
            existentes_mapa.insert(ev.id.clone(), ev);
        }

        // 2. Validar JSON de cada evento entrante y normalizar su payload canónico
        let mut entrantes_validos = Vec::with_capacity(eventos.len());
        let mut rechazos_previos = Vec::new();

        for ev in eventos {
            if ev.id.trim().is_empty()
                || ev.tipo.trim().is_empty()
                || ev.registrado_en.trim().is_empty()
            {
                rechazos_previos.push(EventoRechazado {
                    id: ev.id.clone(),
                    motivo:
                        "Evento inválido: faltan campos obligatorios (id, tipo o registrado_en)"
                            .to_string(),
                });
                continue;
            }
            match canonizar_json_str(&ev.datos_canonicos) {
                Ok(canonico) => {
                    let mut normalizado = ev.clone();
                    normalizado.datos_canonicos = canonico;
                    entrantes_validos.push(normalizado);
                }
                Err(motivo) => {
                    rechazos_previos.push(EventoRechazado {
                        id: ev.id.clone(),
                        motivo,
                    });
                }
            }
        }

        // 3. Evaluar unión de conjuntos (idempotencia + rechazo por conflicto sin abortar el lote)
        let (nuevos, mut resumen) = evaluar_fusion_lote(&existentes_mapa, &entrantes_validos);
        resumen.total_recibidos = eventos.len();
        resumen.rechazados.extend(rechazos_previos);

        // 4. Insertar los nuevos eventos conservando su id, timestamp y dispositivo originales
        for ev in &nuevos {
            let valor_json: Value = serde_json::from_str(&ev.datos_canonicos)
                .map_err(|e| format!("Error interno serializando evento {}: {e}", ev.id))?;
            crate::bd::insertar_evento_con_id(
                &tx,
                &ev.id,
                &ev.tipo,
                &ev.registrado_en,
                &ev.dispositivo,
                &valor_json,
            )
            .map_err(|e| format!("Error al insertar evento {} en fusión: {e}", ev.id))?;
        }

        // 5. Reconstruir saldos y proyecciones en orden determinista si hubo cambios
        if !nuevos.is_empty() {
            Self::reconstruir_en_tx(&tx)?;
        }

        tx.commit().map_err(|e| e.to_string())?;
        Ok(resumen)
    }

    fn reconstruir_proyecciones_desde_eventos(&self) -> Result<(), String> {
        let mut conn = self.conexion.lock().map_err(|e| e.to_string())?;
        let tx = conn.transaction().map_err(|e| e.to_string())?;
        Self::reconstruir_en_tx(&tx)?;
        tx.commit().map_err(|e| e.to_string())
    }

    fn verificar_integridad(&self) -> Result<ReporteIntegridad, String> {
        let conn = self.conexion.lock().map_err(|e| e.to_string())?;
        let perfil_id = crate::bd::exigir_perfil_activo(&conn)?;
        let eventos = Self::leer_eventos_perfil_tx(&conn, &perfil_id)?;

        let mut saldos_esperados: HashMap<String, i64> = HashMap::new();
        let mut nombres_cuenta: HashMap<String, String> = HashMap::new();
        let mut cuenta_por_movimiento: HashMap<String, String> = HashMap::new();
        let mut discrepancias = Vec::new();

        for ev in &eventos {
            let datos: Value = match serde_json::from_str(&ev.datos_canonicos) {
                Ok(v) => v,
                Err(e) => {
                    discrepancias.push(format!("Evento {} con JSON inválido: {e}", ev.id));
                    continue;
                }
            };

            match ev.tipo.as_str() {
                "CuentaCreada" => {
                    let id = datos["id"].as_str().unwrap_or(&ev.id).to_string();
                    let nombre = datos["nombre"].as_str().unwrap_or(&id).to_string();
                    let saldo_str = datos["saldo_inicial"]
                        .as_str()
                        .or_else(|| datos["saldo"].as_str())
                        .unwrap_or("0");
                    match decimal_str_a_escalado(saldo_str) {
                        Ok(s) => {
                            saldos_esperados.insert(id.clone(), s);
                            nombres_cuenta.insert(id, nombre);
                        }
                        Err(e) => discrepancias.push(format!("Evento {}: {e}", ev.id)),
                    }
                }
                "MovimientoRegistrado" => {
                    if let (Some(mov_id), Some(cta_id), Some(tipo), Some(monto_str)) = (
                        datos["id"].as_str(),
                        datos["cuenta_id"].as_str(),
                        datos["tipo"].as_str(),
                        datos["monto"].as_str(),
                    ) {
                        match decimal_str_a_escalado(monto_str) {
                            Ok(monto) => {
                                let delta = if tipo.eq_ignore_ascii_case("Ingreso") {
                                    monto
                                } else {
                                    -monto
                                };
                                *saldos_esperados.entry(cta_id.to_string()).or_insert(0) += delta;
                                cuenta_por_movimiento
                                    .insert(mov_id.to_string(), cta_id.to_string());
                            }
                            Err(e) => discrepancias.push(format!("Evento {}: {e}", ev.id)),
                        }
                    } else {
                        discrepancias.push(format!(
                            "MovimientoRegistrado {} tiene campos incompletos",
                            ev.id
                        ));
                    }
                }
                "MovimientoCorregido" => {
                    let mov_id = datos["movimiento_original_id"]
                        .as_str()
                        .or_else(|| datos["movimiento_id"].as_str());
                    let var_str = datos["variacion_monto"].as_str();
                    let tipo_original = datos["tipo_original"].as_str().unwrap_or("Gasto");

                    if let (Some(mov_id), Some(var_str)) = (mov_id, var_str) {
                        match (
                            cuenta_por_movimiento.get(mov_id),
                            decimal_str_a_escalado(var_str),
                        ) {
                            (Some(cta_id), Ok(variacion)) => {
                                let efecto = if tipo_original.eq_ignore_ascii_case("Ingreso") {
                                    variacion
                                } else {
                                    -variacion
                                };
                                *saldos_esperados.entry(cta_id.clone()).or_insert(0) += efecto;
                            }
                            (None, _) => discrepancias.push(format!(
                                "Ajuste {} referencia movimiento inexistente {}",
                                ev.id, mov_id
                            )),
                            (_, Err(e)) => discrepancias.push(format!("Evento {}: {e}", ev.id)),
                        }
                    } else {
                        discrepancias.push(format!(
                            "MovimientoCorregido {} tiene campos incompletos",
                            ev.id
                        ));
                    }
                }
                _ => {}
            }
        }

        let mut stmt = conn
            .prepare(
                "SELECT c.id, c.nombre, c.saldo
                 FROM cuenta c
                 LEFT JOIN cuenta_propietario cp ON cp.cuenta_id = c.id
                 WHERE COALESCE(cp.perfil_id, 'perfil-legado') = ?1",
            )
            .map_err(|e| e.to_string())?;
        let filas = stmt
            .query_map([&perfil_id], |row| {
                Ok((
                    row.get::<_, String>(0)?,
                    row.get::<_, String>(1)?,
                    row.get::<_, i64>(2)?,
                ))
            })
            .map_err(|e| e.to_string())?;

        let mut cuentas_bd: HashMap<String, (String, i64)> = HashMap::new();
        for fila in filas {
            let (id, nombre, saldo) = fila.map_err(|e| e.to_string())?;
            cuentas_bd.insert(id, (nombre, saldo));
        }

        for (id, saldo_evento) in &saldos_esperados {
            match cuentas_bd.get(id) {
                Some((nombre, saldo_actual)) if saldo_actual != saldo_evento => {
                    discrepancias.push(format!(
                        "Saldo inconsistente en cuenta '{}' ({}): en SQLite es {} pero los eventos suman {}",
                        nombre, id, saldo_actual, saldo_evento
                    ));
                }
                None => {
                    let nombre = nombres_cuenta.get(id).map(String::as_str).unwrap_or(id);
                    discrepancias.push(format!(
                        "La cuenta '{}' ({}) existe en los eventos pero falta en la proyección",
                        nombre, id
                    ));
                }
                _ => {}
            }
        }

        Ok(ReporteIntegridad {
            integro: discrepancias.is_empty(),
            total_eventos_verificados: eventos.len(),
            cuentas_verificadas: cuentas_bd.len(),
            discrepancias,
        })
    }
}

#[cfg(test)]
mod pruebas {
    use super::*;
    use crate::bd::migrar;
    use rusqlite::Connection;
    use serde_json::json;

    #[test]
    fn reconstruye_tasas_registradas_y_eliminadas_desde_eventos() {
        let mut conn = Connection::open_in_memory().unwrap();
        migrar(&mut conn).unwrap();

        crate::bd::insertar_evento_con_id(
            &conn,
            "ev-tasa-alta",
            "TasaRegistrada",
            "2026-11-20T10:00:00Z",
            "servidor",
            &json!({
                "tasa_id": "99",
                "moneda_origen": "VES",
                "moneda_destino": "USD",
                "valor": "887.96",
                "fecha": "2026-11-20",
                "fuente": "QA"
            }),
        )
        .unwrap();
        crate::bd::insertar_evento_con_id(
            &conn,
            "ev-tasa-baja",
            "TasaEliminada",
            "2026-11-21T10:00:00Z",
            "servidor",
            &json!({ "tasa_id": "99" }),
        )
        .unwrap();

        let repositorio = RepositorioEventosSqlite::new(conn);
        repositorio
            .reconstruir_proyecciones_desde_eventos()
            .unwrap();

        let conexion = repositorio.conexion.lock().unwrap();
        let (valor, eliminada): (String, i64) = conexion
            .query_row(
                "SELECT valor, eliminada FROM tasas WHERE tasa_id = 99",
                [],
                |fila| Ok((fila.get(0)?, fila.get(1)?)),
            )
            .unwrap();
        assert_eq!(valor, "887.96");
        assert_eq!(eliminada, 1);
    }

    #[test]
    fn reconstruye_fecha_de_ajuste_legacy_desde_timestamp_rfc3339() {
        let mut conn = Connection::open_in_memory().unwrap();
        migrar(&mut conn).unwrap();

        crate::bd::insertar_evento_con_id(
            &conn,
            "ev-cuenta-fecha",
            "CuentaCreada",
            "2026-10-22T00:00:00Z",
            "dispositivo",
            &json!({
                "id": "cuenta-fecha",
                "nombre": "Cuenta de prueba",
                "tipo": "Efectivo",
                "moneda_codigo": "USD",
                "saldo_inicial": "100.00",
            }),
        )
        .unwrap();
        crate::bd::insertar_evento_con_id(
            &conn,
            "ev-movimiento-fecha",
            "MovimientoRegistrado",
            "2026-10-22T01:00:00Z",
            "dispositivo",
            &json!({
                "id": "movimiento-fecha",
                "cuenta_id": "cuenta-fecha",
                "tipo": "Ingreso",
                "monto": "50.00",
                "fecha": "2026-10-22",
            }),
        )
        .unwrap();
        crate::bd::insertar_evento_con_id(
            &conn,
            "ev-ajuste-fecha",
            "MovimientoCorregido",
            "2026-10-23T03:56:43.044241352+00:00",
            "dispositivo",
            &json!({
                "id": "ajuste-fecha",
                "movimiento_original_id": "movimiento-fecha",
                "cuenta_id": "cuenta-fecha",
                "tipo_original": "Ingreso",
                "variacion_monto": "-20.00",
            }),
        )
        .unwrap();

        let repositorio = RepositorioEventosSqlite::new(conn);
        repositorio
            .reconstruir_proyecciones_desde_eventos()
            .unwrap();

        let conexion = repositorio.conexion.lock().unwrap();
        let fecha: String = conexion
            .query_row(
                "SELECT fecha FROM ajuste WHERE id = 'ajuste-fecha'",
                [],
                |fila| fila.get(0),
            )
            .unwrap();
        assert_eq!(fecha, "2026-10-23");
    }

    #[test]
    fn verificar_integridad_detecta_un_saldo_corruptido_y_lo_confirma_tras_reconstruir() {
        let mut conn = Connection::open_in_memory().unwrap();
        migrar(&mut conn).unwrap();

        crate::bd::insertar_evento_con_id(
            &conn,
            "ev-cuenta",
            "CuentaCreada",
            "2026-11-20T10:00:00Z",
            "disp-a",
            &json!({
                "id": "cuenta-1",
                "nombre": "Efectivo USD",
                "tipo": "Efectivo",
                "moneda_codigo": "USD",
                "saldo_inicial": "100.00",
            }),
        )
        .unwrap();
        crate::bd::insertar_evento_con_id(
            &conn,
            "ev-ingreso",
            "MovimientoRegistrado",
            "2026-11-20T11:00:00Z",
            "disp-a",
            &json!({
                "id": "mov-1",
                "cuenta_id": "cuenta-1",
                "tipo": "Ingreso",
                "monto": "50.00",
                "fecha": "2026-11-20",
            }),
        )
        .unwrap();

        let repositorio = RepositorioEventosSqlite::new(conn);
        repositorio
            .reconstruir_proyecciones_desde_eventos()
            .unwrap();

        let informe = repositorio.verificar_integridad().unwrap();
        assert!(informe.integro, "{:?}", informe.discrepancias);
        assert_eq!(informe.total_eventos_verificados, 2);
        assert_eq!(informe.cuentas_verificadas, 1);

        // Corromper solo la proyección, nunca los eventos.
        {
            let conexion = repositorio.conexion.lock().unwrap();
            conexion
                .execute(
                    "UPDATE cuenta SET saldo = ?1 WHERE id = ?2",
                    params![15_000_000_000i64 - 1, "cuenta-1"],
                )
                .unwrap();
        }

        let informe = repositorio.verificar_integridad().unwrap();
        assert!(!informe.integro);
        assert_eq!(informe.discrepancias.len(), 1);
        assert!(
            informe.discrepancias[0].contains("Saldo inconsistente"),
            "{:?}",
            informe.discrepancias
        );

        repositorio
            .reconstruir_proyecciones_desde_eventos()
            .unwrap();
        assert!(repositorio.verificar_integridad().unwrap().integro);
    }
}
