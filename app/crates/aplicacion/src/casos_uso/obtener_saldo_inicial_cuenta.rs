use crate::puertos::{RepositorioCuentas, RepositorioEventos};
use contrato::cuenta::SaldoInicialCuentaDTO;
use dominio::libro::EventoLibro;
use serde_json::Value;

fn saldo_inicial_de_eventos(
    eventos: impl IntoIterator<Item = EventoLibro>,
    cuenta_id: &str,
) -> Result<String, String> {
    for evento in eventos {
        if evento.tipo != "CuentaCreada" {
            continue;
        }

        let datos: Value = serde_json::from_str(&evento.datos_canonicos)
            .map_err(|error| format!("Evento CuentaCreada inválido: {error}"))?;
        if datos.get("id").and_then(Value::as_str) != Some(cuenta_id) {
            continue;
        }

        return datos
            .get("saldo_inicial")
            .and_then(Value::as_str)
            .map(str::to_string)
            .ok_or_else(|| {
                format!(
                    "El evento CuentaCreada de la cuenta {cuenta_id} no contiene un saldo inicial válido."
                )
            });
    }

    Err(format!(
        "No se encontró el evento de creación de la cuenta {cuenta_id}."
    ))
}

pub fn ejecutar(
    cuenta_id: &str,
    repo_cuentas: &dyn RepositorioCuentas,
    repo_eventos: &dyn RepositorioEventos,
) -> Result<SaldoInicialCuentaDTO, String> {
    let cuenta = repo_cuentas.obtener_cuenta_por_id(cuenta_id)?;
    let eventos = repo_eventos.listar_eventos_ordenados()?;
    let saldo_inicial = saldo_inicial_de_eventos(eventos, &cuenta.id)?;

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
            "1234.56789012"
        );
    }
}
