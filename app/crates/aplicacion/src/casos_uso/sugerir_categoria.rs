use crate::{
    catalogo_categorias::CatalogoCategorias,
    motor_sugerencias::MotorSugerencias,
    puertos::{RepositorioCategorias, RepositorioMovimientos, RepositorioSincronizacion},
};
use contrato::sugerencia::SugerenciaCategoriaDTO;

pub fn ejecutar(
    texto: &str,
    grupo_id: Option<&str>,
    repo_movimientos: &dyn RepositorioMovimientos,
    repo_categorias: &dyn RepositorioCategorias,
    repo_sincronizacion: &dyn RepositorioSincronizacion,
) -> Result<SugerenciaCategoriaDTO, String> {
    let catalogo =
        CatalogoCategorias::nuevo(repo_categorias.listar_dtos_incluyendo_archivadas()?);
    let historial = repo_movimientos.obtener_historial_para_sugerencias()?;
    let categoria_grupo_id = grupo_id
        .map(|id| repo_sincronizacion.obtener_categoria_grupo(id))
        .transpose()?
        .flatten()
        .map(|seleccion| seleccion.categoria_id);

    Ok(MotorSugerencias::nuevo(&catalogo, &historial)
        .sugerir_con_categoria_grupo(texto, categoria_grupo_id.as_deref()))
}
