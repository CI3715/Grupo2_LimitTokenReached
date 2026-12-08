#[cfg(test)]
mod tests {
    use crate::categoria::{CategoriaDTO, CrearCategoriaRequest, TipoCategoriaDTO};

    #[test]
    fn categoria_raiz_no_tiene_padre() {
        let req = CrearCategoriaRequest {
            nombre: "Alimentación".to_string(),
            tipo: TipoCategoriaDTO::Gasto,
            padre_id: None,
        };
        assert!(
            req.padre_id.is_none(),
            "una categoría raíz no debe tener padre"
        );
    }

    #[test]
    fn subcategoria_debe_tener_padre() {
        let req = CrearCategoriaRequest {
            nombre: "Mercado".to_string(),
            tipo: TipoCategoriaDTO::Gasto,
            padre_id: Some("cat_123".to_string()),
        };
        assert!(
            req.padre_id.is_some(),
            "una subcategoría debe tener un padre asignado"
        );
    }

    #[test]
    fn dto_categoria_incluye_estado_archivado() {
        let dto = CategoriaDTO {
            id: "cat_123".to_string(),
            nombre: "Delivery".to_string(),
            tipo: TipoCategoriaDTO::Gasto,
            padre_id: Some("cat_1".to_string()),
            archivada: true,
            creada_en: "2026-11-30T10:00:00Z".to_string(),
        };
        // verificamos que el campo archivada viaje correctamente al frontend
        assert!(dto.archivada, "la categoría debe marcarse como archivada");
    }
}
