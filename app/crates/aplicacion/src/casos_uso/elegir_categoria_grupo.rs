use crate::catalogo_categorias::CatalogoCategorias;
use crate::puertos::{RepositorioCategorias, RepositorioSincronizacion};
use contrato::CategoriaDTO;
use contrato::sincronizacion::CategoriaGrupoSeleccionDTO;

/// Categoría de fábrica usada cuando el grupo no tiene una selección válida.
pub const CATEGORIA_OTROS_GASTOS: &str = "00000000-0000-0000-0000-000000000007";

fn cargar_catalogo(repositorio: &dyn RepositorioCategorias) -> Result<CatalogoCategorias, String> {
    Ok(CatalogoCategorias::nuevo(
        repositorio.listar_dtos_incluyendo_archivadas()?,
    ))
}

/// Guarda la categoría por defecto de un grupo después de comprobar que puede
/// usarse para clasificar un gasto nuevo.
pub fn ejecutar(
    seleccion: CategoriaGrupoSeleccionDTO,
    repo_sincronizacion: &dyn RepositorioSincronizacion,
    repo_categorias: &dyn RepositorioCategorias,
) -> Result<CategoriaDTO, String> {
    let catalogo = cargar_catalogo(repo_categorias)?;
    let categoria = catalogo
        .obtener_disponible_para_gasto(&seleccion.categoria_id)
        .cloned()
        .ok_or_else(|| {
            "La categoría elegida no está disponible para gastos. Debe ser una categoría de gasto activa y su padre también."
                .to_string()
        })?;

    repo_sincronizacion.guardar_categoria_grupo(&seleccion)?;
    Ok(categoria)
}

pub fn obtener(
    grupo_id: &str,
    repo_sincronizacion: &dyn RepositorioSincronizacion,
) -> Result<Option<CategoriaGrupoSeleccionDTO>, String> {
    repo_sincronizacion.obtener_categoria_grupo(grupo_id)
}

/// Devuelve la categoría que debe usarse para los gastos del grupo.
///
/// Si no hay selección o la categoría elegida dejó de estar disponible (por
/// ejemplo, porque se archivó), cae en "Otros gastos".
pub fn categoria_efectiva(
    grupo_id: &str,
    repo_sincronizacion: &dyn RepositorioSincronizacion,
    repo_categorias: &dyn RepositorioCategorias,
) -> Result<CategoriaDTO, String> {
    let catalogo = cargar_catalogo(repo_categorias)?;
    let seleccion = repo_sincronizacion.obtener_categoria_grupo(grupo_id)?;

    if let Some(categoria) = seleccion
        .as_ref()
        .and_then(|seleccion| catalogo.obtener_disponible_para_gasto(&seleccion.categoria_id))
    {
        return Ok(categoria.clone());
    }

    catalogo
        .obtener_disponible_para_gasto(CATEGORIA_OTROS_GASTOS)
        .cloned()
        .ok_or_else(|| "No se encontró la categoría \"Otros gastos\".".to_string())
}
