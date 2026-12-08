use crate::puertos::{
    Reloj, RepositorioCuentas, RepositorioMonedas, RepositorioMovimientos, RepositorioPatrimonio,
    RepositorioPreferencias, RepositorioTasas,
};
use chrono::{Datelike, Months, NaiveDate};
use contrato::{
    cuenta::CuentaDTO,
    error_validacion::ErrorValidacionDTO,
    informes::{
        ComposicionPatrimonioCuentaDTO, ConsultarInformeRequest, PuntoEvolucionMensualDTO,
        PuntoPatrimonioMensualDTO, ReporteEvolucionMensualDTO, ReportePatrimonioDTO,
        TasaFaltanteInformeDTO,
    },
    movimiento::{MovimientoDTO, TipoMovimientoDTO},
    patrimonio::{ConsultarPatrimonioRequest, ConsultarPatrimonioResponse, SaldoCuentaDTO},
    tasa::TasaDTO,
};
use rust_decimal::Decimal;
use std::{collections::BTreeMap, str::FromStr};
use uuid::Uuid;

struct AcumuladoMensual {
    ingresos: Decimal,
    gastos: Decimal,
    tasas_faltantes: Vec<TasaFaltanteInformeDTO>,
}

impl AcumuladoMensual {
    fn nuevo() -> Self {
        Self {
            ingresos: Decimal::ZERO,
            gastos: Decimal::ZERO,
            tasas_faltantes: Vec::new(),
        }
    }
}

pub fn consultar_evolucion_mensual(
    request: ConsultarInformeRequest,
    repo_cuentas: &dyn RepositorioCuentas,
    repo_movimientos: &dyn RepositorioMovimientos,
    repo_tasas: &dyn RepositorioTasas,
    repo_preferencias: &dyn RepositorioPreferencias,
) -> Result<ReporteEvolucionMensualDTO, ErrorValidacionDTO> {
    let desde = parsear_fecha(&request.fecha_desde, "fecha_desde")?;
    let hasta = parsear_fecha(&request.fecha_hasta, "fecha_hasta")?;
    validar_rango(desde, hasta)?;

    let moneda_base = repo_preferencias
        .obtener_moneda_base()
        .map_err(error_general)?;
    let cuentas = repo_cuentas.obtener_cuentas().map_err(error_general)?;
    let cuentas = filtrar_cuentas(cuentas, request.cuenta_id.as_deref())?;
    let tasas = repo_tasas
        .obtener_tasas_hasta(hasta)
        .map_err(error_general)?;
    let meses = generar_meses(desde, hasta)?;
    let mut acumulados: BTreeMap<String, AcumuladoMensual> = meses
        .iter()
        .map(|mes| (mes.clone(), AcumuladoMensual::nuevo()))
        .collect();
    let mut hay_datos = false;

    for cuenta in cuentas {
        let cuenta_id = Uuid::parse_str(&cuenta.id).map_err(|_| {
            error_validacion("general", "Hay una cuenta con identificador inválido.")
        })?;
        let historial = repo_movimientos
            .obtener_historial_de_cuenta(&cuenta_id)
            .map_err(error_general)?;
        acumular_historial(
            &historial,
            &cuenta,
            desde,
            hasta,
            &moneda_base,
            &tasas,
            &mut acumulados,
            &mut hay_datos,
        )?;
    }

    let meses = acumulados
        .into_iter()
        .map(|(mes, acumulado)| {
            let faltan_tasas = !acumulado.tasas_faltantes.is_empty();
            let (ingresos, gastos, resultado_neto) = if faltan_tasas {
                (None, None, None)
            } else {
                let resultado = acumulado.ingresos - acumulado.gastos;
                (
                    Some(acumulado.ingresos.normalize().to_string()),
                    Some(acumulado.gastos.normalize().to_string()),
                    Some(resultado.normalize().to_string()),
                )
            };
            PuntoEvolucionMensualDTO {
                mes,
                ingresos,
                gastos,
                resultado_neto,
                tasas_faltantes: acumulado.tasas_faltantes,
            }
        })
        .collect();

    Ok(ReporteEvolucionMensualDTO {
        fecha_desde: desde.to_string(),
        fecha_hasta: hasta.to_string(),
        moneda_base,
        cuenta_id: request.cuenta_id,
        hay_datos,
        meses,
    })
}

