use super::*;

fn dec(valor: &str) -> Decimal {
    Decimal::from_str(valor).unwrap()
}

fn dia(texto: &str) -> NaiveDate {
    NaiveDate::parse_from_str(texto, "%Y-%m-%d").unwrap()
}

fn escalado(valor: &str) -> i64 {
    decimal_a_escalado(dec(valor)).unwrap()
}

fn cuenta(moneda: &str) -> CuentaDTO {
    CuentaDTO {
        id: Uuid::from_u128(10).to_string(),
        nombre: "Cuenta de prueba".to_string(),
        tipo: contrato::cuenta::TipoCuentaDTO::Efectivo,
        moneda_codigo: moneda.to_string(),
        saldo: "0".to_string(),
        creada_en: "2026-01-01".to_string(),
        activa: true,
    }
}

fn gasto(id: &str, monto: &str, fecha: &str, categoria: &str) -> MovimientoDTO {
    MovimientoDTO {
        id: id.to_string(),
        cuenta_id: Uuid::from_u128(10).to_string(),
        tipo: TipoMovimientoDTO::Gasto,
        monto: monto.to_string(),
        monto_resultante: monto.to_string(),
        fecha: fecha.to_string(),
        categoria_id: Some(categoria.to_string()),
        categoria_nombre: None,
        nota: None,
        es_correccion: false,
        movimiento_original_id: None,
        gasto_grupo: false,
        grupo_id: None,
        grupo_gasto_id: None,
    }
}

fn tasa(origen: &str, destino: &str, valor: &str, fecha: &str) -> TasaDTO {
    TasaDTO {
        id: format!("{origen}-{destino}-{fecha}"),
        moneda_origen: origen.to_string(),
        moneda_destino: destino.to_string(),
        valor: valor.to_string(),
        fecha: fecha.to_string(),
        fuente: "prueba".to_string(),
        eliminada: false,
    }
}

type Totales = BTreeMap<String, Decimal>;
type Faltantes = BTreeMap<String, Vec<TasaFaltantePresupuestoDTO>>;

fn acumular(
    historial: &[MovimientoDTO],
    moneda_cuenta: &str,
    moneda_base: &str,
    tasas: &[TasaDTO],
    desde: &str,
    hasta: &str,
) -> (Totales, Faltantes) {
    let mut totales = Totales::new();
    let mut faltantes = Faltantes::new();
    let contexto = ContextoAcumulacion {
        desde: dia(desde),
        hasta: dia(hasta),
        moneda_destino: moneda_base,
        tasas,
    };
    acumular_gastos(
        historial,
        &cuenta(moneda_cuenta),
        &contexto,
        &mut totales,
        &mut faltantes,
    )
    .unwrap();
    (totales, faltantes)
}

// Ejemplo oficial de la sección 2.2: límite 60.000 Bs, umbral 80%.
fn presupuesto_noviembre() -> PresupuestoDTO {
    PresupuestoDTO {
        id: "presupuesto".to_string(),
        categoria_id: "alimentacion".to_string(),
        categoria_nombre: "Alimentación".to_string(),
        limite: escalado("60000"),
        moneda_base: "VES".to_string(),
        umbral_porcentaje: 80,
        mes: "2026-11".to_string(),
        creado_en: "2026-11-01T00:00:00Z".to_string(),
    }
}

fn mercado_03_11() -> MovimientoDTO {
    gasto("g1", "20000", "2026-11-03", "mercado")
}
fn pizza_10_11() -> MovimientoDTO {
    gasto("g2", "30", "2026-11-10", "restaurantes")
}
fn delivery_15_11() -> MovimientoDTO {
    gasto("g3", "5000", "2026-11-15", "delivery")
}
fn mercado_22_11() -> MovimientoDTO {
    gasto("g4", "9000", "2026-11-22", "mercado")
}

