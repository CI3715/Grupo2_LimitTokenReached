use serde::{Deserialize, Serialize};

/// Estados posibles del avance de un presupuesto (RF-PRE-03)
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub enum EstadoPresupuesto {
    /// Gastado por debajo del umbral. Barra de avance normal.
    EnOrden,
    /// Gastado igual o mayor al umbral, sin pasar el límite.
    CercaDelLimite,
    /// Gastado mayor que el límite. Se muestra el monto excedido.
    Excedido,
}

/// Request para definir o modificar un presupuesto mensual (RF-PRE-01)
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DefinirPresupuestoRequest {
    /// ID de la categoría o subcategoría de gasto
    pub categoria_id: String,
    /// Monto límite en moneda base (i64 multiplicado por 10^8)
    pub limite: i64,
    /// Umbral de aviso en porcentaje (1-99, por defecto 80)
    pub umbral_porcentaje: u8,
    /// Mes al que aplica (formato "YYYY-MM", ej. "2026-11")
    pub mes: String,
}

/// Representa un presupuesto activo tal como se muestra en la UI
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PresupuestoDTO {
    pub id: String,
    pub categoria_id: String,
    pub categoria_nombre: String,
    pub limite: i64,
    pub umbral_porcentaje: u8,
    pub mes: String,
    pub creado_en: String,
}

/// Reporte de avance de un presupuesto para un mes específico (RF-PRE-02)
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ReporteAvanceDTO {
    pub categoria_id: String,
    pub categoria_nombre: String,
    pub limite: i64,
    pub gastado: i64,
    pub umbral_porcentaje: u8,
    pub porcentaje_gastado: f64, // solo para mostrar, redondeado
    pub estado: EstadoPresupuesto,
    pub mes: String,
    /// Si falta una tasa para calcular el avance, aquí se indica cuál
    pub tasa_faltante: Option<String>, // ej. "USD fecha 2026-11-15"
    /// Monto excedido si el estado es Excedido (0 en otros casos)
    pub monto_excedido: i64,
}

/// Request para eliminar un presupuesto (solo si no tiene movimientos asociados)
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct EliminarPresupuestoRequest {
    pub presupuesto_id: String,
}