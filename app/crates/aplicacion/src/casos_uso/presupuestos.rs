use crate::puertos::{
    RepositorioCategorias, RepositorioCuentas, RepositorioMovimientos, RepositorioPreferencias,
    RepositorioPresupuestos, RepositorioTasas,
};
use chrono::{Months, NaiveDate};
use contrato::{
    categoria::{CategoriaDTO, TipoCategoriaDTO},
    cuenta::CuentaDTO,
    error_validacion::ErrorValidacionDTO,
    movimiento::{MovimientoDTO, TipoMovimientoDTO},
    presupuesto::{
        ConsultarReporteCategoriasRequest, DefinirPresupuestoRequest, EliminarPresupuestoRequest,
        EstadoPresupuesto, GastoCategoriaDTO, GastoSubcategoriaDTO, PresupuestoDTO,
        ReporteAvanceDTO, ReporteGastoCategoriasDTO, TasaFaltantePresupuestoDTO,
    },
    tasa::TasaDTO,
};
use dominio::presupuesto::{self, EstadoAvance};
use rust_decimal::Decimal;
use rust_decimal::prelude::ToPrimitive;
use std::{collections::BTreeMap, str::FromStr};
use uuid::Uuid;

const ESCALA_MONTO: i64 = 100_000_000;

struct ContextoAcumulacion<'a> {
    desde: NaiveDate,
    hasta: NaiveDate,
    moneda_destino: &'a str,
    tasas: &'a [TasaDTO],
}

pub async fn definir(
    request: DefinirPresupuestoRequest,
    repositorio: &dyn RepositorioPresupuestos,
    preferencias: &dyn RepositorioPreferencias,
) -> Result<PresupuestoDTO, ErrorValidacionDTO> {
    let limite = Decimal::new(request.limite, 8);
    presupuesto::validar_definicion(limite, request.umbral_porcentaje, &request.mes)
        .map_err(|error| error_validacion("general", error.to_string()))?;
    let moneda_base = preferencias
        .obtener_moneda_base()
        .map_err(|mensaje| error_validacion("general", mensaje))?;
    repositorio
        .definir(&request, &moneda_base)
        .map_err(|mensaje| error_validacion("general", mensaje))
}

pub async fn eliminar(
    request: EliminarPresupuestoRequest,
    mes: String,
    repositorio: &dyn RepositorioPresupuestos,
) -> Result<(), ErrorValidacionDTO> {
    validar_mes(&mes)?;
    repositorio
        .eliminar(&request, &mes)
        .map_err(|mensaje| error_validacion("general", mensaje))
}

pub async fn listar(
    mes: String,
    repositorio: &dyn RepositorioPresupuestos,
) -> Result<Vec<PresupuestoDTO>, ErrorValidacionDTO> {
    validar_mes(&mes)?;
    repositorio
        .obtener_para_mes(&mes)
        .map_err(|mensaje| error_validacion("general", mensaje))
}

pub async fn consultar_avances(
    mes: String,
    cuentas: &dyn RepositorioCuentas,
    movimientos: &dyn RepositorioMovimientos,
    categorias: &dyn RepositorioCategorias,
    presupuestos: &dyn RepositorioPresupuestos,
    tasas: &dyn RepositorioTasas,
) -> Result<Vec<ReporteAvanceDTO>, ErrorValidacionDTO> {
    let inicio = validar_mes(&mes)?;
    if presupuestos
        .obtener_para_mes(&mes)
        .map_err(|mensaje| error_validacion("general", mensaje))?
        .is_empty()
    {
        return Ok(Vec::new());
    }
    let fin = ultimo_dia_mes(inicio)?;
    let request = ConsultarReporteCategoriasRequest {
        fecha_desde: inicio.to_string(),
        fecha_hasta: fin.to_string(),
        cuenta_id: None,
    };
    let reporte = calcular_reporte(
        &request,
        cuentas,
        movimientos,
        categorias,
        presupuestos,
        tasas,
        None,
    )?;
    Ok(reporte
        .categorias
        .into_iter()
        .flat_map(|categoria| {
            std::iter::once(categoria.presupuesto).chain(
                categoria
                    .subcategorias
                    .into_iter()
                    .map(|subcategoria| subcategoria.presupuesto),
            )
        })
        .flatten()
        .collect())
}

