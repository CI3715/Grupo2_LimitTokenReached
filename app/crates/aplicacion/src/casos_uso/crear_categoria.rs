use crate::puertos::RepositorioCategorias;
use contrato::categoria::{CategoriaDTO, CrearCategoriaRequest, TipoCategoriaDTO};
use contrato::error_validacion::ErrorValidacionDTO;
use dominio::categoria::{TipoCategoria, crear_categoria as crear_categoria_dominio};
use dominio::errores::ErrorDominio;
use uuid::Uuid;

/// Crea una categoría después de validar su nombre y tipo
/// contra las categorías existentes.
pub async fn ejecutar(
    datos: CrearCategoriaRequest,
    repositorio: &dyn RepositorioCategorias,
) -> Result<CategoriaDTO, ErrorValidacionDTO> {
    let tipo = match datos.tipo {
        TipoCategoriaDTO::Gasto => TipoCategoria::Gasto,
        TipoCategoriaDTO::Ingreso => TipoCategoria::Ingreso,
    };

    let existentes = repositorio
        .obtener_categorias()
        .map_err(|mensaje| ErrorValidacionDTO {
            campo: "general".to_string(),
            mensaje,
        })?;

    let padre_id = datos
        .padre_id
        .as_deref()
        .map(Uuid::parse_str)
        .transpose()
        .map_err(|_| ErrorValidacionDTO {
            campo: "padre_id".to_string(),
            mensaje: "El identificador de la categoría padre no es válido.".to_string(),
        })?;

    let categoria = crear_categoria_dominio(
        &existentes,
        Uuid::new_v4(),
        &datos.nombre,
        tipo,
        padre_id,
    )
    .map_err(|error| match error {
        ErrorDominio::NombreCategoriaVacio => ErrorValidacionDTO {
            campo: "nombre".to_string(),
            mensaje: "El nombre de la categoría no puede estar vacío.".to_string(),
        },
        ErrorDominio::CategoriaDuplicada => ErrorValidacionDTO {
            campo: "nombre".to_string(),
            mensaje: "Ya existe una categoría hermana activa con ese nombre.".to_string(),
        },
        error => ErrorValidacionDTO {
            campo: error.campo().to_string(),
            mensaje: error.to_string(),
        },
    })?;

    repositorio
        .guardar_categoria(&categoria)
        .map_err(|mensaje| ErrorValidacionDTO {
            campo: "general".to_string(),
            mensaje,
        })
}
