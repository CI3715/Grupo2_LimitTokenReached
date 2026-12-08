use aplicacion::puertos::{ReporteIntegridad, RepositorioEventos};
use dominio::libro::{EventoLibro, ResumenFusion};

/// repositorio en memoria (Fake) para pruebas de contrato
/// implementa el puerto real de `aplicacion::puertos`
/// actualmente es un stub mínimo. Su uso en pruebas de contrato está pendiente
/// de ampliación, lo cual ya está documentado honestamente en el ADR-009.
pub struct RepositorioMemoria;

impl RepositorioMemoria {
    pub fn nuevo() -> Self {
        Self
    }
}

impl RepositorioEventos for RepositorioMemoria {
    fn obtener_device_id(&self) -> Result<String, String> {
        Ok("test-device-123".to_string())
    }

    fn listar_eventos_ordenados(&self) -> Result<Vec<EventoLibro>, String> {
        Ok(Vec::new())
    }

    fn fusionar_lote_transaccional(
        &self,
        _eventos: &[EventoLibro],
    ) -> Result<ResumenFusion, String> {
        todo!(
            "Stub: fusionar_lote_transaccional pendiente de implementación para tests de contrato"
        )
    }

    fn reconstruir_proyecciones_desde_eventos(&self) -> Result<(), String> {
        Ok(())
    }

    fn verificar_integridad(&self) -> Result<ReporteIntegridad, String> {
        Ok(ReporteIntegridad {
            integro: true,
            total_eventos_verificados: 0,
            cuentas_verificadas: 0,
            discrepancias: Vec::new(),
        })
    }
}