pub async fn consultar_reporte_categorias(
    request: ConsultarReporteCategoriasRequest,
    cuentas: &dyn RepositorioCuentas,
    movimientos: &dyn RepositorioMovimientos,
    categorias: &dyn RepositorioCategorias,
    presupuestos: &dyn RepositorioPresupuestos,
    tasas: &dyn RepositorioTasas,
    preferencias: &dyn RepositorioPreferencias,
) -> Result<ReporteGastoCategoriasDTO, ErrorValidacionDTO> {
    let moneda_base = preferencias
        .obtener_moneda_base()
        .map_err(|mensaje| error_validacion("general", mensaje))?;
    calcular_reporte(
        &request,
        cuentas,
        movimientos,
        categorias,
        presupuestos,
        tasas,
        Some(moneda_base),
    )
}

fn calcular_reporte(
    request: &ConsultarReporteCategoriasRequest,
    repositorio_cuentas: &dyn RepositorioCuentas,
    repositorio_movimientos: &dyn RepositorioMovimientos,
    repositorio_categorias: &dyn RepositorioCategorias,
    repositorio_presupuestos: &dyn RepositorioPresupuestos,
    repositorio_tasas: &dyn RepositorioTasas,
    moneda_base_override: Option<String>,
) -> Result<ReporteGastoCategoriasDTO, ErrorValidacionDTO> {
    let desde = parsear_fecha(&request.fecha_desde, "fecha_desde")?;
    let hasta = parsear_fecha(&request.fecha_hasta, "fecha_hasta")?;
    presupuesto::validar_rango(desde, hasta)
        .map_err(|error| error_validacion("fecha_hasta", error.to_string()))?;

    let cuentas = repositorio_cuentas
        .obtener_cuentas()
        .map_err(|mensaje| error_validacion("general", mensaje))?;
    let categorias = repositorio_categorias
        .listar_dtos_incluyendo_archivadas()
        .map_err(|mensaje| error_validacion("general", mensaje))?;
    let mes = desde.format("%Y-%m").to_string();
    let presupuestos = if request.cuenta_id.is_none() && hasta.format("%Y-%m").to_string() == mes {
        repositorio_presupuestos
            .obtener_para_mes(&mes)
            .map_err(|mensaje| error_validacion("general", mensaje))?
    } else {
        Vec::new()
    };
    let moneda_base = match moneda_base_override {
        Some(moneda) => moneda,
        None => presupuestos
            .first()
            .map(|presupuesto| presupuesto.moneda_base.clone())
            .unwrap_or_default(),
    };
    let fin_tasas = repositorio_tasas
        .obtener_tasas_hasta(hasta)
        .map_err(|mensaje| error_validacion("general", mensaje))?;
    let cuentas = filtrar_cuentas(cuentas, request.cuenta_id.as_deref())?;
    let mut historiales = Vec::with_capacity(cuentas.len());
    for cuenta in cuentas {
        let cuenta_id = Uuid::parse_str(&cuenta.id).map_err(|_| {
            error_validacion("general", "Hay una cuenta con identificador inválido.")
        })?;
        let historial = repositorio_movimientos
            .obtener_historial_de_cuenta(&cuenta_id)
            .map_err(|mensaje| error_validacion("general", mensaje))?;
        historiales.push((cuenta, historial));
    }

    let mut monedas_necesarias = std::collections::BTreeSet::from([moneda_base.clone()]);
    monedas_necesarias.extend(
        presupuestos
            .iter()
            .map(|presupuesto| presupuesto.moneda_base.clone()),
    );
    let mut totales_por_moneda = BTreeMap::<String, BTreeMap<String, Decimal>>::new();
    let mut faltantes_por_moneda =
        BTreeMap::<String, BTreeMap<String, Vec<TasaFaltantePresupuestoDTO>>>::new();
    for moneda in monedas_necesarias {
        let mut totales = BTreeMap::new();
        let mut faltantes = BTreeMap::new();
        let contexto = ContextoAcumulacion {
            desde,
            hasta,
            moneda_destino: &moneda,
            tasas: &fin_tasas,
        };
        for (cuenta, historial) in &historiales {
            acumular_gastos(historial, cuenta, &contexto, &mut totales, &mut faltantes)?;
        }
        totales_por_moneda.insert(moneda.clone(), totales);
        faltantes_por_moneda.insert(moneda, faltantes);
    }
    let gasto_por_categoria = totales_por_moneda
        .get(&moneda_base)
        .cloned()
        .unwrap_or_default();
    let faltantes_por_categoria = faltantes_por_moneda
        .get(&moneda_base)
        .cloned()
        .unwrap_or_default();

    let presupuestos_por_categoria: BTreeMap<_, _> = presupuestos
        .into_iter()
        .map(|presupuesto| (presupuesto.categoria_id.clone(), presupuesto))
        .collect();
    let categorias_gasto: Vec<_> = categorias
        .iter()
        .filter(|categoria| categoria.tipo == TipoCategoriaDTO::Gasto)
        .collect();
    let hijos: BTreeMap<String, Vec<&CategoriaDTO>> = {
        let mut hijos = BTreeMap::<String, Vec<&CategoriaDTO>>::new();
        for categoria in &categorias_gasto {
            if let Some(padre_id) = &categoria.padre_id {
                hijos.entry(padre_id.clone()).or_default().push(categoria);
            }
        }
        hijos
    };

    let mut raices = Vec::new();
    for raiz in categorias_gasto
        .iter()
        .filter(|categoria| categoria.padre_id.is_none())
    {
        let subcategorias: Vec<_> = hijos.get(&raiz.id).cloned().unwrap_or_default();
        let categorias_incluidas: Vec<_> = std::iter::once(*raiz)
            .chain(subcategorias.iter().copied())
            .collect();
        let mut total = Decimal::ZERO;
        let mut faltantes = Vec::new();
        for categoria in &categorias_incluidas {
            total += gasto_por_categoria
                .get(&categoria.id)
                .copied()
                .unwrap_or(Decimal::ZERO);
            faltantes.extend(
                faltantes_por_categoria
                    .get(&categoria.id)
                    .into_iter()
                    .flatten()
                    .cloned(),
            );
        }
        let gastado = if faltantes.is_empty() {
            Some(decimal_a_escalado(total)?)
        } else {
            None
        };
        let ids_incluidos: Vec<_> = categorias_incluidas
            .iter()
            .map(|categoria| categoria.id.clone())
            .collect();
        let presupuesto_raiz = presupuestos_por_categoria
            .get(&raiz.id)
            .map(|p| {
                crear_avance_para_categorias(
                    p,
                    &ids_incluidos,
                    &totales_por_moneda,
                    &faltantes_por_moneda,
                    &mes,
                )
            })
            .transpose()?;
        let subcategorias_dto = subcategorias
            .iter()
            .map(|subcategoria| {
                let faltantes = faltantes_por_categoria
                    .get(&subcategoria.id)
                    .cloned()
                    .unwrap_or_default();
                let gasto = gasto_por_categoria
                    .get(&subcategoria.id)
                    .copied()
                    .unwrap_or(Decimal::ZERO);
                let gastado = if faltantes.is_empty() {
                    Some(decimal_a_escalado(gasto)?)
                } else {
                    None
                };
                Ok(GastoSubcategoriaDTO {
                    categoria_id: subcategoria.id.clone(),
                    categoria_nombre: subcategoria.nombre.clone(),
                    archivada: subcategoria.archivada,
                    gastado,
                    tasas_faltantes: faltantes.clone(),
                    presupuesto: presupuestos_por_categoria
                        .get(&subcategoria.id)
                        .map(|p| {
                            crear_avance_para_categorias(
                                p,
                                std::slice::from_ref(&subcategoria.id),
                                &totales_por_moneda,
                                &faltantes_por_moneda,
                                &mes,
                            )
                        })
                        .transpose()?,
                })
            })
            .collect::<Result<Vec<_>, ErrorValidacionDTO>>()?;

        raices.push(GastoCategoriaDTO {
            categoria_id: raiz.id.clone(),
            categoria_nombre: raiz.nombre.clone(),
            archivada: raiz.archivada,
            gastado,
            tasas_faltantes: faltantes,
            presupuesto: presupuesto_raiz,
            subcategorias: subcategorias_dto,
        });
    }

    // Las categorías de gasto sin padre son raíces; una categoría huérfana no se oculta.
    let raiz_ids: std::collections::BTreeSet<String> = raices
        .iter()
        .map(|categoria| categoria.categoria_id.clone())
        .collect();
    for categoria in categorias_gasto.iter().filter(|categoria| {
        categoria
            .padre_id
            .as_deref()
            .is_some_and(|padre_id| !raiz_ids.contains(padre_id))
    }) {
        let faltantes = faltantes_por_categoria
            .get(&categoria.id)
            .cloned()
            .unwrap_or_default();
        let gasto = gasto_por_categoria
            .get(&categoria.id)
            .copied()
            .unwrap_or(Decimal::ZERO);
        let gastado = if faltantes.is_empty() {
            Some(decimal_a_escalado(gasto)?)
        } else {
            None
        };
        raices.push(GastoCategoriaDTO {
            categoria_id: categoria.id.clone(),
            categoria_nombre: categoria.nombre.clone(),
            archivada: categoria.archivada,
            gastado,
            tasas_faltantes: faltantes.clone(),
            presupuesto: presupuestos_por_categoria
                .get(&categoria.id)
                .map(|p| {
                    crear_avance_para_categorias(
                        p,
                        std::slice::from_ref(&categoria.id),
                        &totales_por_moneda,
                        &faltantes_por_moneda,
                        &mes,
                    )
                })
                .transpose()?,
            subcategorias: Vec::new(),
        });
    }

    Ok(ReporteGastoCategoriasDTO {
        fecha_desde: desde.to_string(),
        fecha_hasta: hasta.to_string(),
        moneda_base,
        cuenta_id: request.cuenta_id.clone(),
        categorias: raices,
    })
}

