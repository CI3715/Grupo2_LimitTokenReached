use serde::{Deserialize, Serialize};

/// Request que envía el frontend mientras el usuario escribe la nota del gasto
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SugerirCategoriaRequest {
    pub texto: String, // el texto que está escribiendo el usuario (ej. "mercado del sábado")
}

/// Respuesta con la categoría sugerida y el motivo de la sugerencia (RF-INF-06)
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SugerenciaCategoriaDTO {
    pub categoria_id: Option<String>, // None si no hay sugerencia (ej. "regalo para ana")
    pub categoria_nombre: Option<String>, // para mostrar en la UI (ej. "Alimentación › Mercado")
    pub motivo: String, // ej: "coincidencia exacta", "palabra en común", "diccionario"
}
