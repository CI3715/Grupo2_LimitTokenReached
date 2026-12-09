use std::time::{Duration, Instant};

use aplicacion::{
    casos_uso::informes::{consultar_evolucion_mensual, consultar_reporte_patrimonio},
    puertos::{Reloj, RepositorioCuentas, RepositorioPreferencias},
};
use contrato::{CrearCuentaRequest, cuenta::TipoCuentaDTO, informes::ConsultarInformeRequest};
use infraestructura::{
    RepositorioCuentasSqlite, RepositorioMonedasSqlite, RepositorioMovimientosSqlite,
    RepositorioPatrimonioSqlite, RepositorioPreferenciasSqlite, RepositorioTasasSqlite, bd,
};
use rusqlite::{Connection, OpenFlags, params};
use uuid::Uuid;

struct RelojPrueba;

impl Reloj for RelojPrueba {
    fn ahora(&self) -> chrono::DateTime<chrono::Utc> {
        chrono::DateTime::parse_from_rfc3339("2026-12-31T00:00:00Z")
            .expect("fecha fija válida")
            .with_timezone(&chrono::Utc)
    }
}

fn abrir_compartida(uri: &str) -> Connection {
    let conexion = Connection::open_with_flags(
        uri,
        OpenFlags::SQLITE_OPEN_READ_WRITE
            | OpenFlags::SQLITE_OPEN_CREATE
            | OpenFlags::SQLITE_OPEN_URI,
    )
    .unwrap();
    conexion.pragma_update(None, "foreign_keys", "ON").unwrap();
    conexion
}

fn base_de_pruebas() -> (String, Connection) {
    let uri = format!(
        "file:informes-performance-{}?mode=memory&cache=shared",
        Uuid::new_v4()
    );
    let mut conexion = abrir_compartida(&uri);
    bd::migrar(&mut conexion).unwrap();
    (uri, conexion)
}

fn solicitud_anual() -> ConsultarInformeRequest {
    ConsultarInformeRequest {
        fecha_desde: "2026-01-01".to_string(),
        fecha_hasta: "2026-12-31".to_string(),
        cuenta_id: None,
    }
}

#[tokio::test]
#[ignore = "Prueba de rendimiento; ejecutar en modo release"]
async fn los_informes_anuales_tardan_menos_de_un_segundo_con_50_000_movimientos() {
    let (uri, mut conexion) = base_de_pruebas();
    let cuentas = RepositorioCuentasSqlite::new(abrir_compartida(&uri));
    let preferencias = RepositorioPreferenciasSqlite::new(abrir_compartida(&uri));
    let moneda_base = preferencias.obtener_moneda_base().unwrap();
    let cuenta = cuentas
        .guardar_cuenta(&CrearCuentaRequest {
            nombre: "Cuenta de prueba".to_string(),
            tipo: TipoCuentaDTO::Efectivo,
            moneda_codigo: moneda_base,
            saldo_inicial: "50000".to_string(),
        })
        .unwrap();

    {
        let transaccion = conexion.transaction().unwrap();
        transaccion
            .execute(
                "UPDATE cuenta SET creada_en = '2026-01-01' WHERE id = ?1",
                [cuenta.id.as_str()],
            )
            .unwrap();
        for indice in 0..50_000 {
            transaccion
                .execute(
                    "INSERT INTO movimiento
                     (id, cuenta_id, tipo, monto, fecha, categoria_id)
                     VALUES (?1, ?2, 'Ingreso', 100000000, '2026-01-15', ?3)",
                    params![
                        format!("movimiento-informe-{indice}"),
                        cuenta.id.as_str(),
                        "00000000-0000-0000-0000-000000000008"
                    ],
                )
                .unwrap();
        }
        transaccion.commit().unwrap();
    }

    let movimientos = RepositorioMovimientosSqlite::new(abrir_compartida(&uri));
    let tasas = RepositorioTasasSqlite::new(abrir_compartida(&uri));
    let patrimonio = RepositorioPatrimonioSqlite::new(abrir_compartida(&uri));
    let monedas = RepositorioMonedasSqlite::new(abrir_compartida(&uri));
    let reloj = RelojPrueba;

    let inicio = Instant::now();
    let evolucion = consultar_evolucion_mensual(
        solicitud_anual(),
        &cuentas,
        &movimientos,
        &tasas,
        &preferencias,
    )
    .unwrap();
    let duracion_evolucion = inicio.elapsed();
    assert!(evolucion.hay_datos);
    assert_eq!(evolucion.meses.len(), 12);
    assert!(
        duracion_evolucion < Duration::from_secs(1),
        "La evolución mensual tardó {duracion_evolucion:?}; el límite es 1 s"
    );

    let inicio = Instant::now();
    let reporte_patrimonio = consultar_reporte_patrimonio(
        solicitud_anual(),
        &cuentas,
        &patrimonio,
        &tasas,
        &preferencias,
        &monedas,
        &reloj,
    )
    .await
    .unwrap();
    let duracion_patrimonio = inicio.elapsed();
    println!("Evolución mensual: {duracion_evolucion:?}; patrimonio: {duracion_patrimonio:?}");
    assert!(reporte_patrimonio.hay_datos);
    assert_eq!(reporte_patrimonio.evolucion_mensual.len(), 12);
    assert!(
        duracion_patrimonio < Duration::from_secs(1),
        "El informe de patrimonio tardó {duracion_patrimonio:?}; el límite es 1 s"
    );
}