fn acumular_gastos(
    historial: &[MovimientoDTO],
    cuenta: &CuentaDTO,
    contexto: &ContextoAcumulacion<'_>,
    totales: &mut BTreeMap<String, Decimal>,
    faltantes: &mut BTreeMap<String, Vec<TasaFaltantePresupuestoDTO>>,
) -> Result<(), ErrorValidacionDTO> {
    let mut movimientos = BTreeMap::<String, &MovimientoDTO>::new();
    let mut correcciones = BTreeMap::<String, &MovimientoDTO>::new();
    for movimiento in historial {
        if movimiento.es_correccion {
            if let Some(original_id) = &movimiento.movimiento_original_id {
                correcciones
                    .entry(original_id.clone())
                    .or_insert(movimiento);
            }
        } else {
            movimientos.insert(movimiento.id.clone(), movimiento);
        }
    }

    for movimiento in movimientos.values() {
        if movimiento.tipo != TipoMovimientoDTO::Gasto {
            continue;
        }
        let fecha = parsear_fecha(&movimiento.fecha, "fecha")?;
        if fecha < contexto.desde || fecha > contexto.hasta {
            continue;
        }
        let Some(categoria_id) = movimiento.categoria_id.as_ref() else {
            continue;
        };
        let monto = if let Some(correccion) = correcciones.get(&movimiento.id) {
            Decimal::from_str(&correccion.monto_resultante)
        } else {
            Decimal::from_str(&movimiento.monto)
        }
        .map_err(|_| error_validacion("general", "Hay un monto de movimiento inválido."))?;
        if monto.is_zero() {
            continue;
        }
        let convertido = if cuenta.moneda_codigo == contexto.moneda_destino {
            Some(monto)
        } else {
            encontrar_conversion(
                &cuenta.moneda_codigo,
                contexto.moneda_destino,
                &fecha,
                contexto.tasas,
            )?
            .map(|factor| monto * factor)
        };
        if let Some(convertido) = convertido {
            *totales.entry(categoria_id.clone()).or_insert(Decimal::ZERO) += convertido;
        } else {
            faltantes
                .entry(categoria_id.clone())
                .or_default()
                .push(TasaFaltantePresupuestoDTO {
                    moneda_origen: cuenta.moneda_codigo.clone(),
                    moneda_destino: contexto.moneda_destino.to_string(),
                    fecha_movimiento: fecha.to_string(),
                });
        }
    }
    Ok(())
}