pub async fn consultar_reporte_patrimonio(
    request: ConsultarInformeRequest,
    repo_cuentas: &dyn RepositorioCuentas,
    repo_patrimonio: &dyn RepositorioPatrimonio,
    repo_tasas: &dyn RepositorioTasas,
    repo_preferencias: &dyn RepositorioPreferencias,
    repo_monedas: &dyn RepositorioMonedas,
    reloj: &dyn Reloj,
) -> Result<ReportePatrimonioDTO, ErrorValidacionDTO> {
    let desde = parsear_fecha(&request.fecha_desde, "fecha_desde")?;
    let hasta = parsear_fecha(&request.fecha_hasta, "fecha_hasta")?;
    validar_rango(desde, hasta)?;
    let hoy = reloj
        .ahora()
        .get(..10)
        .and_then(|fecha| NaiveDate::parse_from_str(fecha, "%Y-%m-%d").ok())
        .ok_or_else(|| error_validacion("general", "No se pudo obtener la fecha actual."))?;
    if hasta > hoy {
        return Err(error_validacion(
            "fecha_hasta",
            "La fecha de consulta no puede ser futura.",
        ));
    }

    let cuentas = repo_cuentas.obtener_cuentas().map_err(error_general)?;
    let cuenta_id = validar_cuenta(cuentas, request.cuenta_id.as_deref())?;
    let moneda_base = repo_preferencias
        .obtener_moneda_base()
        .map_err(error_general)?;
    let decimales_base = repo_monedas
        .obtener_monedas()
        .map_err(error_general)?
        .into_iter()
        .find(|moneda| moneda.codigo == moneda_base)
        .map(|moneda| moneda.decimales)
        .ok_or_else(|| error_general(format!("La moneda base '{moneda_base}' no existe.")))?;

    let respuesta_composicion = consultar_patrimonio(
        hasta,
        repo_patrimonio,
        repo_tasas,
        repo_preferencias,
        repo_monedas,
        reloj,
    )
    .await?;
    let tasas_composicion = repo_tasas
        .obtener_tasas_hasta(hasta)
        .map_err(error_general)?;
    let saldos_composicion = filtrar_saldos(
        &respuesta_composicion.saldos_por_cuenta,
        cuenta_id.as_deref(),
    );
    let composicion = saldos_composicion
        .iter()
        .map(|saldo| {
            let (valor_base, tasa_faltante) =
                valorar_saldo(saldo, &moneda_base, &hasta, &tasas_composicion)?;
            Ok(ComposicionPatrimonioCuentaDTO {
                cuenta_id: saldo.cuenta_id.clone(),
                nombre_cuenta: saldo.nombre_cuenta.clone(),
                moneda: saldo.moneda.clone(),
                saldo_moneda: saldo.saldo.clone(),
                valor_base: valor_base.map(|valor| valor.normalize().to_string()),
                tasa_faltante,
            })
        })
        .collect::<Result<Vec<_>, ErrorValidacionDTO>>()?;

    let mut evolucion_mensual = Vec::new();
    for fecha_cierre in cierres_mensuales(desde, hasta)? {
        let respuesta = consultar_patrimonio(
            fecha_cierre,
            repo_patrimonio,
            repo_tasas,
            repo_preferencias,
            repo_monedas,
            reloj,
        )
        .await?;
        let saldos = filtrar_saldos(&respuesta.saldos_por_cuenta, cuenta_id.as_deref());
        let (total_consolidado, tasas_faltantes) = if cuenta_id.is_some() {
            let tasas = repo_tasas
                .obtener_tasas_hasta(fecha_cierre)
                .map_err(error_general)?;
            sumar_saldos_en_base(&saldos, &moneda_base, &fecha_cierre, decimales_base, &tasas)?
        } else {
            (
                respuesta
                    .total_consolidado
                    .as_deref()
                    .map(Decimal::from_str)
                    .transpose()
                    .map_err(|_| error_general("Hay un saldo consolidado inválido.".to_string()))?,
                respuesta
                    .tasas_faltantes
                    .iter()
                    .map(|tasa| TasaFaltanteInformeDTO {
                        moneda_origen: tasa.moneda_origen.clone(),
                        moneda_destino: tasa.moneda_destino.clone(),
                        fecha: tasa.fecha_limite.clone(),
                    })
                    .collect(),
            )
        };
        evolucion_mensual.push(PuntoPatrimonioMensualDTO {
            mes: fecha_cierre.format("%Y-%m").to_string(),
            fecha_cierre: fecha_cierre.to_string(),
            total_consolidado: total_consolidado.map(|valor| valor.normalize().to_string()),
            tasas_faltantes,
        });
    }

    Ok(ReportePatrimonioDTO {
        fecha_desde: desde.to_string(),
        fecha_hasta: hasta.to_string(),
        moneda_base,
        cuenta_id,
        hay_datos: !composicion.is_empty(),
        composicion,
        evolucion_mensual,
    })
}

