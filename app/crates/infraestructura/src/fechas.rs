use chrono::{DateTime, Local, NaiveDate};

pub(crate) fn parsear_fecha_almacenada(fecha: &str) -> Result<NaiveDate, String> {
    NaiveDate::parse_from_str(fecha, "%Y-%m-%d")
        .or_else(|_| DateTime::parse_from_rfc3339(fecha).map(|fecha| fecha.date_naive()))
        .map_err(|error| format!("Fecha inválida almacenada en SQLite ({fecha}): {error}"))
}

pub(crate) fn normalizar_fecha_almacenada(fecha: &str) -> Result<String, String> {
    parsear_fecha_almacenada(fecha).map(|fecha| fecha.to_string())
}

pub(crate) fn parsear_fecha_local_de_evento(fecha: &str) -> Result<NaiveDate, String> {
    DateTime::parse_from_rfc3339(fecha)
        .map(|fecha| fecha.with_timezone(&Local).date_naive())
        .or_else(|_| NaiveDate::parse_from_str(fecha, "%Y-%m-%d"))
        .map_err(|error| {
            format!("Fecha de creación inválida almacenada en SQLite ({fecha}): {error}")
        })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn normaliza_fechas_almacenadas_como_fecha_o_rfc3339() {
        assert_eq!(
            normalizar_fecha_almacenada("2026-10-23").unwrap(),
            "2026-10-23"
        );
        assert_eq!(
            normalizar_fecha_almacenada("2026-10-23T03:56:43.044241352+00:00").unwrap(),
            "2026-10-23"
        );
    }

    #[test]
    fn rechaza_fechas_almacenadas_con_sufijos_invalidos() {
        assert!(normalizar_fecha_almacenada("2026-10-23-invalid").is_err());
    }
}