fn encontrar_conversion(
    origen: &str,
    destino: &str,
    fecha: &NaiveDate,
    tasas: &[TasaDTO],
) -> Result<Option<Decimal>, ErrorValidacionDTO> {
    let fecha = fecha.to_string();
    let tasa = tasas
        .iter()
        .filter(|tasa| tasa.fecha <= fecha)
        .find(|tasa| tasa.moneda_origen == origen && tasa.moneda_destino == destino);
    if let Some(tasa) = tasa {
        return decimal_tasa(tasa).map(Some);
    }
    let inversa = tasas
        .iter()
        .filter(|tasa| tasa.fecha <= fecha)
        .find(|tasa| tasa.moneda_origen == destino && tasa.moneda_destino == origen);
    inversa
        .map(|tasa| decimal_tasa(tasa).map(|valor| Decimal::ONE / valor))
        .transpose()
}

fn decimal_tasa(tasa: &TasaDTO) -> Result<Decimal, ErrorValidacionDTO> {
    let valor = Decimal::from_str(&tasa.valor)
        .map_err(|_| error_validacion("general", "Hay una tasa de cambio inválida."))?;
    if valor <= Decimal::ZERO {
        return Err(error_validacion(
            "general",
            "Las tasas deben ser mayores que cero.",
        ));
    }
    Ok(valor)
}

