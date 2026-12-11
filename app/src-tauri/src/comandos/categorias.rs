use aplicacion::puertos::RepositorioCategorias;
use contrato::categoria::{
    ArchivarCategoriaRequest, CategoriaDTO, CrearCategoriaRequest, DesarchivarCategoriaRequest,
    EliminarCategoriaRequest, RenombrarCategoriaRequest,
};
use contrato::error_validacion::ErrorValidacionDTO;
use tauri::State;

#[tauri::command]
pub async fn crear_categoria(
    datos: CrearCategoriaRequest,
    repositorio: State<'_, Box<dyn RepositorioCategorias>>,
) -> Result<CategoriaDTO, ErrorValidacionDTO> {
    aplicacion::casos_uso::crear_categoria::ejecutar(datos, repositorio.inner().as_ref()).await
}

#[tauri::command]
pub async fn listar_categorias(
    repositorio: State<'_, Box<dyn RepositorioCategorias>>,
) -> Result<Vec<contrato::categoria::CategoriaDTO>, String> {
    repositorio.inner().listar_dtos()
}

#[tauri::command]
pub async fn listar_categorias_incluyendo_archivadas(
    repositorio: State<'_, Box<dyn RepositorioCategorias>>,
) -> Result<Vec<CategoriaDTO>, String> {
    repositorio.inner().listar_dtos_incluyendo_archivadas()
}

#[tauri::command]
pub async fn renombrar_categoria(
    datos: RenombrarCategoriaRequest,
    repositorio: State<'_, Box<dyn RepositorioCategorias>>,
) -> Result<CategoriaDTO, ErrorValidacionDTO> {
    aplicacion::casos_uso::gestionar_categorias::renombrar(datos, repositorio.inner().as_ref())
}

#[tauri::command]
pub async fn archivar_categoria(
    datos: ArchivarCategoriaRequest,
    repositorio: State<'_, Box<dyn RepositorioCategorias>>,
) -> Result<CategoriaDTO, ErrorValidacionDTO> {
    aplicacion::casos_uso::gestionar_categorias::archivar(datos, repositorio.inner().as_ref())
}

#[tauri::command]
pub async fn desarchivar_categoria(
    datos: DesarchivarCategoriaRequest,
    repositorio: State<'_, Box<dyn RepositorioCategorias>>,
) -> Result<CategoriaDTO, ErrorValidacionDTO> {
    aplicacion::casos_uso::gestionar_categorias::desarchivar(datos, repositorio.inner().as_ref())
}

#[tauri::command]
pub async fn categoria_tiene_uso(
    datos: EliminarCategoriaRequest,
    repositorio: State<'_, Box<dyn RepositorioCategorias>>,
) -> Result<bool, ErrorValidacionDTO> {
    aplicacion::casos_uso::gestionar_categorias::categoria_tiene_uso(
        datos,
        repositorio.inner().as_ref(),
    )
}

#[tauri::command]
pub async fn eliminar_categoria(
    datos: EliminarCategoriaRequest,
    repositorio: State<'_, Box<dyn RepositorioCategorias>>,
) -> Result<(), ErrorValidacionDTO> {
    aplicacion::casos_uso::gestionar_categorias::eliminar(datos, repositorio.inner().as_ref())
}
