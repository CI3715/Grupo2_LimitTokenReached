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
    pub moneda_base: String,
    pub umbral_porcentaje: u8,
    /// Mes a partir del cual rige esta definición.
    pub mes: String,
    pub creado_en: String,
}

/// Reporte de avance de un presupuesto para un mes específico (RF-PRE-02)
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ReporteAvanceDTO {
    pub categoria_id: String,
    pub categoria_nombre: String,
    pub limite: i64,
    pub moneda_base: String,
    /// Es `None` si falta alguna tasa histórica requerida.
    pub gastado: Option<i64>,
    pub umbral_porcentaje: u8,
    /// Solo para mostrar; las comparaciones usan decimales exactos.
    pub porcentaje_gastado: Option<f64>,
    pub estado: Option<EstadoPresupuesto>,
    pub mes: String,
    /// Si falta una tasa para calcular el avance, aquí se indica cuál
    pub tasas_faltantes: Vec<TasaFaltantePresupuestoDTO>,
    /// Monto excedido si el estado es Excedido.
    pub monto_excedido: Option<i64>,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct TasaFaltantePresupuestoDTO {
    pub moneda_origen: String,
    pub moneda_destino: String,
    pub fecha_movimiento: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ConsultarReporteCategoriasRequest {
    pub fecha_desde: String,
    pub fecha_hasta: String,
    pub cuenta_id: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct GastoSubcategoriaDTO {
    pub categoria_id: String,
    pub categoria_nombre: String,
    pub archivada: bool,
    pub gastado: Option<i64>,
    pub tasas_faltantes: Vec<TasaFaltantePresupuestoDTO>,
    pub presupuesto: Option<ReporteAvanceDTO>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct GastoCategoriaDTO {
    pub categoria_id: String,
    pub categoria_nombre: String,
    pub archivada: bool,
    /// Incluye el gasto propio de esta categoría y sus subcategorías.
    pub gastado: Option<i64>,
    pub tasas_faltantes: Vec<TasaFaltantePresupuestoDTO>,
    pub presupuesto: Option<ReporteAvanceDTO>,
    pub subcategorias: Vec<GastoSubcategoriaDTO>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ReporteGastoCategoriasDTO {
    pub fecha_desde: String,
    pub fecha_hasta: String,
    pub moneda_base: String,
    pub cuenta_id: Option<String>,
    pub categorias: Vec<GastoCategoriaDTO>,
}

/// Request para retirar un presupuesto desde el mes seleccionado.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct EliminarPresupuestoRequest {
    pub presupuesto_id: String,
}
