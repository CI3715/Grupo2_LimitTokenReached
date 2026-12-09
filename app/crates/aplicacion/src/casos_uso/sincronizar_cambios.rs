use crate::casos_uso::aplicar_eventos_grupo::{
    ResultadoPreparacion, preparar_evento_con_categoria,
};
use crate::casos_uso::elegir_categoria_grupo::categoria_efectiva;
use crate::puertos::{
    AplicacionGastoPlan, ClienteSocial, LoteSincronizacionPlan, PartePendientePlan, Reloj,
    RepositorioCategorias, RepositorioCuentas, RepositorioSincronizacion,
};
use std::collections::HashMap;
use uuid::Uuid;

pub async fn ejecutar(
    cliente: &dyn ClienteSocial,
    token: String,
    repo_sincronizacion: &dyn RepositorioSincronizacion,
    repo_cuentas: &dyn RepositorioCuentas,
    repo_categorias: &dyn RepositorioCategorias,
    reloj: &dyn Reloj,
) -> Result<u64, crate::puertos::ErrorOperacion> {
    let mut cursor =
        repo_sincronizacion
            .obtener_cursor()
            .map_err(|mensaje| crate::puertos::ErrorOperacion {
                status: None,
                mensaje,
            })?;

    let mut nombres_grupo: HashMap<String, String> = HashMap::new();
    let mut categorias_grupo: HashMap<String, Uuid> = HashMap::new();

    loop {
        let lote = cliente.obtener_cambios(cursor, token.clone()).await?;
        let mut movimientos = Vec::new();
        let mut pendientes = Vec::new();

        for evento in &lote.eventos {
            let ya_aplicado = repo_sincronizacion
                .evento_ya_aplicado(&evento.id_evento)
                .map_err(|mensaje| crate::puertos::ErrorOperacion {
                    status: None,
                    mensaje,
                })?;
            if ya_aplicado {
                continue;
            }

            if !nombres_grupo.contains_key(&evento.grupo_id) {
                if let Ok(detalle) = cliente
                    .obtener_detalle_grupo(evento.grupo_id.clone(), token.clone())
                    .await
                {
                    let nombre = detalle.nombre.trim();
                    if !nombre.is_empty() {
                        nombres_grupo.insert(evento.grupo_id.clone(), nombre.to_string());
                    }
                }
            }
            let nombre_grupo = nombres_grupo.get(&evento.grupo_id).map(|n| n.as_str());

            let categoria_id = match categorias_grupo.get(&evento.grupo_id) {
                Some(categoria_id) => *categoria_id,
                None => {
                    let categoria =
                        categoria_efectiva(&evento.grupo_id, repo_sincronizacion, repo_categorias)
                            .map_err(|mensaje| crate::puertos::ErrorOperacion {
                                status: None,
                                mensaje,
                            })?;
                    let categoria_id = Uuid::parse_str(&categoria.id).map_err(|_| {
                        crate::puertos::ErrorOperacion {
                            status: None,
                            mensaje: "La categoría de gastos de grupo no es válida.".to_string(),
                        }
                    })?;
                    categorias_grupo.insert(evento.grupo_id.clone(), categoria_id);
                    categoria_id
                }
            };

            match preparar_evento_con_categoria(
                evento,
                nombre_grupo,
                categoria_id,
                repo_sincronizacion,
                repo_cuentas,
            )
            .map_err(|mensaje| crate::puertos::ErrorOperacion {
                status: None,
                mensaje,
            })? {
                ResultadoPreparacion::YaAplicado => {}
                ResultadoPreparacion::Pendiente(evento) => {
                    pendientes.push(PartePendientePlan { evento });
                }
                ResultadoPreparacion::Aplicar {
                    movimiento,
                    evento,
                    efecto_saldo,
                } => {
                    movimientos.push(AplicacionGastoPlan {
                        movimiento,
                        evento,
                        efecto_saldo,
                    });
                }
            }
        }

        cursor = lote.nuevo_cursor;
        let plan = LoteSincronizacionPlan {
            nuevo_cursor: cursor,
            movimientos,
            pendientes,
        };
        repo_sincronizacion
            .aplicar_lote_transaccional(&plan)
            .map_err(|mensaje| crate::puertos::ErrorOperacion {
                status: None,
                mensaje,
            })?;

        if !lote.hay_mas {
            break;
        }
    }

    repo_sincronizacion
        .guardar_ultima_sincronizacion(&reloj.ahora().to_rfc3339())
        .map_err(|mensaje| crate::puertos::ErrorOperacion {
            status: None,
            mensaje,
        })?;

    Ok(cursor)
}