fn crear_avance_para_categorias(
    budget: &PresupuestoDTO,
    category_ids: &[String],
    totals_by_currency: &BTreeMap<String, BTreeMap<String, Decimal>>,
    missing_by_currency: &BTreeMap<String, BTreeMap<String, Vec<TasaFaltantePresupuestoDTO>>>,
    month: &str,
) -> Result<ReporteAvanceDTO, ErrorValidacionDTO> {
    let totals = totals_by_currency.get(&budget.moneda_base);
    let missing = missing_by_currency.get(&budget.moneda_base);
    let mut total = Decimal::ZERO;
    let mut missing_rates = Vec::new();
    for category_id in category_ids {
        total += totals
            .and_then(|totals| totals.get(category_id))
            .copied()
            .unwrap_or(Decimal::ZERO);
        missing_rates.extend(
            missing
                .and_then(|missing| missing.get(category_id))
                .into_iter()
                .flatten()
                .cloned(),
        );
    }
    let spent = if missing_rates.is_empty() {
        Some(decimal_a_escalado(total)?)
    } else {
        None
    };
    crear_avance(budget, spent, missing_rates, month)
}

fn crear_avance(
    budget: &PresupuestoDTO,
    gastado: Option<i64>,
    tasas_faltantes: Vec<TasaFaltantePresupuestoDTO>,
    mes: &str,
) -> Result<ReporteAvanceDTO, ErrorValidacionDTO> {
    let montos = gastado.map(|gastado| (Decimal::new(gastado, 8), Decimal::new(budget.limite, 8)));
    let estado = montos.map(|(gastado, limite)| {
        match presupuesto::evaluar_avance(gastado, limite, budget.umbral_porcentaje) {
            EstadoAvance::EnOrden => EstadoPresupuesto::EnOrden,
            EstadoAvance::CercaDelLimite => EstadoPresupuesto::CercaDelLimite,
            EstadoAvance::Excedido => EstadoPresupuesto::Excedido,
        }
    });
    let porcentaje_gastado = montos
        .map(|(gastado, limite)| {
            ((gastado / limite) * Decimal::from(100))
                .to_f64()
                .ok_or_else(|| {
                    error_validacion("general", "El porcentaje de avance excede el rango.")
                })
        })
        .transpose()?;
    let monto_excedido = montos
        .and_then(|(gastado, limite)| (gastado > limite).then_some(gastado - limite))
        .map(decimal_a_escalado)
        .transpose()?;

    Ok(ReporteAvanceDTO {
        categoria_id: budget.categoria_id.clone(),
        categoria_nombre: budget.categoria_nombre.clone(),
        limite: budget.limite,
        gastado,
        moneda_base: budget.moneda_base.clone(),
        umbral_porcentaje: budget.umbral_porcentaje,
        porcentaje_gastado,
        estado,
        mes: mes.to_string(),
        tasas_faltantes,
        monto_excedido,
    })
}

