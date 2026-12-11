use std::collections::HashMap;
use std::sync::Mutex;

use rusqlite::{Connection, OptionalExtension, params};
use rust_decimal::Decimal;
use rust_decimal::prelude::ToPrimitive;
use serde_json::json;
use uuid::Uuid;

use aplicacion::{
    motor_sugerencias::MovimientoHistorial,
    puertos::{Reloj, RepositorioMovimientos},
};
use contrato::movimiento::{MovimientoDTO, TipoMovimientoDTO};
use dominio::categoria::{Categoria, TipoCategoria};
use dominio::movimiento::{Ajuste, Movimiento, TipoMovimiento};

const ESCALA_MONTOS: i64 = 100_000_000; // 10^8

fn decimal_a_escalado(monto: Decimal) -> Result<i64, String> {
    let escalado = monto
        .checked_mul(Decimal::from(ESCALA_MONTOS))
        .ok_or_else(|| "Desbordamiento al escalar el monto".to_string())?;

    escalado
        .trunc()
        .to_i64()
        .ok_or_else(|| "El monto excede el rango permitido por SQLite (i64)".to_string())
}

fn escalado_a_decimal(valor: i64) -> Decimal {
    Decimal::new(valor, 8).normalize()
}

// funciones auxiliares

fn tipo_a_texto(tipo: TipoMovimiento) -> &'static str {
    match tipo {
        TipoMovimiento::Ingreso => "Ingreso",
        TipoMovimiento::Gasto => "Gasto",
    }
}

fn texto_a_tipo(valor: &str) -> Result<TipoMovimiento, String> {
    match valor {
        "Ingreso" => Ok(TipoMovimiento::Ingreso),
        "Gasto" => Ok(TipoMovimiento::Gasto),
        _ => Err(format!("Tipo de movimiento inválido: {valor}")),
    }
}

fn obtener_nombre_categoria(
    conn: &Connection,
    categoria_id: &Uuid,
) -> Result<Option<String>, String> {
    conn.query_row(
        "
        SELECT
            CASE
                WHEN p.nombre IS NOT NULL THEN p.nombre || ' › ' || c.nombre
                ELSE c.nombre
            END AS categoria_nombre
        FROM categoria c
        LEFT JOIN categoria p ON p.id = c.padre_id
        WHERE c.id = ?1
        ",
        params![categoria_id.to_string()],
        |row| row.get::<_, String>(0),
    )
    .optional()
    .map_err(|e| format!("No se pudo obtener el nombre de la categoría: {e}"))
}

fn cargar_movimiento_desde(conn: &Connection, id: &Uuid) -> Result<Movimiento, String> {
    let perfil_id = crate::bd::exigir_perfil_activo(conn)?;
    let fila = conn
        .query_row(
            "
            SELECT m.id, m.cuenta_id, m.tipo, m.monto, m.fecha, m.categoria_id, m.nota
            FROM movimiento m
            LEFT JOIN cuenta_propietario cp ON cp.cuenta_id = m.cuenta_id
            WHERE m.id = ?1
              AND COALESCE(cp.perfil_id, 'perfil-legado') = ?2
            ",
            params![id.to_string(), perfil_id],
            |row| {
                Ok((
                    row.get::<_, String>(0)?,
                    row.get::<_, String>(1)?,
                    row.get::<_, String>(2)?,
                    row.get::<_, i64>(3)?,
                    row.get::<_, String>(4)?,
                    row.get::<_, String>(5)?,
                    row.get::<_, Option<String>>(6)?,
                ))
            },
        )
        .map_err(|e| format!("Movimiento no encontrado: {e}"))?;

    Ok(Movimiento {
        id: Uuid::parse_str(&fila.0).map_err(|e| e.to_string())?,
        cuenta_id: Uuid::parse_str(&fila.1).map_err(|e| e.to_string())?,
        tipo: texto_a_tipo(&fila.2)?,
        monto: escalado_a_decimal(fila.3),
        fecha: crate::fechas::parsear_fecha_almacenada(&fila.4)?,
        categoria_id: Uuid::parse_str(&fila.5).map_err(|e| e.to_string())?,
        nota: fila.6,
    })
}

