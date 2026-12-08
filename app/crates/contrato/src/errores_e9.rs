use serde::{Deserialize, Serialize};

/// Errores de validación específicos para categorías y presupuestos (Entrega 9)
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub enum ErrorValidacionE9 {
    /// Nombre vacío o repetido entre hermanas (sin distinguir mayúsculas/acentos)
    NombreCategoriaInvalido { detalle: String },

    /// Subcategoría dentro de subcategoría (3er nivel) o tipo distinto al padre
    JerarquiaInvalida { detalle: String },

    /// No se puede eliminar porque tiene movimientos o presupuesto
    CategoriaConHistorial { categoria_id: String },

    /// Límite cero/negativo, umbral fuera de 1-99%, o límite en categoría de ingreso
    PresupuestoInvalido { detalle: String },
}

impl std::fmt::Display for ErrorValidacionE9 {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            ErrorValidacionE9::NombreCategoriaInvalido { detalle } => {
                write!(f, "Nombre de categoría inválido: {}", detalle)
            }
            ErrorValidacionE9::JerarquiaInvalida { detalle } => {
                write!(f, "Jerarquía inválida: {}", detalle)
            }
            ErrorValidacionE9::CategoriaConHistorial { categoria_id } => write!(
                f,
                "No se puede eliminar la categoría {} porque tiene historial. Se sugiere archivarla.",
                categoria_id
            ),
            ErrorValidacionE9::PresupuestoInvalido { detalle } => {
                write!(f, "Presupuesto inválido: {}", detalle)
            }
        }
    }
}
