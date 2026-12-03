use chrono::NaiveDate;
use rust_decimal::Decimal;
use thiserror::Error;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum EstadoAvance {
    EnOrden,
    CercaDelLimite,
    Excedido,
}

#[derive(Debug, Clone, PartialEq, Eq, Error)]
pub enum ErrorPresupuesto {
    #[error("El límite debe ser mayor que cero.")]
    LimiteNoPositivo,
    #[error("El umbral debe estar entre 1% y 99%.")]
    UmbralInvalido,
    #[error("El mes debe tener el formato AAAA-MM.")]
    MesInvalido,
    #[error("La fecha de inicio no puede ser posterior a la fecha final.")]
    RangoFechasInvalido,
}

pub fn validar_definicion(
    limite: Decimal,
    umbral_porcentaje: u8,
    mes: &str,
) -> Result<NaiveDate, ErrorPresupuesto> {
    if limite <= Decimal::ZERO {
        return Err(ErrorPresupuesto::LimiteNoPositivo);
    }
    if !(1..=99).contains(&umbral_porcentaje) {
        return Err(ErrorPresupuesto::UmbralInvalido);
    }
    let inicio_mes = NaiveDate::parse_from_str(&format!("{mes}-01"), "%Y-%m-%d")
        .map_err(|_| ErrorPresupuesto::MesInvalido)?;
    if inicio_mes.format("%Y-%m").to_string() != mes {
        return Err(ErrorPresupuesto::MesInvalido);
    }
    Ok(inicio_mes)
}

pub fn validar_rango(
    fecha_desde: NaiveDate,
    fecha_hasta: NaiveDate,
) -> Result<(), ErrorPresupuesto> {
    if fecha_desde > fecha_hasta {
        return Err(ErrorPresupuesto::RangoFechasInvalido);
    }
    Ok(())
}

pub fn evaluar_avance(
    gastado: Decimal,
    limite: Decimal,
    umbral_porcentaje: u8,
) -> EstadoAvance {
    if gastado > limite {
        return EstadoAvance::Excedido;
    }
    let umbral = limite * Decimal::from(umbral_porcentaje) / Decimal::ONE_HUNDRED;
    if gastado >= umbral {
        EstadoAvance::CercaDelLimite
    } else {
        EstadoAvance::EnOrden
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::str::FromStr;

    fn decimal(value: &str) -> Decimal {
        Decimal::from_str(value).unwrap()
    }

    #[test]
    fn el_umbral_se_compara_con_precision_decimal_exacta() {
        let limite = decimal("60000");
        let umbral = decimal("48000");

        assert_eq!(
            evaluar_avance(umbral - decimal("0.00000001"), limite, 80),
            EstadoAvance::EnOrden
        );
        assert_eq!(
            evaluar_avance(umbral, limite, 80),
            EstadoAvance::CercaDelLimite
        );
        assert_eq!(
            evaluar_avance(limite, limite, 80),
            EstadoAvance::CercaDelLimite
        );
        assert_eq!(
            evaluar_avance(limite + decimal("0.00000001"), limite, 80),
            EstadoAvance::Excedido
        );
    }

    #[test]
    fn valida_monto_umbral_y_mes() {
        assert_eq!(
            validar_definicion(Decimal::ZERO, 80, "2026-11"),
            Err(ErrorPresupuesto::LimiteNoPositivo)
        );
        assert_eq!(
            validar_definicion(decimal("10"), 100, "2026-11"),
            Err(ErrorPresupuesto::UmbralInvalido)
        );
        assert_eq!(
            validar_definicion(decimal("10"), 80, "2026-13"),
            Err(ErrorPresupuesto::MesInvalido)
        );
        assert_eq!(
            validar_definicion(decimal("10"), 80, "2026-11").unwrap(),
            NaiveDate::from_ymd_opt(2026, 11, 1).unwrap()
        );
    }
}