fn calcular_monto_resultante_ajuste(
    conn: &Connection,
    movimiento_original_id: &Uuid,
    ajuste_id: &Uuid,
) -> Result<Decimal, String> {
    let monto_original_raw: i64 = conn
        .query_row(
            "SELECT monto FROM movimiento WHERE id = ?1",
            params![movimiento_original_id.to_string()],
            |row| row.get(0),
        )
        .map_err(|e| format!("No se pudo obtener el monto original: {e}"))?;
    let mut monto_resultante = escalado_a_decimal(monto_original_raw);

    let orden: i64 = conn
        .query_row(
            "SELECT orden FROM ajuste WHERE id = ?1",
            params![ajuste_id.to_string()],
            |row| row.get(0),
        )
        .map_err(|e| format!("No se pudo obtener el orden de la corrección: {e}"))?;
    let mut stmt = conn
        .prepare(
            "SELECT variacion_monto
             FROM ajuste
             WHERE movimiento_original_id = ?1 AND orden <= ?2
             ORDER BY orden ASC",
        )
        .map_err(|e| format!("No se pudieron consultar las correcciones: {e}"))?;
    let variaciones = stmt
        .query_map(params![movimiento_original_id.to_string(), orden], |row| {
            row.get::<_, i64>(0)
        })
        .map_err(|e| format!("No se pudieron leer las correcciones: {e}"))?;

    for variacion in variaciones {
        let variacion_raw = variacion.map_err(|e| e.to_string())?;
        monto_resultante += escalado_a_decimal(variacion_raw);
    }

    Ok(monto_resultante.normalize())
}

pub struct RepositorioMovimientosSqlite {
    pub conexion: Mutex<Connection>,
    reloj: Box<dyn Reloj>,
}

impl RepositorioMovimientosSqlite {
    pub fn new(conn: Connection) -> Self {
        Self::nuevo_con_reloj(conn, Box::new(crate::RelojSistema))
    }

    pub fn nuevo_con_reloj(conn: Connection, reloj: Box<dyn Reloj>) -> Self {
        Self {
            conexion: Mutex::new(conn),
            reloj,
        }
    }
}

impl RepositorioMovimientos for RepositorioMovimientosSqlite {
    fn obtener_historial_para_sugerencias(&self) -> Result<Vec<MovimientoHistorial>, String> {
        let conexion = self.conexion.lock().map_err(|e| e.to_string())?;
        let perfil_id = crate::bd::exigir_perfil_activo(&conexion)?;
        let mut consulta = conexion
            .prepare(
                "SELECT m.categoria_id, m.nota, m.fecha, m.rowid
                 FROM movimiento m
                 LEFT JOIN cuenta_propietario cp ON cp.cuenta_id = m.cuenta_id
                 WHERE m.tipo = 'Gasto'
                   AND m.nota IS NOT NULL
                   AND length(trim(m.nota)) > 0
                   AND COALESCE(cp.perfil_id, 'perfil-legado') = ?1
                 ORDER BY m.fecha DESC, m.rowid DESC",
            )
            .map_err(|e| format!("No se pudo consultar el historial para sugerencias: {e}"))?;
        let filas = consulta
            .query_map([perfil_id], |fila| {
                Ok(MovimientoHistorial {
                    categoria_id: fila.get(0)?,
                    nota: fila.get(1)?,
                    fecha: fila.get(2)?,
                    orden: fila.get(3)?,
                })
            })
            .map_err(|e| format!("No se pudo leer el historial para sugerencias: {e}"))?;
        filas
            .collect::<Result<Vec<_>, _>>()
            .map_err(|e| format!("No se pudo leer una fila del historial: {e}"))
    }