// Avance de Alimentación: sus gastos en VES y en USD, base VES.
fn avance_de_alimentacion(
    en_ves: &[MovimientoDTO],
    en_usd: &[MovimientoDTO],
    tasas: &[TasaDTO],
) -> ReporteAvanceDTO {
    let mut totales = Totales::new();
    let mut faltantes = Faltantes::new();
    for (historial, moneda) in [(en_ves, "VES"), (en_usd, "USD")] {
        let contexto = ContextoAcumulacion {
            desde: dia("2026-11-01"),
            hasta: dia("2026-11-30"),
            moneda_destino: "VES",
            tasas,
        };
        acumular_gastos(
            historial,
            &cuenta(moneda),
            &contexto,
            &mut totales,
            &mut faltantes,
        )
        .unwrap();
    }
    let ids = ["alimentacion", "mercado", "restaurantes", "delivery"].map(String::from);
    crear_avance_para_categorias(
        &presupuesto_noviembre(),
        &ids,
        &BTreeMap::from([("VES".to_string(), totales)]),
        &BTreeMap::from([("VES".to_string(), faltantes)]),
        "2026-11",
    )
    .unwrap()
}

fn verificar(
    avance: &ReporteAvanceDTO,
    gastado: &str,
    porcentaje: i64,
    estado: EstadoPresupuesto,
    excedido: Option<&str>,
) {
    assert_eq!(avance.gastado, Some(escalado(gastado)));
    assert_eq!(
        avance.porcentaje_gastado.map(|p| p.round() as i64),
        Some(porcentaje)
    );
    assert_eq!(avance.estado, Some(estado));
    assert_eq!(avance.monto_excedido, excedido.map(escalado));
    assert!(avance.tasas_faltantes.is_empty());
}

fn avance_con_gastado(gastado: &str) -> ReporteAvanceDTO {
    let totales = BTreeMap::from([(
        "VES".to_string(),
        BTreeMap::from([("alimentacion".to_string(), dec(gastado))]),
    )]);
    crear_avance_para_categorias(
        &presupuesto_noviembre(),
        &["alimentacion".to_string()],
        &totales,
        &BTreeMap::new(),
        "2026-11",
    )
    .unwrap()
}

#[test]
fn ejemplo_oficial_de_noviembre_paso_a_paso() {
    let tasas = [tasa("USD", "VES", "887.00", "2026-11-01")];

    let paso1 = avance_de_alimentacion(&[mercado_03_11()], &[], &tasas);
    verificar(&paso1, "20000", 33, EstadoPresupuesto::EnOrden, None);

    let paso2 = avance_de_alimentacion(&[mercado_03_11()], &[pizza_10_11()], &tasas);
    verificar(&paso2, "46610", 78, EstadoPresupuesto::EnOrden, None);

    let paso3 = avance_de_alimentacion(
        &[mercado_03_11(), delivery_15_11()],
        &[pizza_10_11()],
        &tasas,
    );
    verificar(&paso3, "51610", 86, EstadoPresupuesto::CercaDelLimite, None);

    let paso4 = avance_de_alimentacion(
        &[mercado_03_11(), delivery_15_11(), mercado_22_11()],
        &[pizza_10_11()],
        &tasas,
    );
    verificar(
        &paso4,
        "60610",
        101,
        EstadoPresupuesto::Excedido,
        Some("610"),
    );
}

#[test]
fn una_tasa_nueva_del_20_11_no_cambia_el_avance_de_la_pizza() {
    // Más reciente primero: es el orden que asume encontrar_conversion.
    let tasas = [
        tasa("USD", "VES", "900.00", "2026-11-20"),
        tasa("USD", "VES", "887.00", "2026-11-01"),
    ];
    let avance = avance_de_alimentacion(&[mercado_03_11()], &[pizza_10_11()], &tasas);
    verificar(&avance, "46610", 78, EstadoPresupuesto::EnOrden, None);
}

#[test]
fn cada_gasto_se_valora_con_la_tasa_de_su_propia_fecha() {
    let tasas = [
        tasa("USD", "VES", "900.00", "2026-11-20"),
        tasa("USD", "VES", "887.00", "2026-11-01"),
    ];
    let cena = gasto("g5", "10", "2026-11-25", "restaurantes");
    let (totales, faltantes) = acumular(
        &[pizza_10_11(), cena],
        "USD",
        "VES",
        &tasas,
        "2026-11-01",
        "2026-11-30",
    );
    // 30 x 887 + 10 x 900
    assert_eq!(totales["restaurantes"], dec("35610"));
    assert!(faltantes.is_empty());
}

