use rust_decimal::Decimal;

use crate::movimiento::{Ajuste, Movimiento, TipoMovimiento};

/// Cómo se compone el saldo de una cuenta.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ComposicionSaldo {
    pub saldo_inicial: Decimal,
    pub total_ingresos: Decimal,
    pub total_gastos: Decimal,
    /// Suma de los efectos en el saldo de todos los ajustes (con signo).
    pub total_ajustes: Decimal,
    pub saldo_actual: Decimal,
}

/// saldo actual = saldo inicial + ingresos − gastos ± ajustes (INV-05).
pub fn calcular_composicion(
    saldo_inicial: Decimal,
    movimientos: &[Movimiento],
    ajustes: &[Ajuste],
) -> ComposicionSaldo {
    let total = |tipo: TipoMovimiento| -> Decimal {
        movimientos
            .iter()
            .filter(|m| m.tipo == tipo)
            .map(|m| m.monto)
            .sum()
    };
    let total_ingresos = total(TipoMovimiento::Ingreso);
    let total_gastos = total(TipoMovimiento::Gasto);
    let total_ajustes: Decimal = ajustes.iter().map(Ajuste::efecto_en_saldo).sum();

    ComposicionSaldo {
        saldo_inicial,
        total_ingresos,
        total_gastos,
        total_ajustes,
        saldo_actual: saldo_inicial + total_ingresos - total_gastos + total_ajustes,
    }
}

#[cfg(test)]
mod tests {
    use std::str::FromStr;

    use chrono::NaiveDate;
    use uuid::Uuid;

    use super::*;
    use crate::categoria::catalogo_de_fabrica;
    use crate::movimiento::{
        DatosMovimiento, MonedaCuenta, corregir_movimiento, registrar_movimiento,
    };

    fn d(texto: &str) -> Decimal {
        Decimal::from_str(texto).unwrap()
    }

    fn movimiento(id: u128, tipo: TipoMovimiento, monto: &str, categoria: &str) -> Movimiento {
        movimiento_con_moneda(
            id,
            tipo,
            monto,
            categoria,
            MonedaCuenta {
                codigo: "USD".to_string(),
                decimales: 2,
            },
        )
    }

    fn movimiento_con_moneda(
        id: u128,
        tipo: TipoMovimiento,
        monto: &str,
        categoria: &str,
        moneda: MonedaCuenta,
    ) -> Movimiento {
        let categorias = catalogo_de_fabrica();
        let categoria_id = categorias
            .iter()
            .find(|c| c.nombre == categoria)
            .unwrap()
            .id;
        let hoy = NaiveDate::from_ymd_opt(2026, 10, 20).unwrap();
        registrar_movimiento(
            Uuid::from_u128(id),
            DatosMovimiento {
                cuenta_id: Uuid::from_u128(500),
                tipo,
                monto: d(monto),
                fecha: hoy,
                categoria_id: Some(categoria_id),
                nota: None,
            },
            &moneda,
            hoy,
            &categorias,
        )
        .unwrap()
    }

    #[test]
    fn cuenta_sin_movimientos_tiene_el_saldo_inicial() {
        let c = calcular_composicion(d("1000.00"), &[], &[]);
        assert_eq!(c.saldo_actual, d("1000.00"));
    }

    #[test]
    fn ingreso_sube_y_gasto_baja_exactamente_en_el_monto() {
        let ingreso = movimiento(1, TipoMovimiento::Ingreso, "800.00", "Salario");
        let gasto = movimiento(2, TipoMovimiento::Gasto, "50.00", "Alimentación");
        let c = calcular_composicion(d("1000.00"), &[ingreso, gasto], &[]);
        assert_eq!(c.saldo_actual, d("1750.00"));
    }

    #[test]
    fn ejemplo_de_la_seccion_2_2_de_la_spec() {
        let ingreso = movimiento(1, TipoMovimiento::Ingreso, "800.00", "Salario");
        let gasto = movimiento(2, TipoMovimiento::Gasto, "500.00", "Alimentación");

        let antes = calcular_composicion(d("1000.00"), &[ingreso.clone(), gasto.clone()], &[]);
        assert_eq!(antes.saldo_actual, d("1300.00"));

        let moneda = MonedaCuenta {
            codigo: "USD".to_string(),
            decimales: 2,
        };
        let ajuste =
            corregir_movimiento(Uuid::from_u128(3), &gasto, &[], d("50.00"), &moneda).unwrap();
        assert_eq!(ajuste.efecto_en_saldo(), d("450.00"));

        let despues = calcular_composicion(d("1000.00"), &[ingreso, gasto], &[ajuste]);
        assert_eq!(despues.total_ingresos, d("800.00"));
        assert_eq!(despues.total_gastos, d("500.00"));
        assert_eq!(despues.total_ajustes, d("450.00"));
        assert_eq!(despues.saldo_actual, d("1750.00"));
    }

    #[test]
    fn composicion_con_movimiento_anulado_y_ajuste_en_moneda_de_ocho_decimales() {
        let moneda = MonedaCuenta {
            codigo: "BTC".to_string(),
            decimales: 8,
        };
        let ingreso = movimiento_con_moneda(
            1,
            TipoMovimiento::Ingreso,
            "20.00000002",
            "Salario",
            moneda.clone(),
        );
        let gasto = movimiento_con_moneda(
            2,
            TipoMovimiento::Gasto,
            "10.00000003",
            "Alimentación",
            moneda,
        );
        let ajustes = [
            corregir_movimiento(
                Uuid::from_u128(3),
                &ingreso,
                &[],
                d("0"),
                &MonedaCuenta {
                    codigo: "BTC".to_string(),
                    decimales: 8,
                },
            )
            .unwrap(),
            corregir_movimiento(
                Uuid::from_u128(4),
                &gasto,
                &[],
                d("2.00000001"),
                &MonedaCuenta {
                    codigo: "BTC".to_string(),
                    decimales: 8,
                },
            )
            .unwrap(),
        ];

        let composicion = calcular_composicion(d("100.00000001"), &[ingreso, gasto], &ajustes);

        assert_eq!(composicion.saldo_inicial, d("100.00000001"));
        assert_eq!(composicion.total_ingresos, d("20.00000002"));
        assert_eq!(composicion.total_gastos, d("10.00000003"));
        assert_eq!(composicion.total_ajustes, d("-12.00000000"));
        assert_eq!(composicion.saldo_actual, d("98.00000000"));
        assert_eq!(
            composicion.saldo_inicial + composicion.total_ingresos - composicion.total_gastos
                + composicion.total_ajustes,
            composicion.saldo_actual
        );
        assert_eq!(
            composicion.saldo_actual - composicion.total_ingresos + composicion.total_gastos
                - composicion.total_ajustes,
            composicion.saldo_inicial
        );
    }

    #[test]
    fn el_saldo_actual_siempre_es_la_suma_de_sus_partes() {
        let ingreso = movimiento(1, TipoMovimiento::Ingreso, "10.10", "Ventas");
        let gasto = movimiento(2, TipoMovimiento::Gasto, "0.30", "Salud");
        let c = calcular_composicion(d("0.20"), &[ingreso, gasto], &[]);
        assert_eq!(
            c.saldo_actual,
            c.saldo_inicial + c.total_ingresos - c.total_gastos + c.total_ajustes
        );
        assert_eq!(c.saldo_actual, d("10.00"));
    }
}