fn filtrar_cuentas(
    cuentas: Vec<CuentaDTO>,
    cuenta_id: Option<&str>,
) -> Result<Vec<CuentaDTO>, ErrorValidacionDTO> {
    if let Some(cuenta_id) = cuenta_id {
        let uuid = Uuid::parse_str(cuenta_id).map_err(|_| {
            error_validacion("cuenta_id", "El identificador de cuenta no es válido.")
        })?;
        return cuentas
            .into_iter()
            .find(|cuenta| cuenta.id == uuid.to_string())
            .map(|cuenta| vec![cuenta])
            .ok_or_else(|| {
                error_validacion("cuenta_id", "No se encontró una cuenta de tu perfil.")
            });
    }
    Ok(cuentas)
}

fn validar_mes(mes: &str) -> Result<NaiveDate, ErrorValidacionDTO> {
    let inicio = NaiveDate::parse_from_str(&format!("{mes}-01"), "%Y-%m-%d")
        .map_err(|_| error_validacion("mes", "Formato inválido. Use AAAA-MM."))?;
    if inicio.format("%Y-%m").to_string() != mes {
        return Err(error_validacion("mes", "Formato inválido. Use AAAA-MM."));
    }
    Ok(inicio)
}

fn parsear_fecha(fecha: &str, campo: &str) -> Result<NaiveDate, ErrorValidacionDTO> {
    NaiveDate::parse_from_str(fecha, "%Y-%m-%d")
        .map_err(|_| error_validacion(campo, "Formato inválido. Use AAAA-MM-DD."))
}

fn ultimo_dia_mes(inicio: NaiveDate) -> Result<NaiveDate, ErrorValidacionDTO> {
    inicio
        .checked_add_months(Months::new(1))
        .and_then(|siguiente_mes| siguiente_mes.pred_opt())
        .ok_or_else(|| error_validacion("mes", "El mes está fuera del rango permitido."))
}

fn decimal_a_escalado(monto: Decimal) -> Result<i64, ErrorValidacionDTO> {
    (monto * Decimal::from(ESCALA_MONTO))
        .round_dp(0)
        .to_i64()
        .ok_or_else(|| error_validacion("general", "El monto del reporte excede el límite."))
}

