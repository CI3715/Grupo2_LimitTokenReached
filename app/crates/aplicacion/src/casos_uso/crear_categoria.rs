use crate::puertos::RepositorioCategorias;
use contrato::categoria::{CategoriaDTO, CrearCategoriaRequest, TipoCategoriaDTO};
use contrato::error_validacion::ErrorValidacionDTO;
use dominio::categoria::{TipoCategoria, crear_categoria_jerarquica as crear_categoria_dominio};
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
        .listar_dtos_incluyendo_archivadas()
        .map_err(|mensaje| ErrorValidacionDTO {
            campo: "general".to_string(),
            mensaje,
        })?
        .into_iter()
        .map(|categoria| {
            let id = Uuid::parse_str(&categoria.id).map_err(|e| ErrorValidacionDTO {
                campo: "general".to_string(),
                mensaje: format!("El id de categoría no es válido: {e}"),
            })?;
            let padre_id = categoria
                .padre_id
                .as_deref()
                .map(Uuid::parse_str)
                .transpose()
                .map_err(|e| ErrorValidacionDTO {
                    campo: "general".to_string(),
                    mensaje: format!("El id de categoría padre no es válido: {e}"),
                })?;
            let tipo = match categoria.tipo {
                TipoCategoriaDTO::Gasto => TipoCategoria::Gasto,
                TipoCategoriaDTO::Ingreso => TipoCategoria::Ingreso,
            };
            Ok(dominio::categoria::Categoria {
                id,
                nombre: categoria.nombre,
                tipo,
                padre_id,
                archivada: categoria.archivada,
            })
        })
        .collect::<Result<Vec<_>, ErrorValidacionDTO>>()?;

    let padre_id = datos
        .padre_id
        .as_deref()
        .map(Uuid::parse_str)
        .transpose()
        .map_err(|_| ErrorValidacionDTO {
            campo: "padre_id".to_string(),
            mensaje: "La categoría padre no es válida.".to_string(),
        })?;

    let categoria =
        crear_categoria_dominio(&existentes, Uuid::new_v4(), &datos.nombre, tipo, padre_id)
            .map_err(|error| match error {
                ErrorDominio::NombreCategoriaVacio => ErrorValidacionDTO {
                    campo: "nombre".to_string(),
                    mensaje: "El nombre de la categoría no puede estar vacío.".to_string(),
                },
                ErrorDominio::CategoriaDuplicada => ErrorValidacionDTO {
                    campo: "nombre".to_string(),
                    mensaje: "Ya existe una categoría hermana activa con ese nombre.".to_string(),
                },
                ErrorDominio::CategoriaPadreInexistente => ErrorValidacionDTO {
                    campo: "padre_id".to_string(),
                    mensaje: "La categoría padre no existe o está archivada.".to_string(),
                },
                ErrorDominio::CategoriaTipoIncorrecto => ErrorValidacionDTO {
                    campo: "padre_id".to_string(),
                    mensaje: "La subcategoría debe ser del mismo tipo que su categoría padre."
                        .to_string(),
                },
                ErrorDominio::CategoriaTercerNivel => ErrorValidacionDTO {
                    campo: "padre_id".to_string(),
                    mensaje: ErrorDominio::CategoriaTercerNivel.to_string(),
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