fn acumular_historial(
    historial: &[MovimientoDTO],
    cuenta: &CuentaDTO,
    desde: NaiveDate,
    hasta: NaiveDate,
    moneda_base: &str,
    tasas: &[TasaDTO],
    acumulados: &mut BTreeMap<String, AcumuladoMensual>,
    hay_datos: &mut bool,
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
        let tipo = match &movimiento.tipo {
            TipoMovimientoDTO::Ingreso => "ingresos",
            TipoMovimientoDTO::Gasto => "gastos",
            TipoMovimientoDTO::Ajuste => continue,
        };
        let fecha = parsear_fecha(&movimiento.fecha, "fecha")?;
        if fecha < desde || fecha > hasta {
            continue;
        }
        let monto_texto = correcciones
            .get(&movimiento.id)
            .map(|correccion| correccion.monto_resultante.as_str())
            .unwrap_or(&movimiento.monto);
        let monto = Decimal::from_str(monto_texto)
            .map_err(|_| error_general("Hay un monto de movimiento inválido.".to_string()))?;
        let mes = fecha.format("%Y-%m").to_string();
        let acumulado = acumulados
            .get_mut(&mes)
            .ok_or_else(|| error_general("No se pudo ubicar el mes del movimiento.".to_string()))?;
        *hay_datos |= !monto.is_zero();

        let convertido = if cuenta.moneda_codigo == moneda_base {
            Some(monto)
        } else {
            tasa_vigente(&cuenta.moneda_codigo, moneda_base, fecha, tasas)?
                .map(|factor| monto * factor)
        };
        if let Some(convertido) = convertido {
            match tipo {
                "ingresos" => acumulado.ingresos += convertido,
                _ => acumulado.gastos += convertido,
            }
        } else {
            let tasa_faltante = TasaFaltanteInformeDTO {
                moneda_origen: cuenta.moneda_codigo.clone(),
                moneda_destino: moneda_base.to_string(),
                fecha: fecha.to_string(),
            };
            if !acumulado.tasas_faltantes.contains(&tasa_faltante) {
                acumulado.tasas_faltantes.push(tasa_faltante);
            }
        }
    }
    Ok(())
}

fn tasa_vigente(
    origen: &str,
    destino: &str,
    fecha: NaiveDate,
    tasas: &[TasaDTO],
) -> Result<Option<Decimal>, ErrorValidacionDTO> {
    let fecha = fecha.to_string();
    let directa = tasas.iter().find(|tasa| {
        tasa.moneda_origen == origen && tasa.moneda_destino == destino && tasa.fecha <= fecha
    });
    if let Some(tasa) = directa {
        return Ok(Some(valor_tasa(tasa)?));
    }
    let inversa = tasas.iter().find(|tasa| {
        tasa.moneda_origen == destino && tasa.moneda_destino == origen && tasa.fecha <= fecha
    });
    inversa
        .map(|tasa| valor_tasa(tasa).map(|valor| Decimal::ONE / valor))
        .transpose()
}

fn valor_tasa(tasa: &TasaDTO) -> Result<Decimal, ErrorValidacionDTO> {
    let valor = Decimal::from_str(&tasa.valor)
        .map_err(|_| error_general("Hay una tasa de cambio inválida.".to_string()))?;
    if valor <= Decimal::ZERO {
        return Err(error_general(
            "Las tasas deben ser mayores que cero.".to_string(),
        ));
    }
    Ok(valor)
}

async fn consultar_patrimonio(
    fecha: NaiveDate,
    repo_patrimonio: &dyn RepositorioPatrimonio,
    repo_tasas: &dyn RepositorioTasas,
    repo_preferencias: &dyn RepositorioPreferencias,
    repo_monedas: &dyn RepositorioMonedas,
    reloj: &dyn Reloj,
) -> Result<ConsultarPatrimonioResponse, ErrorValidacionDTO> {
    crate::casos_uso::consultar_patrimonio::ejecutar(
        ConsultarPatrimonioRequest {
            fecha_consulta: fecha.to_string(),
        },
        repo_patrimonio,
        repo_tasas,
        repo_preferencias,
        repo_monedas,
        reloj,
    )
    .await
}

