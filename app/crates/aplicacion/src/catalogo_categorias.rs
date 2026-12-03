//! Reglas compartidas para decidir si una categoría puede usarse al
//! registrar un gasto nuevo.
//!
//! La misma regla se usa en la categoría por defecto de un grupo y en el
//! motor de sugerencias, para que ambos coincidan siempre con lo que el
//! formulario de movimientos considera seleccionable.

use std::collections::HashMap;

use contrato::categoria::{CategoriaDTO, TipoCategoriaDTO};

/// Vista indexada del catálogo de categorías del perfil activo.
///
/// Se construye una sola vez con la lista completa (incluyendo archivadas)
/// para no repetir consultas al validar una selección o filtrar sugerencias.
pub struct CatalogoCategorias {
    por_id: HashMap<String, CategoriaDTO>,
}

impl CatalogoCategorias {
    pub fn nuevo(categorias: Vec<CategoriaDTO>) -> Self {
        let por_id = categorias
            .into_iter()
            .map(|categoria| (categoria.id.clone(), categoria))
            .collect();

        Self { por_id }
    }

    pub fn obtener(&self, categoria_id: &str) -> Option<&CategoriaDTO> {
        self.por_id.get(categoria_id)
    }

    /// Una categoría está disponible para clasificar un gasto nuevo cuando:
    ///
    /// - existe;
    /// - es de tipo `Gasto`;
    /// - no está archivada;
    /// - si es subcategoría, su padre existe, también es de tipo `Gasto`,
    ///   no está archivado y es una raíz (la jerarquía máxima es de 2 niveles).
    pub fn esta_disponible_para_gasto(&self, categoria_id: &str) -> bool {
        self.obtener_disponible_para_gasto(categoria_id).is_some()
    }

    /// Igual que [`Self::esta_disponible_para_gasto`], pero devuelve la
    /// categoría cuando está disponible.
    pub fn obtener_disponible_para_gasto(&self, categoria_id: &str) -> Option<&CategoriaDTO> {
        let categoria = self.por_id.get(categoria_id)?;
        if categoria.tipo != TipoCategoriaDTO::Gasto || categoria.archivada {
            return None;
        }

        if let Some(padre_id) = &categoria.padre_id {
            let padre = self.por_id.get(padre_id)?;
            if padre.tipo != TipoCategoriaDTO::Gasto || padre.archivada || padre.padre_id.is_some()
            {
                return None;
            }
        }

        Some(categoria)
    }

    /// Busca una subcategoría activa por el nombre que usa el diccionario de
    /// fábrica. Si hay varias con el mismo nombre, elige la de menor `id`
    /// para que el resultado sea determinista.
    pub fn subcategoria_por_nombre(&self, padre_id: &str, nombre: &str) -> Option<&CategoriaDTO> {
        self.por_id
            .values()
            .filter(|categoria| categoria.padre_id.as_deref() == Some(padre_id))
            .filter(|categoria| categoria.nombre.eq_ignore_ascii_case(nombre))
            .min_by(|izquierda, derecha| izquierda.id.cmp(&derecha.id))
            .filter(|categoria| self.esta_disponible_para_gasto(&categoria.id))
    }

