use serde::{Deserialize, Serialize};

/// evento de cambio recibido del servidor para sincronizar el libro personal
/// cumple con idempotencia y sincronización sin duplicados
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct EventoCambioDTO {
    pub id_evento: String,
    pub tipo: String,
    pub grupo_id: String,
    pub gasto_id: String,
    pub concepto: String,
    pub fecha: String,
    pub moneda: String,
    pub monto_parte: String,
    pub incluye_redondeo: bool,
    pub posicion_cursor: u64,
}

/// respuesta del endpoint GET /cambios
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct RespuestaCambiosDTO {
    pub eventos: Vec<EventoCambioDTO>,
    pub nuevo_cursor: u64,
    pub hay_mas: bool,
}

/// query params para GET /cambios
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct ObtenerCambiosRequest {
    pub desde: Option<u64>,
}

/// representa la selección local del usuario para un grupo (Entrega 7)
/// se mantiene igual, sin cambios
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(deny_unknown_fields)]
pub struct CuentaGrupoSeleccionDTO {
    pub grupo_id: String,
    pub cuenta_id: String,
    pub moneda: String,
}

/// representa la selección de categoría para las partes de un grupo (Entrega 9)
/// sección 2.1: "el usuario puede elegir la categoría para las partes que bajen en adelante;
/// si no elige, se usa 'Otros gastos'."
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(deny_unknown_fields)]
pub struct CategoriaGrupoSeleccionDTO {
    pub grupo_id: String,
    pub categoria_id: Option<String>, // None = "Otros gastos" (categoría por defecto)
}

/// representa una parte que llegó sin cuenta elegida (pendiente de clasificación)
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(deny_unknown_fields)]
pub struct ParteGrupoPendienteDTO {
    pub id_evento: String,
    pub grupo_id: String,
    pub gasto_id: String,
    pub concepto: String,
    pub fecha: String,
    pub moneda: String,
    pub monto_parte: String,
    pub incluye_redondeo: bool,
    pub posicion_cursor: u64,
}

/// permite mostrar cursor, última sincronización y vencimiento de sesión
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(deny_unknown_fields)]
pub struct EstadoSincronizacionDTO {
    pub cursor: u64,
    pub ultima_sincronizacion: Option<String>,
    pub sesion_vencida: bool,
}