fn valorar_saldo(
    saldo: &SaldoCuentaDTO,
    moneda_base: &str,
    fecha: &NaiveDate,
    tasas: &[TasaDTO],
) -> Result<(Option<Decimal>, Option<TasaFaltanteInformeDTO>), ErrorValidacionDTO> {
    let monto = Decimal::from_str(&saldo.saldo)
        .map_err(|_| error_general("Hay un saldo de cuenta inválido.".to_string()))?;
    if saldo.moneda == moneda_base || monto.is_zero() {
        return Ok((Some(monto), None));
    }

    let conversion = tasa_vigente(&saldo.moneda, moneda_base, *fecha, tasas)?;
    Ok(match conversion {
        Some(factor) => (Some(monto * factor), None),
        None => (
            None,
            Some(TasaFaltanteInformeDTO {
                moneda_origen: saldo.moneda.clone(),
                moneda_destino: moneda_base.to_string(),
                fecha: fecha.to_string(),
            }),
        ),
    })
}

fn sumar_saldos_en_base(
    saldos: &[&SaldoCuentaDTO],
    moneda_base: &str,
    fecha: &NaiveDate,
    decimales_base: u32,
    tasas: &[TasaDTO],
) -> Result<(Option<Decimal>, Vec<TasaFaltanteInformeDTO>), ErrorValidacionDTO> {
    let mut total = Decimal::ZERO;
    let mut faltantes = Vec::new();
    for saldo in saldos {
        let (valor, faltante) = valorar_saldo(saldo, moneda_base, fecha, tasas)?;
        if let Some(valor) = valor {
            total += valor;
        }
        if let Some(faltante) = faltante {
            if !faltantes.contains(&faltante) {
                faltantes.push(faltante);
            }
        }
    }
    if faltantes.is_empty() {
        Ok((Some(total.round_dp(decimales_base)), faltantes))
    } else {
        Ok((None, faltantes))
    }
}

fn filtrar_saldos<'a>(
    saldos: &'a [SaldoCuentaDTO],
    cuenta_id: Option<&str>,
) -> Vec<&'a SaldoCuentaDTO> {
    saldos
        .iter()
        .filter(|saldo| cuenta_id.is_none_or(|id| saldo.cuenta_id == id))
        .collect()
}

fn generar_meses(desde: NaiveDate, hasta: NaiveDate) -> Result<Vec<String>, ErrorValidacionDTO> {
    let mut mes = primer_dia_mes(desde)?;
    let mut meses = Vec::new();
    while mes <= hasta {
        meses.push(mes.format("%Y-%m").to_string());
        mes = mes
            .checked_add_months(Months::new(1))
            .ok_or_else(|| error_validacion("fecha_hasta", "El rango está fuera del límite."))?;
    }
    Ok(meses)
}

fn cierres_mensuales(
    desde: NaiveDate,
    hasta: NaiveDate,
) -> Result<Vec<NaiveDate>, ErrorValidacionDTO> {
    let mut mes = primer_dia_mes(desde)?;
    let mut cierres = Vec::new();
    while mes <= hasta {
        let siguiente = mes
            .checked_add_months(Months::new(1))
            .ok_or_else(|| error_validacion("fecha_hasta", "El rango está fuera del límite."))?;
        let cierre = siguiente
            .pred_opt()
            .ok_or_else(|| error_validacion("fecha_hasta", "El rango está fuera del límite."))?;
        if cierre >= desde && cierre <= hasta {
            cierres.push(cierre);
        }
        mes = siguiente;
    }
    Ok(cierres)
}

fn primer_dia_mes(fecha: NaiveDate) -> Result<NaiveDate, ErrorValidacionDTO> {
    NaiveDate::from_ymd_opt(fecha.year(), fecha.month(), 1)
        .ok_or_else(|| error_validacion("fecha_desde", "La fecha está fuera del límite."))
}