    /// Nombre para mostrar en la interfaz, incluyendo el padre cuando existe
    /// (por ejemplo, `Alimentación › Mercado`).
    pub fn nombre_completo(&self, categoria_id: &str) -> Option<String> {
        let categoria = self.por_id.get(categoria_id)?;
        match categoria.padre_id.as_deref() {
            Some(padre_id) => {
                let padre = self.por_id.get(padre_id)?;
                Some(format!("{} › {}", padre.nombre, categoria.nombre))
            }
            None => Some(categoria.nombre.clone()),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::CatalogoCategorias;
    use contrato::categoria::{CategoriaDTO, TipoCategoriaDTO};

    fn categoria(id: u128, padre: Option<u128>, archivada: bool) -> CategoriaDTO {
        CategoriaDTO {
            id: id.to_string(),
            nombre: format!("Categoría {id}"),
            tipo: TipoCategoriaDTO::Gasto,
            padre_id: padre.map(|padre| padre.to_string()),
            archivada,
            creada_en: "2026-01-01T00:00:00Z".to_string(),
        }
    }

    fn catalogo(categorias: Vec<CategoriaDTO>) -> CatalogoCategorias {
        CatalogoCategorias::nuevo(categorias)
    }

    #[test]
    fn acepta_categoria_de_gasto_raiz_activa() {
        let catalogo = catalogo(vec![categoria(1, None, false)]);

        assert!(catalogo.esta_disponible_para_gasto("1"));
        assert_eq!(
            catalogo
                .obtener_disponible_para_gasto("1")
                .map(|categoria| categoria.id.as_str()),
            Some("1")
        );
    }

    #[test]
    fn rechaza_categoria_archivada() {
        let catalogo = catalogo(vec![categoria(1, None, true)]);

        assert!(!catalogo.esta_disponible_para_gasto("1"));
    }

    #[test]
    fn rechaza_categoria_de_ingreso() {
        let mut ingreso = categoria(1, None, false);
        ingreso.tipo = TipoCategoriaDTO::Ingreso;
        let catalogo = catalogo(vec![ingreso]);

        assert!(!catalogo.esta_disponible_para_gasto("1"));
    }

    #[test]
    fn acepta_subcategoria_activa_con_padre_activo() {
        let catalogo = catalogo(vec![
            categoria(1, None, false),
            categoria(2, Some(1), false),
        ]);

        assert!(catalogo.esta_disponible_para_gasto("2"));
    }

    #[test]
    fn rechaza_subcategoria_con_padre_archivado() {
        let catalogo = catalogo(vec![categoria(1, None, true), categoria(2, Some(1), false)]);

        assert!(!catalogo.esta_disponible_para_gasto("2"));
    }

    #[test]
    fn rechaza_subcategoria_con_padre_inexistente() {
        let catalogo = catalogo(vec![categoria(2, Some(1), false)]);

        assert!(!catalogo.esta_disponible_para_gasto("2"));
    }

    #[test]
    fn rechaza_subcategoria_de_padre_de_ingreso() {
        let mut padre = categoria(1, None, false);
        padre.tipo = TipoCategoriaDTO::Ingreso;
        let catalogo = catalogo(vec![padre, categoria(2, Some(1), false)]);

        assert!(!catalogo.esta_disponible_para_gasto("2"));
    }

    #[test]
    fn rechaza_tercer_nivel() {
        let catalogo = catalogo(vec![
            categoria(1, None, false),
            categoria(2, Some(1), false),
            categoria(3, Some(2), false),
        ]);

        assert!(!catalogo.esta_disponible_para_gasto("3"));
    }

    #[test]
    fn rechaza_categoria_inexistente() {
        let catalogo = catalogo(vec![categoria(1, None, false)]);

        assert!(!catalogo.esta_disponible_para_gasto("999"));
    }

    #[test]
    fn construye_el_nombre_completo_con_el_padre() {
        let mut padre = categoria(1, None, false);
        padre.nombre = "Alimentación".to_string();
        let mut hija = categoria(2, Some(1), false);
        hija.nombre = "Mercado".to_string();
        let catalogo = catalogo(vec![padre, hija]);

        assert_eq!(
            catalogo.nombre_completo("1").as_deref(),
            Some("Alimentación")
        );
        assert_eq!(
            catalogo.nombre_completo("2").as_deref(),
            Some("Alimentación › Mercado")
        );
        assert_eq!(catalogo.nombre_completo("999"), None);
    }

    #[test]
    fn busca_subcategorias_activas_por_nombre() {
        let mut padre = categoria(1, None, false);
        padre.nombre = "Alimentación".to_string();
        let mut hija = categoria(2, Some(1), false);
        hija.nombre = "Mercado".to_string();
        let catalogo = catalogo(vec![padre, hija]);

        assert_eq!(
            catalogo
                .subcategoria_por_nombre("1", "mercado")
                .map(|categoria| categoria.id.as_str()),
            Some("2")
        );
        assert_eq!(catalogo.subcategoria_por_nombre("1", "Gasolina"), None);
    }

    #[test]
    fn ignora_subcategorias_archivadas_o_con_padre_archivado() {
        let mut padre = categoria(1, None, false);
        padre.nombre = "Alimentación".to_string();
        let mut hija = categoria(2, Some(1), false);
        hija.nombre = "Mercado".to_string();
        hija.archivada = true;
        let catalogo_con_hija_archivada = catalogo(vec![padre, hija]);

        assert_eq!(
            catalogo_con_hija_archivada.subcategoria_por_nombre("1", "Mercado"),
            None
        );

        let mut padre_archivado = categoria(1, None, true);
        padre_archivado.nombre = "Alimentación".to_string();
        let mut hija_activa = categoria(2, Some(1), false);
        hija_activa.nombre = "Mercado".to_string();
        let catalogo_padre_archivado = catalogo(vec![padre_archivado, hija_activa]);

        assert_eq!(
            catalogo_padre_archivado.subcategoria_por_nombre("1", "Mercado"),
            None
        );
    }

    #[test]
    fn elige_de_forma_determinista_entre_subcategorias_homonimas() {
        let mut padre = categoria(1, None, false);
        padre.nombre = "Alimentación".to_string();
        let mut primera = categoria(20, Some(1), false);
        primera.nombre = "Mercado".to_string();
        let mut segunda = categoria(10, Some(1), false);
        segunda.nombre = "Mercado".to_string();
        let catalogo = catalogo(vec![padre, primera, segunda]);

        assert_eq!(
            catalogo
                .subcategoria_por_nombre("1", "Mercado")
                .map(|categoria| categoria.id.as_str()),
            Some("10")
        );
    }
}
