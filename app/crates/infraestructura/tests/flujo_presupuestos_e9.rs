//! Integración local de categorías, movimientos, tasas y presupuestos de la Entrega 9.
//! No inicia la interfaz Tauri ni audita tráfico de red.
use aplicacion::casos_uso::{presupuestos, registrar_movimiento};
use aplicacion::puertos::{
    Reloj, RepositorioCategorias, RepositorioCuentas, RepositorioPreferencias, RepositorioTasas,
};
use contrato::{
    categoria::{ArchivarCategoriaRequest, EliminarCategoriaRequest},
    crear_cuenta::CrearCuentaRequest,
    cuenta::TipoCuentaDTO,
    movimiento::{RegistrarMovimientoRequest, TipoMovimientoDTO},
    presupuesto::{
        ConsultarReporteCategoriasRequest, DefinirPresupuestoRequest, EstadoPresupuesto,
    },
    tasa::RegistrarTasaRequest,
};
use dominio::categoria::{Categoria, TipoCategoria};
use infraestructura::{
    RepositorioCategoriasSqlite, RepositorioCuentasSqlite, RepositorioMonedasSqlite,
    RepositorioMovimientosSqlite, RepositorioPreferenciasSqlite, RepositorioPresupuestosSqlite,
    RepositorioTasasSqlite, bd,
};
use std::path::PathBuf;
use uuid::Uuid;

struct Directorio(PathBuf);
impl Directorio {
    fn nuevo() -> Self {
        let p = std::env::temp_dir().join(format!("cc-e9-flujo-{}", Uuid::new_v4()));
        std::fs::create_dir_all(&p).unwrap();
        Self(p)
    }
}
impl Drop for Directorio {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}
struct RelojFijo;
impl Reloj for RelojFijo {
    fn ahora(&self) -> chrono::DateTime<chrono::Utc> {
        chrono::DateTime::parse_from_rfc3339("2026-12-01T12:00:00Z")
            .expect("fecha fija válida")
            .with_timezone(&chrono::Utc)
    }
}