fn parsear_fecha(fecha: &str, campo: &str) -> Result<NaiveDate, ErrorValidacionDTO> {
    NaiveDate::parse_from_str(fecha, "%Y-%m-%d")
        .map_err(|_| error_validacion(campo, "Formato inválido. Use AAAA-MM-DD."))
}

fn validar_rango(desde: NaiveDate, hasta: NaiveDate) -> Result<(), ErrorValidacionDTO> {
    if desde > hasta {
        return Err(error_validacion(
            "fecha_hasta",
            "La fecha final debe ser igual o posterior a la inicial.",
        ));
    }
    Ok(())
}

fn filtrar_cuentas(
    cuentas: Vec<CuentaDTO>,
    cuenta_id: Option<&str>,
) -> Result<Vec<CuentaDTO>, ErrorValidacionDTO> {
    let Some(cuenta_id) = cuenta_id else {
        return Ok(cuentas);
    };
    let uuid = Uuid::parse_str(cuenta_id)
        .map_err(|_| error_validacion("cuenta_id", "El identificador de cuenta no es válido."))?;
    cuentas
        .into_iter()
        .find(|cuenta| cuenta.id == uuid.to_string())
        .map(|cuenta| vec![cuenta])
        .ok_or_else(|| error_validacion("cuenta_id", "No se encontró una cuenta de tu perfil."))
}

fn validar_cuenta(
    cuentas: Vec<CuentaDTO>,
    cuenta_id: Option<&str>,
) -> Result<Option<String>, ErrorValidacionDTO> {
    let Some(cuenta_id) = cuenta_id else {
        return Ok(None);
    };
    let uuid = Uuid::parse_str(cuenta_id)
        .map_err(|_| error_validacion("cuenta_id", "El identificador de cuenta no es válido."))?;
    cuentas
        .into_iter()
        .find(|cuenta| cuenta.id == uuid.to_string())
        .map(|cuenta| Some(cuenta.id))
        .ok_or_else(|| error_validacion("cuenta_id", "No se encontró una cuenta de tu perfil."))
}

fn error_validacion(campo: &str, mensaje: impl Into<String>) -> ErrorValidacionDTO {
    ErrorValidacionDTO {
        campo: campo.to_string(),
        mensaje: mensaje.into(),
    }
}

fn error_general(mensaje: String) -> ErrorValidacionDTO {
    error_validacion("general", mensaje)
}

#[cfg(test)]
mod tests {
    use super::*;
    use contrato::tasa::TasaDTO;

    fn movimiento(
        id: &str,
        tipo: TipoMovimientoDTO,
        monto: &str,
        fecha: &str,
        es_correccion: bool,
        original_id: Option<&str>,
        monto_resultante: &str,
    ) -> MovimientoDTO {
        MovimientoDTO {
            id: id.to_string(),
            cuenta_id: Uuid::from_u128(10).to_string(),
            tipo,
            monto: monto.to_string(),
            monto_resultante: monto_resultante.to_string(),
            fecha: fecha.to_string(),
            categoria_id: None,
            categoria_nombre: None,
            nota: None,
            es_correccion,
            movimiento_original_id: original_id.map(str::to_string),
            gasto_grupo: false,
            grupo_id: None,
            grupo_gasto_id: None,
        }
    }

    fn cuenta(moneda: &str) -> CuentaDTO {
        CuentaDTO {
            id: Uuid::from_u128(10).to_string(),
            nombre: "Cuenta".to_string(),
            tipo: contrato::cuenta::TipoCuentaDTO::Efectivo,
            moneda_codigo: moneda.to_string(),
            saldo: "0".to_string(),
            creada_en: "2026-01-01".to_string(),
            activa: true,
        }
    }

    fn tasa(id: &str, origen: &str, destino: &str, fecha: &str, valor: &str) -> TasaDTO {
        TasaDTO {
            id: id.to_string(),
            moneda_origen: origen.to_string(),
            moneda_destino: destino.to_string(),
            valor: valor.to_string(),
            fecha: fecha.to_string(),
            fuente: "prueba".to_string(),
            eliminada: false,
        }
    }

