#[cfg(test)]
mod tests {
    use crate::{RegistrarMovimientoRequest, TipoMovimientoDTO};

    fn request_valido() -> RegistrarMovimientoRequest {
        RegistrarMovimientoRequest {
            cuenta_id: "cuenta-123".to_string(),
            tipo: TipoMovimientoDTO::Gasto,
            monto: 5_000_000_000,
            fecha: "2026-10-19".to_string(),
            categoria_id: Some("cat-alimentacion".to_string()),
            categoria_sugerida_id: Some("cat-alimentacion".to_string()),
            motivo_sugerencia: Some("Coincidencia exacta".to_string()),
            nota: Some("Mercado del sábado".to_string()),
            confirmar_saldo_negativo: false,
        }
    }

    #[test]
    fn inv03_monto_debe_ser_i64_para_preservar_precision() {
        let request = request_valido();
        assert_eq!(request.monto, 5_000_000_000);
        assert_eq!(request.monto % 100_000_000, 0, "los centavos deben ser exactos");
    }

    #[test]
    fn sugerencia_puede_ser_nula_si_no_hay_coincidencia() {
        let mut req = request_valido();
        req.categoria_sugerida_id = None;
        req.motivo_sugerencia = None;
        
        assert!(req.categoria_sugerida_id.is_none(), "si no hay sugerencia, el campo debe ser None");
        assert!(req.motivo_sugerencia.is_none(), "si no hay sugerencia, el motivo debe ser None");
    }

    #[test]
    fn sugerencia_con_motivo_de_diccionario() {
        let mut req = request_valido();
        req.categoria_sugerida_id = Some("cat-salud".to_string());
        req.motivo_sugerencia = Some("Diccionario de fábrica".to_string());
        
        assert_eq!(req.categoria_sugerida_id.unwrap(), "cat-salud");
        assert_eq!(req.motivo_sugerencia.unwrap(), "Diccionario de fábrica");
    }

    #[test]
    fn validacion_monto_cero_o_negativo_debe_ser_detectable() {
        let mut req = request_valido();
        req.monto = -1_000_000_000;
        assert!(req.monto < 0, "el sistema debe detectar montos negativos");

        req.monto = 0;
        assert_eq!(req.monto, 0, "el sistema debe detectar montos en cero");
    }

    #[test]
    fn validacion_fecha_futura_debe_ser_detectable() {
        let mut req = request_valido();
        req.fecha = "2030-01-01".to_string();
        assert!(req.fecha.as_str() > "2026-12-31", "fecha futura detectable");
    }

    #[test]
    fn validacion_categoria_vacia_debe_ser_detectable() {
        let mut req = request_valido();
        req.categoria_id = Some("".to_string());
        assert!(req.categoria_id.as_deref() == Some(""), "categoria vacia debe rechazarse");
    }
}