#[tokio::test]
async fn presupuesto_reune_gastos_historicos_y_preserva_categoria_archivada() {
    let dir = Directorio::nuevo();
    let ruta = dir.0.join("libro.sqlite");
    let categorias = RepositorioCategoriasSqlite::new(bd::abrir(&ruta).unwrap());
    let cuentas = RepositorioCuentasSqlite::new(bd::abrir(&ruta).unwrap());
    let monedas = RepositorioMonedasSqlite::new(bd::abrir(&ruta).unwrap());
    let movimientos = RepositorioMovimientosSqlite::new(bd::abrir(&ruta).unwrap());
    let presupuestos_repo = RepositorioPresupuestosSqlite::new(bd::abrir(&ruta).unwrap());
    let preferencias = RepositorioPreferenciasSqlite::new(bd::abrir(&ruta).unwrap());
    let tasas = RepositorioTasasSqlite::new(bd::abrir(&ruta).unwrap());
    let raiz = Uuid::from_u128(1);
    let hijas = [
        ("Mercado", 9101),
        ("Restaurantes", 9102),
        ("Delivery", 9103),
    ];
    for (nombre, id) in hijas {
        categorias
            .guardar_categoria(&Categoria {
                id: Uuid::from_u128(id),
                nombre: nombre.into(),
                tipo: TipoCategoria::Gasto,
                padre_id: Some(raiz),
                archivada: false,
            })
            .unwrap();
    }
    preferencias.guardar_moneda_base("VES").unwrap();
    let cuenta = |nombre: &str, moneda: &str| {
        cuentas
            .guardar_cuenta(&CrearCuentaRequest {
                nombre: nombre.into(),
                tipo: TipoCuentaDTO::Efectivo,
                moneda_codigo: moneda.into(),
                saldo_inicial: "1000000".into(),
            })
            .unwrap()
    };
    let ves = cuenta("Efectivo VES", "VES");
    let usd = cuenta("Efectivo USD", "USD");
    let tasa = |fecha: &str, valor: &str| RegistrarTasaRequest {
        moneda_origen: "USD".into(),
        moneda_destino: "VES".into(),
        valor: valor.into(),
        fecha: fecha.into(),
        fuente: "prueba".into(),
    };
    tasas.guardar_tasa(&tasa("2026-11-01", "887.00")).unwrap();
    presupuestos::definir(
        DefinirPresupuestoRequest {
            categoria_id: raiz.to_string(),
            limite: 6_000_000_000_000,
            umbral_porcentaje: 80,
            mes: "2026-11".into(),
        },
        &presupuestos_repo,
        &preferencias,
    )
    .await
    .unwrap();
    let gastos = [
        (
            &ves.id,
            "20000",
            "2026-11-03",
            9101,
            2_000_000_000_000,
            EstadoPresupuesto::EnOrden,
        ),
        (
            &usd.id,
            "30",
            "2026-11-10",
            9102,
            4_661_000_000_000,
            EstadoPresupuesto::EnOrden,
        ),
        (
            &ves.id,
            "5000",
            "2026-11-15",
            9103,
            5_161_000_000_000,
            EstadoPresupuesto::CercaDelLimite,
        ),
        (
            &ves.id,
            "9000",
            "2026-11-22",
            9101,
            6_061_000_000_000,
            EstadoPresupuesto::Excedido,
        ),
    ];
    for (cuenta_id, monto, fecha, categoria_id, esperado, estado) in gastos {
        registrar_movimiento::ejecutar(
            RegistrarMovimientoRequest {
                cuenta_id: cuenta_id.clone(),
                tipo: TipoMovimientoDTO::Gasto,
                monto: monto.into(),
                fecha: fecha.into(),
                categoria_id: Some(Uuid::from_u128(categoria_id).to_string()),
                nota: Some("Compra de prueba".into()),
                confirmar_saldo_negativo: false,
            },
            &movimientos,
            &cuentas,
            &monedas,
            &RelojFijo,
        )
        .await
        .unwrap();
        let progreso = presupuestos::consultar_avances(
            "2026-11".into(),
            &cuentas,
            &movimientos,
            &categorias,
            &presupuestos_repo,
            &tasas,
        )
        .await
        .unwrap();
        let avance = progreso
            .iter()
            .find(|p| p.categoria_id == raiz.to_string())
            .unwrap();
        assert_eq!(avance.gastado, Some(esperado));
        assert_eq!(avance.estado, Some(estado));
    }
    tasas.guardar_tasa(&tasa("2026-11-20", "900.00")).unwrap();
    let progreso = presupuestos::consultar_avances(
        "2026-11".into(),
        &cuentas,
        &movimientos,
        &categorias,
        &presupuestos_repo,
        &tasas,
    )
    .await
    .unwrap();
    assert_eq!(progreso[0].gastado, Some(6_061_000_000_000));
    let delivery = Uuid::from_u128(9103).to_string();
    assert!(
        categorias
            .eliminar_categoria(&EliminarCategoriaRequest {
                categoria_id: delivery.clone()
            })
            .is_err()
    );
    categorias
        .archivar_categoria(&ArchivarCategoriaRequest {
            categoria_id: delivery.clone(),
        })
        .unwrap();
    assert!(
        !categorias
            .listar_dtos()
            .unwrap()
            .iter()
            .any(|c| c.id == delivery)
    );
    let reporte = presupuestos::consultar_reporte_categorias(
        ConsultarReporteCategoriasRequest {
            fecha_desde: "2026-11-01".into(),
            fecha_hasta: "2026-11-30".into(),
            cuenta_id: None,
        },
        &cuentas,
        &movimientos,
        &categorias,
        &presupuestos_repo,
        &tasas,
        &preferencias,
    )
    .await
    .unwrap();
    let subcategoria = reporte
        .categorias
        .iter()
        .flat_map(|c| &c.subcategorias)
        .find(|c| c.categoria_id == delivery)
        .unwrap();
    assert!(subcategoria.archivada);
    assert_eq!(subcategoria.gastado, Some(500_000_000_000));
}