    fn guardar_movimiento(&self, movimiento: &Movimiento) -> Result<MovimientoDTO, String> {
        let mut conn = self.conexion.lock().map_err(|e| e.to_string())?;

        let tx = conn.transaction().map_err(|e| e.to_string())?;
        let perfil_id = crate::bd::exigir_perfil_activo(&tx)?;
        if !crate::bd::cuenta_pertenece_a_perfil(&tx, &movimiento.cuenta_id.to_string(), &perfil_id)
            .map_err(|e| e.to_string())?
        {
            return Err("No se encontró una cuenta de tu perfil.".to_string());
        }
        if !crate::bd::categoria_visible_para_perfil(
            &tx,
            &movimiento.categoria_id.to_string(),
            &perfil_id,
        )
        .map_err(|e| e.to_string())?
        {
            return Err("La categoría no pertenece a tu perfil.".to_string());
        }

        let efecto = match movimiento.tipo {
            TipoMovimiento::Ingreso => movimiento.monto,
            TipoMovimiento::Gasto => -movimiento.monto,
        };
        let monto_escalado = decimal_a_escalado(movimiento.monto)?;

        tx.execute(
            "
        INSERT INTO movimiento
            (id, cuenta_id, tipo, monto, fecha, categoria_id, nota)
        VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7)
        ",
            params![
                movimiento.id.to_string(),
                movimiento.cuenta_id.to_string(),
                tipo_a_texto(movimiento.tipo),
                monto_escalado,
                movimiento.fecha.to_string(),
                movimiento.categoria_id.to_string(),
                movimiento.nota,
            ],
        )
        .map_err(|e| format!("Error al guardar el movimiento: {e}"))?;

        let datos_evento = json!({
            "id": movimiento.id.to_string(),
            "cuenta_id": movimiento.cuenta_id.to_string(),
            "tipo": tipo_a_texto(movimiento.tipo),
            "monto": movimiento.monto.to_string(),
            "fecha": movimiento.fecha.to_string(),
            "categoria_id": movimiento.categoria_id.to_string(),
            "nota": movimiento.nota,
        });

        crate::bd::insertar_evento(
            &tx,
            "MovimientoRegistrado",
            &datos_evento,
            self.reloj.as_ref(),
        )
        .map_err(|e| e.to_string())?;

        let saldo_actual_raw: i64 = tx
            .query_row(
                "SELECT saldo FROM cuenta
                 WHERE id = ?1
                   AND COALESCE(
                       (SELECT perfil_id FROM cuenta_propietario
                        WHERE cuenta_id = cuenta.id),
                       'perfil-legado'
                   ) = ?2",
                params![movimiento.cuenta_id.to_string(), perfil_id],
                |row| row.get(0),
            )
            .map_err(|e| format!("No se pudo obtener el saldo: {e}"))?;

        let saldo = escalado_a_decimal(saldo_actual_raw);
        let nuevo_saldo = saldo + efecto;
        let nuevo_saldo_escalado = decimal_a_escalado(nuevo_saldo)?;

        tx.execute(
            "UPDATE cuenta SET saldo = ?1
             WHERE id = ?2
               AND COALESCE(
                   (SELECT perfil_id FROM cuenta_propietario
                    WHERE cuenta_id = cuenta.id),
                   'perfil-legado'
               ) = ?3",
            params![
                nuevo_saldo_escalado,
                movimiento.cuenta_id.to_string(),
                perfil_id
            ],
        )
        .map_err(|e| format!("No se pudo actualizar el saldo: {e}"))?;

        let categoria_nombre = obtener_nombre_categoria(&tx, &movimiento.categoria_id)?;

        tx.commit()
            .map_err(|e| format!("Error al confirmar el movimiento: {e}"))?;

