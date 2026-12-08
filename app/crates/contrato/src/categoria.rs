use serde::{Deserialize, Serialize};

/// Tipo de categoría disponible para clasificar movimientos.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub enum TipoCategoriaDTO {
    Gasto,
    Ingreso,
}

/// Categoría o subcategoría devuelta al frontend.
/// Para la Entrega 9 agregamos jerarquía de 2 niveles y archivado.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct CategoriaDTO {
    pub id: String,
    pub nombre: String,
    pub tipo: TipoCategoriaDTO,
    pub padre_id: Option<String>, // None si es raíz, Some(id) si es subcategoría
    pub archivada: bool,          // true si se archivó (INV-04: no se borra, solo se oculta)
    pub creada_en: String,
}

/// Datos enviados por el frontend para crear una categoría o subcategoría.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CrearCategoriaRequest {
    pub nombre: String,
    pub tipo: TipoCategoriaDTO,
    pub padre_id: Option<String>, // None para categoría raíz, Some(id) para subcategoría
}

/// Request para renombrar una categoría existente.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RenombrarCategoriaRequest {
    pub categoria_id: String,
    pub nuevo_nombre: String,
}

/// Request para archivar una categoría (reemplaza a "eliminar" si tiene historial).
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ArchivarCategoriaRequest {
    pub categoria_id: String,
}

/// Request para restaurar una categoría archivada.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DesarchivarCategoriaRequest {
    pub categoria_id: String,
}

/// Request para eliminar una categoría (solo si nunca tuvo movimientos ni presupuesto).
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct EliminarCategoriaRequest {
    pub categoria_id: String,
}
