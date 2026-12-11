use std::sync::Mutex;

use aplicacion::puertos::RepositorioPatrimonio;
use chrono::NaiveDate;
use contrato::patrimonio::SaldoCuentaDTO;
use rusqlite::Connection;
use rust_decimal::Decimal;

use crate::bd;

fn escalado_a_decimal(valor: i64) -> Decimal {
    Decimal::new(valor, 8).normalize()
}

pub struct RepositorioPatrimonioSqlite {
    conexion: Mutex<Connection>,
}

impl RepositorioPatrimonioSqlite {
    pub fn new(conn: Connection) -> Self {
        Self {
            conexion: Mutex::new(conn),
        }
    }
}

impl RepositorioPatrimonio for RepositorioPatrimonioSqlite {
    fn obtener_saldos_a_fecha(&self, fecha: NaiveDate) -> Result<Vec<SaldoCuentaDTO>, String> {
        let mut conn = self.conexion.lock().map_err(|e| e.to_string())?;
        let tx = conn.transaction().map_err(|e| e.to_string())?;
        let perfil_id = bd::exigir_perfil_activo(&tx)?;
        let mut stmt = tx
            .prepare(
                "SELECT c.id, c.nombre, c.moneda_codigo, c.saldo, c.creada_en,
                        (SELECT e.registrado_en
                         FROM eventos e
                         WHERE e.tipo = 'CuentaCreada'
                           AND COALESCE(json_extract(e.datos, '$.id'), e.id) = c.id
                           AND substr(e.registrado_en, 1, 4) <> '0001'
                         ORDER BY e.registrado_en, e.dispositivo, e.id
                         LIMIT 1)
                 FROM cuenta c
                 LEFT JOIN cuenta_propietario cp ON cp.cuenta_id = c.id
                 WHERE COALESCE(cp.perfil_id, 'perfil-legado') = ?1
                 ORDER BY c.id",
            )
            .map_err(|e| e.to_string())?;
        let cuentas = stmt
            .query_map([&perfil_id], |row| {
                Ok((
                    row.get::<_, String>(0)?,
                    row.get::<_, String>(1)?,
                    row.get::<_, String>(2)?,
                    row.get::<_, i64>(3)?,
                    row.get::<_, String>(4)?,
                    row.get::<_, Option<String>>(5)?,
                ))
            })
            .map_err(|e| e.to_string())?
            .collect::<Result<Vec<_>, _>>()
            .map_err(|e| e.to_string())?;
        drop(stmt);

        let mut saldos = Vec::new();
        for (id, nombre, moneda, saldo_actual_raw, creada_en, fecha_evento) in cuentas {
            let fecha_creacion = crate::fechas::parsear_fecha_almacenada(&creada_en)?;
            if fecha_creacion > fecha {
                let fecha_local_evento = fecha_evento
                    .as_deref()
                    .map(crate::fechas::parsear_fecha_local_de_evento)
                    .transpose()?;
                if fecha_local_evento.map_or(true, |fecha_evento| fecha_evento > fecha) {
                    continue;
                }
            }
            saldos.push(calcular_saldo(
                &tx,
                &id,
                &nombre,
                &moneda,
                saldo_actual_raw,
                fecha,
            )?);
        }
        tx.commit().map_err(|e| e.to_string())?;
        Ok(saldos)
    }
}

fn calcular_saldo(
    conn: &Connection,
    cuenta_id: &str,
    nombre: &str,
    moneda: &str,
    saldo_actual_raw: i64,
    fecha_consulta: NaiveDate,
) -> Result<SaldoCuentaDTO, String> {
    let saldo_actual = escalado_a_decimal(saldo_actual_raw);
    let mut actividad_total = Decimal::ZERO;
    let mut actividad_hasta_fecha = Decimal::ZERO;

    let mut movimientos = conn
        .prepare("SELECT tipo, monto, fecha FROM movimiento WHERE cuenta_id = ?1")
        .map_err(|e| e.to_string())?;
    let filas = movimientos
        .query_map([cuenta_id], |row| {
            Ok((
                row.get::<_, String>(0)?,
                row.get::<_, i64>(1)?,
                row.get::<_, String>(2)?,
            ))
        })
        .map_err(|e| e.to_string())?;
    for fila in filas {
        let (tipo, monto_raw, fecha) = fila.map_err(|e| e.to_string())?;
        let efecto = efecto(&tipo, monto_raw)?;
        actividad_total += efecto;
        if parsear_fecha(&fecha)? <= fecha_consulta {
            actividad_hasta_fecha += efecto;
        }
    }

    let mut ajustes = conn
        .prepare("SELECT tipo_original, variacion_monto, fecha FROM ajuste WHERE cuenta_id = ?1")
        .map_err(|e| e.to_string())?;
    let filas = ajustes
        .query_map([cuenta_id], |row| {
            Ok((
                row.get::<_, String>(0)?,
                row.get::<_, i64>(1)?,
                row.get::<_, String>(2)?,
            ))
        })
        .map_err(|e| e.to_string())?;
    for fila in filas {
        let (tipo, variacion_raw, fecha) = fila.map_err(|e| e.to_string())?;
        let efecto = efecto(&tipo, variacion_raw)?;
        actividad_total += efecto;
        if parsear_fecha(&fecha)? <= fecha_consulta {
            actividad_hasta_fecha += efecto;
        }
    }

    let saldo_inicial = saldo_actual - actividad_total;
    Ok(SaldoCuentaDTO {
        cuenta_id: cuenta_id.to_string(),
        nombre_cuenta: nombre.to_string(),
        moneda: moneda.to_string(),
        saldo: (saldo_inicial + actividad_hasta_fecha)
            .normalize()
            .to_string(),
    })
}

fn efecto(tipo: &str, monto_raw: i64) -> Result<Decimal, String> {
    let monto = escalado_a_decimal(monto_raw);
    match tipo {
        "Ingreso" => Ok(monto),
        "Gasto" => Ok(-monto),
        otro => Err(format!("Tipo de movimiento inválido: {otro}")),
    }
}

fn parsear_fecha(fecha: &str) -> Result<NaiveDate, String> {
    crate::fechas::parsear_fecha_almacenada(fecha)
}