        Ok(MovimientoDTO {
            id: movimiento.id.to_string(),
            cuenta_id: movimiento.cuenta_id.to_string(),
            tipo: match movimiento.tipo {
                TipoMovimiento::Ingreso => TipoMovimientoDTO::Ingreso,
                TipoMovimiento::Gasto => TipoMovimientoDTO::Gasto,
            },
            monto: movimiento.monto.to_string(),
            monto_resultante: movimiento.monto.to_string(),
            fecha: movimiento.fecha.to_string(),
            categoria_id: Some(movimiento.categoria_id.to_string()),
            categoria_nombre,
            nota: movimiento.nota.clone(),
            es_correccion: false,
            movimiento_original_id: None,
            gasto_grupo: false,
            grupo_id: None,
            grupo_gasto_id: None,
        })
    }

    fn guardar_ajuste(&self, ajuste: &Ajuste) -> Result<MovimientoDTO, String> {
        let mut conn = self.conexion.lock().map_err(|e| e.to_string())?;

        let tx = conn.transaction().map_err(|e| e.to_string())?;
        let perfil_id = crate::bd::exigir_perfil_activo(&tx)?;
        if !crate::bd::cuenta_pertenece_a_perfil(&tx, &ajuste.cuenta_id.to_string(), &perfil_id)
            .map_err(|e| e.to_string())?
        {
            return Err("No se encontró una cuenta de tu perfil.".to_string());
        }
        let movimiento_original = cargar_movimiento_desde(&tx, &ajuste.movimiento_original_id)?;
        if movimiento_original.cuenta_id != ajuste.cuenta_id {
            return Err("El movimiento no pertenece a la cuenta indicada.".to_string());
        }
        let fecha_ajuste = self.reloj.ahora().date_naive().to_string();

        let efecto = match ajuste.tipo_original {
            TipoMovimiento::Ingreso => ajuste.variacion_monto,
            TipoMovimiento::Gasto => -ajuste.variacion_monto,
        };
        let variacion_escalada = decimal_a_escalado(ajuste.variacion_monto)?;

        tx.execute(
            "
            INSERT INTO ajuste
                (id, movimiento_original_id, cuenta_id, tipo_original, variacion_monto, fecha, orden)
            VALUES (
                ?1, ?2, ?3, ?4, ?5, ?6,
                COALESCE(
                    (SELECT MAX(orden) + 1
                     FROM ajuste
                     WHERE movimiento_original_id = ?2),
                    1
                )
            )
            ",
            params![
                ajuste.id.to_string(),
                ajuste.movimiento_original_id.to_string(),
                ajuste.cuenta_id.to_string(),
                tipo_a_texto(ajuste.tipo_original),
                variacion_escalada,
                fecha_ajuste,
            ],
        )
        .map_err(|e| format!("Error al guardar el ajuste: {e}"))?;

        let datos_evento = json!({
            "id": ajuste.id.to_string(),
            "movimiento_original_id": ajuste.movimiento_original_id.to_string(),
            "cuenta_id": ajuste.cuenta_id.to_string(),
            "tipo_original": tipo_a_texto(ajuste.tipo_original),
            "variacion_monto": ajuste.variacion_monto.to_string(),
            "fecha": fecha_ajuste,
        });

        crate::bd::insertar_evento(
            &tx,
            "MovimientoCorregido",
            &datos_evento,
            self.reloj.as_ref(),
        )
        .map_err(|e| e.to_string())?;

        let saldo_actual_raw: i64 = tx
            .query_row(
                "SELECT saldo FROM cuenta
                 WHERE id = ?1
                   AND COALESCE(
                       (SELECT perfil_id FROM cuenta_propietario
                        WHERE cuenta_id = cuenta.id),
                       'perfil-legado'
                   ) = ?2",
                params![ajuste.cuenta_id.to_string(), perfil_id],
                |row| row.get(0),
            )
            .map_err(|e| format!("No se pudo obtener el saldo: {e}"))?;

        let saldo = escalado_a_decimal(saldo_actual_raw);
        let nuevo_saldo = saldo + efecto;
        let nuevo_saldo_escalado = decimal_a_escalado(nuevo_saldo)?;

        tx.execute(
            "UPDATE cuenta SET saldo = ?1
             WHERE id = ?2
               AND COALESCE(
                   (SELECT perfil_id FROM cuenta_propietario
                    WHERE cuenta_id = cuenta.id),
                   'perfil-legado'
               ) = ?3",
            params![
                nuevo_saldo_escalado,
                ajuste.cuenta_id.to_string(),
                perfil_id
            ],
        )
        .map_err(|e| format!("No se pudo actualizar el saldo: {e}"))?;

        let monto_resultante =
            calcular_monto_resultante_ajuste(&tx, &ajuste.movimiento_original_id, &ajuste.id)?;
        let categoria_nombre = obtener_nombre_categoria(&tx, &movimiento_original.categoria_id)?;

        tx.commit()
            .map_err(|e| format!("Error al confirmar el ajuste: {e}"))?;

        Ok(MovimientoDTO {
            id: ajuste.id.to_string(),
            cuenta_id: ajuste.cuenta_id.to_string(),
            tipo: match ajuste.tipo_original {
                TipoMovimiento::Ingreso => TipoMovimientoDTO::Ingreso,
                TipoMovimiento::Gasto => TipoMovimientoDTO::Gasto,
            },
            monto: ajuste.variacion_monto.to_string(),
            monto_resultante: monto_resultante.to_string(),
            fecha: movimiento_original.fecha.to_string(),
            categoria_id: Some(movimiento_original.categoria_id.to_string()),
            categoria_nombre,
            nota: None,
            es_correccion: true,
            movimiento_original_id: Some(ajuste.movimiento_original_id.to_string()),
            gasto_grupo: false,
            grupo_id: None,
            grupo_gasto_id: None,
        })
    }

    fn obtener_movimiento_por_id(&self, id: &Uuid) -> Result<Movimiento, String> {
        let conn = self.conexion.lock().map_err(|e| e.to_string())?;
        cargar_movimiento_desde(&conn, id)
    }

    fn obtener_ajustes_de_movimiento(&self, original_id: &Uuid) -> Result<Vec<Ajuste>, String> {
        let conn = self.conexion.lock().map_err(|e| e.to_string())?;
        let perfil_id = crate::bd::exigir_perfil_activo(&conn)?;

        let mut stmt = conn
            .prepare(
                "
            SELECT a.id, a.movimiento_original_id, a.cuenta_id,
                   a.tipo_original, a.variacion_monto
            FROM ajuste a
            JOIN movimiento m ON m.id = a.movimiento_original_id
            LEFT JOIN cuenta_propietario cp ON cp.cuenta_id = a.cuenta_id
            WHERE a.movimiento_original_id = ?1
              AND COALESCE(cp.perfil_id, 'perfil-legado') = ?2
            ORDER BY a.orden ASC
            ",
            )
            .map_err(|e| e.to_string())?;

        let filas = stmt
            .query_map(params![original_id.to_string(), perfil_id], |row| {
                Ok((
                    row.get::<_, String>(0)?,
                    row.get::<_, String>(1)?,
                    row.get::<_, String>(2)?,
                    row.get::<_, String>(3)?,
                    row.get::<_, i64>(4)?,
                ))
            })
            .map_err(|e| e.to_string())?;

        filas
            .map(|fila| {
                let (id, movimiento_original_id, cuenta_id, tipo_original, variacion_monto_raw) =
                    fila.map_err(|e| e.to_string())?;

                Ok(Ajuste {
                    id: Uuid::parse_str(&id).map_err(|e| e.to_string())?,
                    movimiento_original_id: Uuid::parse_str(&movimiento_original_id)
                        .map_err(|e| e.to_string())?,
                    cuenta_id: Uuid::parse_str(&cuenta_id).map_err(|e| e.to_string())?,
                    tipo_original: texto_a_tipo(&tipo_original)?,
                    variacion_monto: escalado_a_decimal(variacion_monto_raw),
                })
            })
            .collect()
    }

    fn obtener_categorias(&self) -> Result<Vec<Categoria>, String> {
        let conn = self.conexion.lock().map_err(|e| e.to_string())?;
        let perfil_id = crate::bd::exigir_perfil_activo(&conn)?;

        let mut stmt = conn
            .prepare(
                "
            SELECT c.id, c.nombre, c.tipo, c.padre_id, c.archivada
            FROM categoria c
            LEFT JOIN categoria_propietario cp ON cp.categoria_id = c.id
            WHERE c.archivada = 0
              AND (cp.perfil_id IS NULL OR cp.perfil_id = ?1)
            ",
            )
            .map_err(|e| e.to_string())?;

        let filas = stmt
            .query_map([&perfil_id], |row| {
                Ok((
                    row.get::<_, String>(0)?,
                    row.get::<_, String>(1)?,
                    row.get::<_, String>(2)?,
                    row.get::<_, Option<String>>(3)?,
                    row.get::<_, i64>(4)? != 0,
                ))
            })
            .map_err(|e| e.to_string())?;

        filas
            .map(|fila| {
                let (id, nombre, tipo, padre_id, archivada) = fila.map_err(|e| e.to_string())?;

                Ok(Categoria {
                    id: Uuid::parse_str(&id).map_err(|e| e.to_string())?,
                    nombre,
                    tipo: match tipo.as_str() {
                        "Ingreso" => TipoCategoria::Ingreso,
                        "Gasto" => TipoCategoria::Gasto,
                        otro => return Err(format!("Tipo de categoría inválido: {otro}")),
                    },
                    padre_id: padre_id
                        .map(|id| Uuid::parse_str(&id))
                        .transpose()
                        .map_err(|e| format!("El id de categoría padre no es válido: {e}"))?,
                    archivada,
                })
            })
            .collect()
    }

    fn obtener_historial_de_cuenta(&self, cuenta_id: &Uuid) -> Result<Vec<MovimientoDTO>, String> {
        let conn = self.conexion.lock().map_err(|e| e.to_string())?;
        let perfil_id = crate::bd::exigir_perfil_activo(&conn)?;
        if !crate::bd::cuenta_pertenece_a_perfil(&conn, &cuenta_id.to_string(), &perfil_id)
            .map_err(|e| e.to_string())?
        {
            return Err("No se encontró una cuenta de tu perfil.".to_string());
        }

        let mut stmt = conn
            .prepare(
                "
            SELECT
                movs.id,
                movs.cuenta_id,
                movs.tipo,
                movs.monto,
                movs.fecha,
                movs.categoria_id,
                CASE
                    WHEN p.nombre IS NOT NULL THEN p.nombre || ' › ' || c.nombre
                    ELSE c.nombre
                END AS categoria_nombre,
                movs.nota,
                movs.es_correccion,
                movs.movimiento_original_id,
                movs.orden_evento
            FROM (
                SELECT
                    m.id AS id,
                    m.cuenta_id AS cuenta_id,
                    m.tipo AS tipo,
                    m.monto AS monto,
                    m.fecha AS fecha,
                    m.categoria_id AS categoria_id,
                    m.nota AS nota,
                    0 AS es_correccion,
                    NULL AS movimiento_original_id,
                    0 AS orden_evento,
                    m.rowid AS orden_movimiento
                FROM movimiento m
                WHERE m.cuenta_id = ?1
                  AND COALESCE(
                      (SELECT perfil_id FROM cuenta_propietario
                       WHERE cuenta_id = m.cuenta_id),
                      'perfil-legado'
                  ) = ?2

                UNION ALL

                SELECT
                    a.id AS id,
                    a.cuenta_id AS cuenta_id,
                    a.tipo_original AS tipo,
                    a.variacion_monto AS monto,
                    a.fecha AS fecha,
                    m.categoria_id AS categoria_id,
                    NULL AS nota,
                    1 AS es_correccion,
                    a.movimiento_original_id AS movimiento_original_id,
                    a.orden AS orden_evento,
                    m.rowid AS orden_movimiento
                FROM ajuste a
                INNER JOIN movimiento m
                    ON m.id = a.movimiento_original_id
                WHERE a.cuenta_id = ?1
                  AND COALESCE(
                      (SELECT perfil_id FROM cuenta_propietario
                       WHERE cuenta_id = a.cuenta_id),
                      'perfil-legado'
                  ) = ?2
            ) movs
            LEFT JOIN categoria c ON c.id = movs.categoria_id
            LEFT JOIN categoria p ON p.id = c.padre_id
            ORDER BY movs.fecha DESC,
                     movs.orden_movimiento DESC,
                     movs.es_correccion ASC,
                     movs.movimiento_original_id ASC,
                     movs.orden_evento DESC
            ",
            )
            .map_err(|e| format!("No se pudo preparar el historial: {e}"))?;

        let filas = stmt
            .query_map(params![cuenta_id.to_string(), perfil_id], |row| {
                Ok((
                    row.get::<_, String>(0)?,
                    row.get::<_, String>(1)?,
                    row.get::<_, String>(2)?,
                    row.get::<_, i64>(3)?,
                    row.get::<_, String>(4)?,
                    row.get::<_, String>(5)?,
                    row.get::<_, Option<String>>(6)?,
                    row.get::<_, Option<String>>(7)?,
                    row.get::<_, i64>(8)? != 0,
                    row.get::<_, Option<String>>(9)?,
                    row.get::<_, i64>(10)?,
                ))
            })
            .map_err(|e| format!("No se pudo consultar el historial: {e}"))?;

        let filas = filas
            .collect::<Result<Vec<_>, _>>()
            .map_err(|e| format!("No se pudieron leer las filas del historial: {e}"))?;

        let mut montos_originales = HashMap::new();
        let mut correcciones_por_original: HashMap<String, Vec<(String, Decimal, i64)>> =
            HashMap::new();
        for fila in &filas {
            if fila.8 {
                if let Some(original_id) = fila.9.clone() {
                    let variacion = escalado_a_decimal(fila.3);
                    correcciones_por_original
                        .entry(original_id)
                        .or_default()
                        .push((fila.0.clone(), variacion, fila.10));
                }
            } else {
                montos_originales.insert(fila.0.clone(), escalado_a_decimal(fila.3));
            }
        }

        let mut montos_resultantes = HashMap::new();
        for (original_id, mut correcciones) in correcciones_por_original {
            let Some(mut monto_actual) = montos_originales.get(&original_id).copied() else {
                continue;
            };
            correcciones.sort_by_key(|(_, _, orden)| *orden);
            for (id, variacion, _) in correcciones {
                monto_actual += variacion;
                montos_resultantes.insert(id, monto_actual.normalize().to_string());
            }
        }

        filas
            .into_iter()
            .map(
                |(
                    id,
                    cuenta_id,
                    tipo,
                    monto_raw,
                    fecha,
                    categoria_id,
                    categoria_nombre,
                    nota,
                    es_correccion,
                    movimiento_original_id,
                    _orden_evento,
                )| {
                    let tipo = match tipo.as_str() {
                        "Ingreso" => TipoMovimientoDTO::Ingreso,
                        "Gasto" => TipoMovimientoDTO::Gasto,
                        otro => {
                            return Err(format!(
                                "Tipo de movimiento inválido en el historial: {otro}"
                            ));
                        }
                    };
                    let monto = escalado_a_decimal(monto_raw).to_string();
                    let marcador_grupo: Option<(String, String)> = conn
                        .query_row(
                            "SELECT grupo_id, gasto_id
                         FROM movimiento_grupo
                         WHERE movimiento_id = ?1",
                            params![id],
                            |row| Ok((row.get(0)?, row.get(1)?)),
                        )
                        .optional()
                        .map_err(|e| e.to_string())?;

                    Ok(MovimientoDTO {
                        id: id.clone(),
                        cuenta_id,
                        tipo,
                        monto: monto.clone(),
                        monto_resultante: if es_correccion {
                            montos_resultantes
                                .get(&id)
                                .cloned()
                                .unwrap_or_else(|| monto.clone())
                        } else {
                            monto.clone()
                        },
                        fecha: crate::fechas::normalizar_fecha_almacenada(&fecha)?,
                        categoria_id: Some(categoria_id),
                        categoria_nombre,
                        nota,
                        es_correccion,
                        movimiento_original_id,
                        gasto_grupo: marcador_grupo.is_some(),
                        grupo_id: marcador_grupo.as_ref().map(|valor| valor.0.clone()),
                        grupo_gasto_id: marcador_grupo.map(|valor| valor.1),
                    })
                },
            )
            .collect()
    }

    fn movimiento_es_de_grupo(&self, movimiento_id: &Uuid) -> Result<bool, String> {
        let conn = self.conexion.lock().map_err(|e| e.to_string())?;
        let perfil_id = crate::bd::exigir_perfil_activo(&conn)?;
        let existe: Option<String> = conn
            .query_row(
                "SELECT mg.movimiento_id
                 FROM movimiento_grupo mg
                 JOIN movimiento m ON m.id = mg.movimiento_id
                 LEFT JOIN cuenta_propietario cp ON cp.cuenta_id = m.cuenta_id
                 WHERE mg.movimiento_id = ?1
                   AND COALESCE(cp.perfil_id, 'perfil-legado') = ?2",
                params![movimiento_id.to_string(), perfil_id],
                |row| row.get(0),
            )
            .optional()
            .map_err(|e| e.to_string())?;
        Ok(existe.is_some())
    }

    fn listar_partes_grupo_pendientes(
        &self,
    ) -> Result<Vec<contrato::ParteGrupoPendienteDTO>, String> {
        let conn = self.conexion.lock().map_err(|e| e.to_string())?;
        let perfil_id = crate::bd::exigir_perfil_activo(&conn)?;
        let mut stmt = conn
            .prepare(
                "SELECT id_evento, grupo_id, gasto_id, concepto, fecha, moneda,
                        monto_parte, incluye_redondeo, posicion_cursor
                 FROM partes_grupo_pendientes
                 WHERE perfil_id = ?1
                 ORDER BY posicion_cursor ASC",
            )
            .map_err(|e| e.to_string())?;
        let filas = stmt
            .query_map([perfil_id], |row| {
                let monto_parte_raw: i64 = row.get(6)?;
                Ok(contrato::ParteGrupoPendienteDTO {
                    id_evento: row.get(0)?,
                    grupo_id: row.get(1)?,
                    gasto_id: row.get(2)?,
                    concepto: row.get(3)?,
                    fecha: row.get(4)?,
                    moneda: row.get(5)?,
                    monto_parte: escalado_a_decimal(monto_parte_raw).to_string(),
                    incluye_redondeo: row.get::<_, i64>(7)? != 0,
                    posicion_cursor: row.get::<_, i64>(8)? as u64,
                })
            })
            .map_err(|e| e.to_string())?;
        filas
            .collect::<Result<Vec<_>, _>>()
            .map_err(|e| e.to_string())
    }

    fn listar_partes_grupo_pendientes_por_grupo(
        &self,
        grupo_id: &str,
    ) -> Result<Vec<contrato::ParteGrupoPendienteDTO>, String> {
        let todas = self.listar_partes_grupo_pendientes()?;
        Ok(todas
            .into_iter()
            .filter(|parte| parte.grupo_id == grupo_id)
            .collect())
    }

    fn eliminar_parte_grupo_pendiente(&self, id_evento: &str) -> Result<(), String> {
        let conn = self.conexion.lock().map_err(|e| e.to_string())?;
        let perfil_id = crate::bd::exigir_perfil_activo(&conn)?;
        conn.execute(
            "DELETE FROM partes_grupo_pendientes
             WHERE id_evento = ?1 AND perfil_id = ?2",
            params![id_evento, perfil_id],
        )
        .map_err(|e| e.to_string())?;
        Ok(())
    }
}