#[test]
fn sin_tasa_aplicable_no_hay_avance_ni_porcentaje_y_se_nombra_la_tasa() {
    let avance = avance_de_alimentacion(&[mercado_03_11()], &[pizza_10_11()], &[]);
    assert_eq!(avance.gastado, None);
    assert_eq!(avance.porcentaje_gastado, None);
    assert_eq!(avance.estado, None);
    assert_eq!(avance.monto_excedido, None);
    assert_eq!(avance.tasas_faltantes.len(), 1);
    let falta = &avance.tasas_faltantes[0];
    assert_eq!(falta.moneda_origen, "USD");
    assert_eq!(falta.moneda_destino, "VES");
    assert_eq!(falta.fecha_movimiento, "2026-11-10");
}

#[test]
fn una_tasa_posterior_al_gasto_no_sirve_si_es_la_unica() {
    let tasas = [tasa("USD", "VES", "900.00", "2026-11-20")];
    let (totales, faltantes) = acumular(
        &[pizza_10_11()],
        "USD",
        "VES",
        &tasas,
        "2026-11-01",
        "2026-11-30",
    );
    assert!(totales.is_empty());
    assert_eq!(faltantes["restaurantes"].len(), 1);
}

#[test]
fn una_tasa_faltante_en_otra_categoria_no_bloquea_el_avance() {
    let gasto_de_salud = gasto("salud-usd", "30", "2026-11-10", "salud");
    let avance = avance_de_alimentacion(&[mercado_03_11()], &[gasto_de_salud], &[]);

    verificar(&avance, "20000", 33, EstadoPresupuesto::EnOrden, None);
}

#[test]
fn una_tasa_del_mismo_dia_del_gasto_si_se_usa() {
    let tasas = [tasa("USD", "VES", "887.00", "2026-11-10")];
    let (totales, faltantes) = acumular(
        &[pizza_10_11()],
        "USD",
        "VES",
        &tasas,
        "2026-11-01",
        "2026-11-30",
    );
    assert_eq!(totales["restaurantes"], dec("26610"));
    assert!(faltantes.is_empty());
}

#[test]
fn usa_la_inversa_cuando_solo_existe_la_tasa_en_sentido_contrario() {
    // 1 USD = 800 VES; cuenta en VES, base USD: 8.000 VES = 10 USD.
    let tasas = [tasa("USD", "VES", "800", "2026-11-01")];
    let historial = [gasto("g1", "8000", "2026-11-05", "mercado")];
    let (totales, faltantes) =
        acumular(&historial, "VES", "USD", &tasas, "2026-11-01", "2026-11-30");
    assert_eq!(totales["mercado"], dec("10"));
    assert!(faltantes.is_empty());
}

#[test]
fn no_se_calculan_tasas_cruzadas_a_traves_de_una_tercera_moneda() {
    let tasas = [
        tasa("EUR", "USD", "1.1", "2026-11-01"),
        tasa("EUR", "VES", "900", "2026-11-01"),
    ];
    let historial = [gasto("g1", "8000", "2026-11-05", "mercado")];
    let (totales, faltantes) =
        acumular(&historial, "VES", "USD", &tasas, "2026-11-01", "2026-11-30");
    assert!(totales.is_empty());
    assert_eq!(faltantes["mercado"].len(), 1);
}

#[test]
fn solo_cuentan_los_gastos_cuya_fecha_cae_en_el_mes() {
    let historial = [
        gasto("a", "1", "2026-10-31", "mercado"),
        gasto("b", "10", "2026-11-01", "mercado"),
        gasto("c", "100", "2026-11-30", "mercado"),
        gasto("d", "1000", "2026-12-01", "mercado"),
    ];
    let (totales, _) = acumular(&historial, "VES", "VES", &[], "2026-11-01", "2026-11-30");
    assert_eq!(totales["mercado"], dec("110"));
}

