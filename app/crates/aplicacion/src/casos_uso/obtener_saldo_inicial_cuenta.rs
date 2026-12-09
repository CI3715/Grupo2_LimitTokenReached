use crate::puertos::{RepositorioCuentas, RepositorioEventos, RepositorioMovimientos};
use contrato::cuenta::SaldoInicialCuentaDTO;
use contrato::movimiento::TipoMovimientoDTO;
use dominio::libro::EventoLibro;
use rust_decimal::Decimal;
use serde_json::Value;
use std::str::FromStr;

fn saldo_inicial_de_eventos(
    eventos: impl IntoIterator<Item = EventoLibro>,
    cuenta_id: &str,
) -> Result<Option<String>, String> {
    for evento in eventos {
        if evento.tipo != "CuentaCreada" {
            continue;
        }

        let datos: Value = serde_json::from_str(&evento.datos_canonicos)
            .map_err(|error| format!("Evento CuentaCreada inválido: {error}"))?;
        if datos.get("id").and_then(Value::as_str) != Some(cuenta_id) {
            continue;
        }

        let saldo_inicial = datos
            .get("saldo_inicial")
            .and_then(Value::as_str)
            .map(str::to_string)
            .ok_or_else(|| {
                format!(
                    "El evento CuentaCreada de la cuenta {cuenta_id} no contiene un saldo inicial válido."
                )
            });
        return saldo_inicial.map(Some);
    }

    Ok(None)
}

fn saldo_inicial_desde_proyeccion(
    saldo_actual: &str,
    movimientos: impl IntoIterator<Item = contrato::movimiento::MovimientoDTO>,
) -> Result<String, String> {
    let saldo_actual = Decimal::from_str(saldo_actual).map_err(|error| {
        format!(
            "El saldo actual de la cuenta no es válido para reconstruir el saldo inicial: {error}"
        )
    })?;
    let mut actividad = Decimal::ZERO;

    for movimiento in movimientos {
        let monto = Decimal::from_str(&movimiento.monto).map_err(|error| {
            format!(
                "El movimiento {} tiene un monto inválido para reconstruir el saldo inicial: {error}",
                movimiento.id
            )
        })?;
        let efecto = match movimiento.tipo {
            TipoMovimientoDTO::Ingreso => monto,
            TipoMovimientoDTO::Gasto => -monto,
            TipoMovimientoDTO::Ajuste => {
                return Err(format!(
                    "El movimiento {} tiene un tipo de ajuste sin efecto de saldo definido.",
                    movimiento.id
                ));
            }
        };
        actividad = actividad.checked_add(efecto).ok_or_else(|| {
            "La actividad de la cuenta excede la precisión admitida al reconstruir el saldo inicial."
                .to_string()
        })?;
    }

    saldo_actual
        .checked_sub(actividad)
        .map(|saldo| saldo.normalize().to_string())
        .ok_or_else(|| {
            "El saldo inicial excede la precisión admitida al reconstruirlo desde la proyección."
                .to_string()
        })
}

pub fn ejecutar(
    cuenta_id: &str,
    repo_cuentas: &dyn RepositorioCuentas,
    repo_eventos: &dyn RepositorioEventos,
    repo_movimientos: &dyn RepositorioMovimientos,
) -> Result<SaldoInicialCuentaDTO, String> {
    let cuenta = repo_cuentas.obtener_cuenta_por_id(cuenta_id)?;
    let eventos = repo_eventos.listar_eventos_ordenados()?;
    let saldo_inicial = match saldo_inicial_de_eventos(eventos, &cuenta.id)? {
        Some(saldo_inicial) => saldo_inicial,
        None => {
            let id = uuid::Uuid::parse_str(&cuenta.id).map_err(|error| {
                format!(
                    "No se puede reconstruir el saldo inicial de la cuenta {}: su identificador no es válido ({error}).",
                    cuenta.id
                )
            })?;
            let movimientos = repo_movimientos
                .obtener_historial_de_cuenta(&id)
                .map_err(|error| {
                    format!(
                        "No se encontró el evento CuentaCreada de la cuenta {} y no se pudo consultar su historial para reconstruir el saldo inicial: {error}",
                        cuenta.id
                    )
                })?;
            saldo_inicial_desde_proyeccion(&cuenta.saldo, movimientos).map_err(|error| {
                format!(
                    "No se encontró el evento CuentaCreada de la cuenta {}. No se pudo reconstruir el saldo inicial desde el saldo proyectado y sus movimientos: {error}",
                    cuenta.id
                )
            })?
        }
    };

    Ok(SaldoInicialCuentaDTO {
        cuenta_id: cuenta.id,
        saldo_inicial,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn extrae_el_saldo_inicial_decimal_sin_perder_precision() {
        let evento = EventoLibro {
            id: "evento-1".to_string(),
            tipo: "CuentaCreada".to_string(),
            registrado_en: "2026-12-01T12:00:00Z".to_string(),
            dispositivo: "dispositivo-1".to_string(),
            datos_canonicos: r#"{"id":"cuenta-1","saldo_inicial":"1234.56789012"}"#.to_string(),
        };
        assert_eq!(
            saldo_inicial_de_eventos([evento], "cuenta-1").unwrap(),
            Some("1234.56789012".to_string())
        );
    }

    #[test]
    fn reconstruye_saldo_proyectado_con_ajustes_y_movimientos_anulados_sin_perder_precision() {
        use contrato::movimiento::{MovimientoDTO, TipoMovimientoDTO};

        let movimiento = |id: &str, tipo, monto: &str, es_correccion| MovimientoDTO {
            id: id.to_string(),
            cuenta_id: "cuenta-1".to_string(),
            tipo,
            monto: monto.to_string(),
            monto_resultante: monto.to_string(),
            fecha: "2026-12-01".to_string(),
            categoria_id: None,
            categoria_nombre: None,
            nota: None,
            es_correccion,
            movimiento_original_id: es_correccion.then(|| format!("original-{id}")),
            gasto_grupo: false,
            grupo_id: None,
            grupo_gasto_id: None,
        };
        let movimientos = [
            movimiento("ingreso", TipoMovimientoDTO::Ingreso, "20.00000002", false),
            movimiento("ajuste-ingreso", TipoMovimientoDTO::Ingreso, "-2", true),
            movimiento("gasto", TipoMovimientoDTO::Gasto, "10.00000003", false),
            movimiento(
                "anulacion-gasto",
                TipoMovimientoDTO::Gasto,
                "-10.00000003",
                true,
            ),
            movimiento(
                "gasto-anulado",
                TipoMovimientoDTO::Gasto,
                "3.00000004",
                false,
            ),
            movimiento(
                "ajuste-anulacion",
                TipoMovimientoDTO::Gasto,
                "-3.00000004",
                true,
            ),
        ];

        assert_eq!(
            saldo_inicial_desde_proyeccion("118.00000003", movimientos).unwrap(),
            "100.00000001"
        );
    }
}
