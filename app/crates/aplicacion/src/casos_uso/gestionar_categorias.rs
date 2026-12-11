use crate::puertos::RepositorioCategorias;
use contrato::categoria::{
    ArchivarCategoriaRequest, CategoriaDTO, DesarchivarCategoriaRequest, EliminarCategoriaRequest,
    RenombrarCategoriaRequest,
};
use contrato::error_validacion::ErrorValidacionDTO;

pub fn renombrar(
    request: RenombrarCategoriaRequest,
    repositorio: &dyn RepositorioCategorias,
) -> Result<CategoriaDTO, ErrorValidacionDTO> {
    if request.nuevo_nombre.trim().is_empty() {
        return Err(ErrorValidacionDTO {
            campo: "nuevo_nombre".to_string(),
            mensaje: "El nombre de la categoría no puede estar vacío.".to_string(),
        });
    }

    repositorio
        .renombrar_categoria(&request)
        .map_err(|mensaje| ErrorValidacionDTO {
            campo: "categoria_id".to_string(),
            mensaje,
        })
}

pub fn archivar(
    request: ArchivarCategoriaRequest,
    repositorio: &dyn RepositorioCategorias,
) -> Result<CategoriaDTO, ErrorValidacionDTO> {
    repositorio
        .archivar_categoria(&request)
        .map_err(|mensaje| ErrorValidacionDTO {
            campo: "categoria_id".to_string(),
            mensaje,
        })
}

pub fn desarchivar(
    request: DesarchivarCategoriaRequest,
    repositorio: &dyn RepositorioCategorias,
) -> Result<CategoriaDTO, ErrorValidacionDTO> {
    repositorio
        .desarchivar_categoria(&request)
        .map_err(|mensaje| ErrorValidacionDTO {
            campo: "categoria_id".to_string(),
            mensaje,
        })
}

pub fn categoria_tiene_uso(
    request: EliminarCategoriaRequest,
    repositorio: &dyn RepositorioCategorias,
) -> Result<bool, ErrorValidacionDTO> {
    repositorio
        .categoria_tiene_uso(&request)
        .map_err(|mensaje| ErrorValidacionDTO {
            campo: "categoria_id".to_string(),
            mensaje,
        })
}

pub fn eliminar(
    request: EliminarCategoriaRequest,
    repositorio: &dyn RepositorioCategorias,
) -> Result<(), ErrorValidacionDTO> {
    repositorio
        .eliminar_categoria(&request)
        .map_err(|mensaje| ErrorValidacionDTO {
            campo: "categoria_id".to_string(),
            mensaje,
        })
}
