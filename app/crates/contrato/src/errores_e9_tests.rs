#[cfg(test)]
mod tests {
    use crate::errores_e9::ErrorValidacionE9;

    #[test]
    fn mensajes_de_error_no_exponen_trazas_tecnicas() {
        let error = ErrorValidacionE9::CategoriaConHistorial {
            categoria_id: "cat_123".to_string(),
        };
        let mensaje = error.to_string();

        // RNF-18: el usuario no debe ver rutas de código ni panics
        assert!(!mensaje.contains("src/"));
        assert!(!mensaje.contains("panicked"));
        assert!(
            mensaje.contains("cat_123"),
            "el mensaje debe mencionar la categoría"
        );
    }

    #[test]
    fn error_jerarquia_invalida_explica_el_motivo() {
        let error = ErrorValidacionE9::JerarquiaInvalida {
            detalle: "no se permiten tres niveles".to_string(),
        };
        assert!(error.to_string().contains("no se permiten tres niveles"));
    }
}