    #[test]
    fn agrega_ingresos_gastos_y_monto_corregido_en_el_mes_del_original() {
        let history = vec![
            movimiento(
                "correccion",
                TipoMovimientoDTO::Ajuste,
                "0",
                "2026-04-04",
                true,
                Some("gasto"),
                "75",
            ),
            movimiento(
                "ingreso",
                TipoMovimientoDTO::Ingreso,
                "300",
                "2026-04-03",
                false,
                None,
                "300",
            ),
            movimiento(
                "gasto",
                TipoMovimientoDTO::Gasto,
                "100",
                "2026-04-02",
                false,
                None,
                "100",
            ),
        ];
        let mut totals = BTreeMap::from([("2026-04".to_string(), AcumuladoMensual::nuevo())]);
        let mut has_data = false;

        acumular_historial(
            &history,
            &cuenta("USD"),
            NaiveDate::from_ymd_opt(2026, 4, 1).unwrap(),
            NaiveDate::from_ymd_opt(2026, 4, 30).unwrap(),
            "USD",
            &[],
            &mut totals,
            &mut has_data,
        )
        .unwrap();

        assert!(has_data);
        assert_eq!(totals["2026-04"].ingresos, Decimal::from(300));
        assert_eq!(totals["2026-04"].gastos, Decimal::from(75));
        assert!(totals["2026-04"].tasas_faltantes.is_empty());
    }

    #[test]
    fn una_tasa_faltante_invalida_el_punto_del_mes() {
        let history = vec![movimiento(
            "ingreso",
            TipoMovimientoDTO::Ingreso,
            "100",
            "2026-04-03",
            false,
            None,
            "100",
        )];
        let mut totals = BTreeMap::from([("2026-04".to_string(), AcumuladoMensual::nuevo())]);
        let mut has_data = false;

        acumular_historial(
            &history,
            &cuenta("VES"),
            NaiveDate::from_ymd_opt(2026, 4, 1).unwrap(),
            NaiveDate::from_ymd_opt(2026, 4, 30).unwrap(),
            "USD",
            &[],
            &mut totals,
            &mut has_data,
        )
        .unwrap();
        let month = totals.remove("2026-04").unwrap();

        assert!(has_data);
        assert_eq!(month.tasas_faltantes[0].moneda_origen, "VES");
        assert_eq!(month.tasas_faltantes[0].fecha, "2026-04-03");
    }

    #[test]
    fn usa_la_tasa_historica_mas_reciente_y_no_una_posterior() {
        let rates = vec![
            tasa("futura", "VES", "USD", "2026-04-20", "9"),
            tasa("reciente", "VES", "USD", "2026-04-10", "4"),
            tasa("anterior-mismo-dia", "VES", "USD", "2026-04-10", "7"),
            tasa("anterior", "VES", "USD", "2026-03-01", "2"),
        ];

        assert_eq!(
            tasa_vigente(
                "VES",
                "USD",
                NaiveDate::from_ymd_opt(2026, 4, 15).unwrap(),
                &rates,
            )
            .unwrap(),
            Some(Decimal::from(4)),
        );
    }

    #[test]
    fn usa_la_tasa_inversa_y_marca_la_faltante_de_patrimonio() {
        let rates = vec![tasa("inversa", "USD", "VES", "2026-04-10", "2")];
        let date = NaiveDate::from_ymd_opt(2026, 4, 15).unwrap();
        let balance = SaldoCuentaDTO {
            cuenta_id: Uuid::from_u128(10).to_string(),
            nombre_cuenta: "Cuenta".to_string(),
            moneda: "VES".to_string(),
            saldo: "10".to_string(),
        };
        let (converted, missing) = valorar_saldo(&balance, "USD", &date, &rates).unwrap();
        assert_eq!(converted, Some(Decimal::from(5)));
        assert!(missing.is_none());

        let (converted, missing) = valorar_saldo(&balance, "USD", &date, &[]).unwrap();
        assert!(converted.is_none());
        assert_eq!(
            missing.unwrap(),
            TasaFaltanteInformeDTO {
                moneda_origen: "VES".to_string(),
                moneda_destino: "USD".to_string(),
                fecha: "2026-04-15".to_string(),
            },
        );
    }

    #[test]
    fn genera_cierres_de_mes_solo_dentro_del_rango() {
        let closes = cierres_mensuales(
            NaiveDate::from_ymd_opt(2025, 12, 1).unwrap(),
            NaiveDate::from_ymd_opt(2026, 11, 30).unwrap(),
        )
        .unwrap();

        assert_eq!(closes.len(), 12);
        assert_eq!(closes.first().unwrap().to_string(), "2025-12-31");
        assert_eq!(closes.last().unwrap().to_string(), "2026-11-30");
    }
}
