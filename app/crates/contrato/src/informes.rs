use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ConsultarInformeRequest {
    pub fecha_desde: String,
    pub fecha_hasta: String,
    pub cuenta_id: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct TasaFaltanteInformeDTO {
    pub moneda_origen: String,
    pub moneda_destino: String,
    pub fecha: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PuntoEvolucionMensualDTO {
    pub mes: String,
    pub ingresos: Option<String>,
    pub gastos: Option<String>,
    pub resultado_neto: Option<String>,
    pub tasas_faltantes: Vec<TasaFaltanteInformeDTO>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ReporteEvolucionMensualDTO {
    pub fecha_desde: String,
    pub fecha_hasta: String,
    pub moneda_base: String,
    pub cuenta_id: Option<String>,
    pub hay_datos: bool,
    pub meses: Vec<PuntoEvolucionMensualDTO>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ComposicionPatrimonioCuentaDTO {
    pub cuenta_id: String,
    pub nombre_cuenta: String,
    pub moneda: String,
    pub saldo_moneda: String,
    pub valor_base: Option<String>,
    pub tasa_faltante: Option<TasaFaltanteInformeDTO>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PuntoPatrimonioMensualDTO {
    pub mes: String,
    pub fecha_cierre: String,
    pub total_consolidado: Option<String>,
    pub tasas_faltantes: Vec<TasaFaltanteInformeDTO>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ReportePatrimonioDTO {
    pub fecha_desde: String,
    pub fecha_hasta: String,
    pub moneda_base: String,
    pub cuenta_id: Option<String>,
    pub hay_datos: bool,
    pub composicion: Vec<ComposicionPatrimonioCuentaDTO>,
    pub evolucion_mensual: Vec<PuntoPatrimonioMensualDTO>,
}
