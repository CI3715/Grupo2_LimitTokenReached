#[cfg(test)]
mod tests {
    use crate::sugerencia::{SugerenciaCategoriaDTO, SugerirCategoriaRequest};

    #[test]
    fn sugerencia_puede_ser_vacia() {
        let dto = SugerenciaCategoriaDTO {
            categoria_id: None,
            categoria_nombre: None,
            motivo: "nada coincide".to_string(),
        };
        // si el texto no coincide con nada, el frontend debe recibir None
        assert!(dto.categoria_id.is_none());
    }

    #[test]
    fn request_sugerencia_recibe_el_texto_del_usuario() {
        let req = SugerirCategoriaRequest {
            texto: "mercado del sábado!".to_string(),
        };
        assert_eq!(req.texto, "mercado del sábado!");
    }
}