#[test]
fn los_ingresos_no_cuentan_como_gasto() {
    // Si no compila por "Ingreso", mira las variantes en contrato/src/movimiento.rs.
    let ingreso = MovimientoDTO {
        tipo: TipoMovimientoDTO::Ingreso,
        ..gasto("i1", "500", "2026-11-05", "mercado")
    };
    let historial = [ingreso, gasto("g1", "10", "2026-11-06", "mercado")];
    let (totales, faltantes) = acumular(&historial, "VES", "VES", &[], "2026-11-01", "2026-11-30");
    assert_eq!(totales["mercado"], dec("10"));
    assert!(faltantes.is_empty());
}

#[test]
fn un_gasto_corregido_a_cero_no_suma() {
    let original = gasto("g1", "100", "2026-11-05", "mercado");
    let correccion = MovimientoDTO {
        es_correccion: true,
        movimiento_original_id: Some("g1".to_string()),
        monto_resultante: "0".to_string(),
        ..gasto("c1", "100", "2026-11-06", "mercado")
    };
    let (totales, faltantes) = acumular(
        &[correccion, original],
        "VES",
        "VES",
        &[],
        "2026-11-01",
        "2026-11-30",
    );
    assert!(totales.is_empty());
    assert!(faltantes.is_empty());
}

#[test]
fn cruce_exacto_del_umbral_y_del_limite() {
    let casos = [
        ("47999.99", EstadoPresupuesto::EnOrden, None),
        ("48000.00", EstadoPresupuesto::CercaDelLimite, None),
        ("60000.00", EstadoPresupuesto::CercaDelLimite, None),
        ("60000.01", EstadoPresupuesto::Excedido, Some("0.01")),
    ];
    for (gastado, estado, excedido) in casos {
        let avance = avance_con_gastado(gastado);
        assert_eq!(avance.estado, Some(estado), "gastado = {gastado}");
        assert_eq!(
            avance.monto_excedido,
            excedido.map(escalado),
            "gastado = {gastado}"
        );
    }
}

#[test]
fn el_porcentaje_se_redondea_solo_para_mostrarlo() {
    // Muestra 80%, pero un 1e-8 por debajo del umbral sigue "En orden" (INV-03).
    let avance = avance_con_gastado("47999.99999999");
    assert_eq!(avance.estado, Some(EstadoPresupuesto::EnOrden));
    assert_eq!(avance.porcentaje_gastado.map(f64::round), Some(80.0));
}

#[test]
fn el_umbral_acepta_de_1_a_99_y_rechaza_los_bordes() {
    for valido in [1u8, 80, 99] {
        assert!(presupuesto::validar_definicion(dec("10"), valido, "2026-11").is_ok());
    }
    for invalido in [0u8, 100, 255] {
        assert_eq!(
            presupuesto::validar_definicion(dec("10"), invalido, "2026-11"),
            Err(presupuesto::ErrorPresupuesto::UmbralInvalido)
        );
    }
}

#[test]
fn el_limite_cero_o_negativo_se_rechaza() {
    for limite in ["0", "-0.01", "-100"] {
        assert_eq!(
            presupuesto::validar_definicion(dec(limite), 80, "2026-11"),
            Err(presupuesto::ErrorPresupuesto::LimiteNoPositivo)
        );
    }
}

#[test]
fn valida_el_mes_y_calcula_su_ultimo_dia() {
    let ultimo = |mes: &str| ultimo_dia_mes(validar_mes(mes).unwrap()).unwrap();
    assert_eq!(ultimo("2026-11"), dia("2026-11-30"));
    assert_eq!(ultimo("2026-12"), dia("2026-12-31"));
    assert_eq!(ultimo("2028-02"), dia("2028-02-29"));
    for malo in ["2026-13", "2026-1", "26-11", "noviembre", ""] {
        let error = validar_mes(malo).unwrap_err();
        assert_eq!(error.campo, "mes", "mes = {malo}");
    }
}