fn error_validacion(campo: &str, mensaje: impl Into<String>) -> ErrorValidacionDTO {
    ErrorValidacionDTO {
        campo: campo.to_string(),
        mensaje: mensaje.into(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn tasa(id: &str, fecha: &str, value: &str) -> TasaDTO {
        TasaDTO {
            id: id.to_string(),
            moneda_origen: "VES".to_string(),
            moneda_destino: "USD".to_string(),
            valor: value.to_string(),
            fecha: fecha.to_string(),
            fuente: "prueba".to_string(),
            eliminada: false,
        }
    }

    fn movimiento(id: &str, amount: &str, correction: bool) -> MovimientoDTO {
        MovimientoDTO {
            id: id.to_string(),
            cuenta_id: Uuid::from_u128(10).to_string(),
            tipo: TipoMovimientoDTO::Gasto,
            monto: amount.to_string(),
            monto_resultante: amount.to_string(),
            fecha: "2026-03-15".to_string(),
            categoria_id: Some("categoria".to_string()),
            categoria_nombre: None,
            nota: Some("Compra".to_string()),
            es_correccion: correction,
            movimiento_original_id: correction.then(|| "original".to_string()),
            gasto_grupo: true,
            grupo_id: None,
            grupo_gasto_id: None,
        }
    }

    #[test]
    fn usa_la_tasa_historica_mas_reciente_y_no_una_tasa_posterior() {
        let rates = vec![
            tasa("futura", "2026-03-20", "9"),
            tasa("reciente", "2026-03-10", "4"),
            tasa("anterior", "2026-02-01", "2"),
        ];
        let conversion = encontrar_conversion(
            "VES",
            "USD",
            &NaiveDate::from_ymd_opt(2026, 3, 15).unwrap(),
            &rates,
        )
        .unwrap()
        .unwrap();
        assert_eq!(conversion, Decimal::from(4));
    }

    #[test]
    fn agrega_gasto_de_grupo_una_vez_y_usa_el_monto_de_la_ultima_correccion() {
        let original = movimiento("original", "100", false);
        let correction_latest = movimiento("correccion-reciente", "70", true);
        let correction_older = movimiento("correccion-anterior", "90", true);
        let history = vec![correction_latest, correction_older, original];
        let account = CuentaDTO {
            id: Uuid::from_u128(10).to_string(),
            nombre: "Cuenta".to_string(),
            tipo: contrato::cuenta::TipoCuentaDTO::Efectivo,
            moneda_codigo: "USD".to_string(),
            saldo: "0".to_string(),
            creada_en: "2026-01-01".to_string(),
            activa: true,
        };
        let mut totals = BTreeMap::new();
        let mut missing = BTreeMap::new();
        let context = ContextoAcumulacion {
            desde: NaiveDate::from_ymd_opt(2026, 3, 1).unwrap(),
            hasta: NaiveDate::from_ymd_opt(2026, 3, 31).unwrap(),
            moneda_destino: "USD",
            tasas: &[],
        };

        acumular_gastos(&history, &account, &context, &mut totals, &mut missing).unwrap();

        assert_eq!(totals.get("categoria"), Some(&Decimal::from(70)));
        assert!(missing.is_empty());
    }

    #[test]
    fn sin_tasa_no_fabrica_un_total_convertido() {
        let history = vec![movimiento("gasto", "12", false)];
        let account = CuentaDTO {
            id: Uuid::from_u128(10).to_string(),
            nombre: "Cuenta".to_string(),
            tipo: contrato::cuenta::TipoCuentaDTO::Efectivo,
            moneda_codigo: "VES".to_string(),
            saldo: "0".to_string(),
            creada_en: "2026-01-01".to_string(),
            activa: true,
        };
        let mut totals = BTreeMap::new();
        let mut missing = BTreeMap::new();
        let context = ContextoAcumulacion {
            desde: NaiveDate::from_ymd_opt(2026, 3, 1).unwrap(),
            hasta: NaiveDate::from_ymd_opt(2026, 3, 31).unwrap(),
            moneda_destino: "USD",
            tasas: &[],
        };

        acumular_gastos(&history, &account, &context, &mut totals, &mut missing).unwrap();

        assert!(totals.is_empty());
        assert_eq!(missing["categoria"][0].fecha_movimiento, "2026-03-15");
    }

    #[test]
    fn avance_agrega_subcategorias_y_respeta_la_moneda_del_presupuesto() {
        let budget = PresupuestoDTO {
            id: "presupuesto".to_string(),
            categoria_id: "raiz".to_string(),
            categoria_nombre: "Hogar".to_string(),
            limite: 100_000_000_000,
            moneda_base: "EUR".to_string(),
            umbral_porcentaje: 80,
            mes: "2026-03".to_string(),
            creado_en: "2026-03-01T00:00:00Z".to_string(),
        };
        let totals = BTreeMap::from([
            (
                "USD".to_string(),
                BTreeMap::from([
                    ("raiz".to_string(), Decimal::from(30)),
                    ("sub".to_string(), Decimal::from(50)),
                ]),
            ),
            (
                "EUR".to_string(),
                BTreeMap::from([
                    ("raiz".to_string(), Decimal::from(10)),
                    ("sub".to_string(), Decimal::from(20)),
                ]),
            ),
        ]);
        let missing = BTreeMap::new();

        let advance = crear_avance_para_categorias(
            &budget,
            &["raiz".to_string(), "sub".to_string()],
            &totals,
            &missing,
            "2026-03",
        )
        .unwrap();

        assert_eq!(advance.gastado, Some(3_000_000_000));
        assert_eq!(advance.porcentaje_gastado, Some(3.0));
        assert_eq!(advance.moneda_base, "EUR");
    }
}

#[cfg(test)]
mod pruebas_e9;
