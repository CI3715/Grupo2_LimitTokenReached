#[cfg(test)]
mod tests {
    use crate::presupuesto::{DefinirPresupuestoRequest, EstadoPresupuesto};

    #[test]
    fn presupuesto_usa_i64_para_el_limite() {
        let req = DefinirPresupuestoRequest {
            categoria_id: "cat_1".to_string(),
            limite: 6_000_000_000_000, // 60.000,00 Bs * 10^8
            umbral_porcentaje: 80,
            mes: "2026-11".to_string(),
        };
        // confirmamos que usamos enteros para evitar errores de redondeo en el avance
        assert_eq!(req.limite, 6_000_000_000_000);
        assert_eq!(req.umbral_porcentaje, 80);
    }

    #[test]
    fn estados_de_presupuesto_son_distintos() {
        let en_orden = EstadoPresupuesto::EnOrden;
        let cerca = EstadoPresupuesto::CercaDelLimite;
        let excedido = EstadoPresupuesto::Excedido;
        
        assert_ne!(en_orden, cerca);
        assert_ne!(cerca, excedido);
    }
}