use chrono::NaiveDate;
use rusqlite::{Connection, params};
use rust_decimal::Decimal;
use uuid::Uuid;

use aplicacion::puertos::RepositorioMovimientos;
use dominio::movimiento::{Ajuste, Movimiento, TipoMovimiento};
use infraestructura::RepositorioMovimientosSqlite;
use infraestructura::bd;

fn crear_repositorio() -> RepositorioMovimientosSqlite {
    let mut conexion =
        Connection::open_in_memory().expect("No se pudo crear la base SQLite en memoria");

    bd::migrar(&mut conexion).expect("No se pudieron ejecutar las migraciones");

    let cuenta_id = Uuid::from_u128(1000);

    conexion
        .execute(
            "
            INSERT INTO cuenta (id, nombre, tipo, moneda_codigo, saldo)
            VALUES (?1, ?2, ?3, ?4, ?5)
            ",
            params![
                cuenta_id.to_string(),
                "Cuenta de prueba",
                "Efectivo",
                "USD",
                10_000_000_000_i64,
            ],
        )
        .expect("No se pudo crear la cuenta de prueba");

    RepositorioMovimientosSqlite::new(conexion)
}

fn consultar_saldo(repo: &RepositorioMovimientosSqlite, cuenta_id: &Uuid) -> Decimal {
    let conn = repo.conexion.lock().unwrap();
    let saldo_raw: i64 = conn
        .query_row(
            "SELECT saldo FROM cuenta WHERE id = ?1",
            rusqlite::params![cuenta_id.to_string()],
            |row| row.get(0),
        )
        .map_err(|e| format!("No se pudo consultar el saldo: {e}"))
        .unwrap();

    Decimal::new(saldo_raw, 8).normalize()
}

#[test]
fn guardar_ingreso_aumenta_el_saldo_y_persiste_el_movimiento() {
    let repo = crear_repositorio();

    let cuenta_id = Uuid::from_u128(1000);
    let movimiento_id = Uuid::from_u128(2000);
    let categoria_ingreso_id = Uuid::from_u128(8);

    let movimiento = Movimiento {
        id: movimiento_id,
        cuenta_id,
        tipo: TipoMovimiento::Ingreso,
        monto: Decimal::new(50, 0),
        fecha: NaiveDate::from_ymd_opt(2026, 10, 22).expect("Fecha de prueba inválida"),
        categoria_id: categoria_ingreso_id,
        nota: Some("Ingreso de prueba".to_string()),
    };

    let dto = repo
        .guardar_movimiento(&movimiento)
        .expect("No se pudo guardar el ingreso");

    assert_eq!(dto.id, movimiento_id.to_string());
    assert_eq!(dto.cuenta_id, cuenta_id.to_string());
    assert_eq!(dto.monto, "50");
    assert!(!dto.es_correccion);

    assert_eq!(consultar_saldo(&repo, &cuenta_id), Decimal::new(150, 0));

    let movimiento_guardado = repo
        .obtener_movimiento_por_id(&movimiento_id)
        .expect("No se pudo consultar el movimiento guardado");

    assert_eq!(movimiento_guardado, movimiento);
}

#[test]
fn guardar_gasto_disminuye_el_saldo() {
    let repo = crear_repositorio();

    let cuenta_id = Uuid::from_u128(1000);
    let movimiento_id = Uuid::from_u128(3000);
    let categoria_gasto_id = Uuid::from_u128(1);

    let movimiento = Movimiento {
        id: movimiento_id,
        cuenta_id,
        tipo: TipoMovimiento::Gasto,
        monto: Decimal::new(30, 0),
        fecha: NaiveDate::from_ymd_opt(2026, 10, 22).expect("Fecha de prueba inválida"),
        categoria_id: categoria_gasto_id,
        nota: Some("Gasto de prueba".to_string()),
    };

    repo.guardar_movimiento(&movimiento)
        .expect("No se pudo guardar el gasto");

    assert_eq!(consultar_saldo(&repo, &cuenta_id), Decimal::new(70, 0));
}

#[test]
fn historial_para_sugerencias_incluye_solo_gastos_con_nota_del_perfil_activo() {
    let repo = crear_repositorio();
    let cuenta_default_id = Uuid::from_u128(1000);
    repo.guardar_movimiento(&Movimiento {
        id: Uuid::from_u128(3001),
        cuenta_id: cuenta_default_id,
        tipo: TipoMovimiento::Gasto,
        monto: Decimal::new(5, 0),
        fecha: NaiveDate::from_ymd_opt(2026, 10, 20).unwrap(),
        categoria_id: Uuid::from_u128(1),
        nota: Some("Gasto del perfil local".to_string()),
    })
    .unwrap();

    {
        let conexion = repo.conexion.lock().unwrap();
        let cuenta_perfil_id = Uuid::from_u128(1001).to_string();
        conexion
            .execute(
                "INSERT INTO perfiles_locales (id, usuario_auth_id, creado_en)
                 VALUES ('perfil-sugerencias', 'auth-sugerencias', '2026-10-20T00:00:00Z')",
                [],
            )
            .unwrap();
        conexion
            .execute(
                "INSERT INTO cuenta (id, nombre, tipo, moneda_codigo, saldo)
                 VALUES (?1, 'Cuenta del perfil', 'Efectivo', 'USD', 0)",
                [&cuenta_perfil_id],
            )
            .unwrap();
        conexion
            .execute(
                "INSERT INTO cuenta_propietario (cuenta_id, perfil_id)
                 VALUES (?1, 'perfil-sugerencias')",
                [&cuenta_perfil_id],
            )
            .unwrap();
        conexion
            .execute(
                "INSERT INTO movimiento
                 (id, cuenta_id, tipo, monto, fecha, categoria_id, nota)
                 VALUES
                 ('gasto-perfil', ?1, 'Gasto', 100, '2026-10-21',
                  '00000000-0000-0000-0000-000000000001', 'Farmacia'),
                 ('ingreso-perfil', ?1, 'Ingreso', 100, '2026-10-22',
                  '00000000-0000-0000-0000-000000000008', 'Farmacia'),
                 ('gasto-sin-nota', ?1, 'Gasto', 100, '2026-10-23',
                  '00000000-0000-0000-0000-000000000001', NULL)",
                [&cuenta_perfil_id],
            )
            .unwrap();
        conexion
            .execute(
                "UPDATE meta SET valor = 'perfil-sugerencias'
                 WHERE clave = 'perfil_activo'",
                [],
            )
            .unwrap();
    }

    let historial = repo.obtener_historial_para_sugerencias().unwrap();
    assert_eq!(historial.len(), 1);
    assert_eq!(historial[0].nota, "Farmacia");
    assert_eq!(historial[0].fecha, "2026-10-21");
    assert_eq!(
        historial[0].categoria_id,
        "00000000-0000-0000-0000-000000000001"
    );
}

#[test]
fn guardar_gasto_con_saldo_negativo_persiste_el_nuevo_saldo() {
    let repo = crear_repositorio();

    let cuenta_id = Uuid::from_u128(1000);
    let movimiento = Movimiento {
        id: Uuid::from_u128(3500),
        cuenta_id,
        tipo: TipoMovimiento::Gasto,
        monto: Decimal::new(150, 0),
        fecha: NaiveDate::from_ymd_opt(2026, 10, 22).expect("Fecha de prueba inválida"),
        categoria_id: Uuid::from_u128(1),
        nota: Some("Gasto que deja saldo negativo".to_string()),
    };

    repo.guardar_movimiento(&movimiento)
        .expect("El repositorio debe permitir persistir el saldo negativo");

    assert_eq!(consultar_saldo(&repo, &cuenta_id), Decimal::new(-50, 0));
}

#[test]
fn guardar_ajuste_actualiza_el_saldo_y_persiste_la_correccion() {
    let repo = crear_repositorio();

    let cuenta_id = Uuid::from_u128(1000);
    let movimiento_id = Uuid::from_u128(4000);
    let ajuste_id = Uuid::from_u128(5000);
    let categoria_ingreso_id = Uuid::from_u128(8);

    let movimiento = Movimiento {
        id: movimiento_id,
        cuenta_id,
        tipo: TipoMovimiento::Ingreso,
        monto: Decimal::new(50, 0),
        fecha: NaiveDate::from_ymd_opt(2026, 10, 22).expect("Fecha de prueba inválida"),
        categoria_id: categoria_ingreso_id,
        nota: Some("Ingreso corregible".to_string()),
    };

    repo.guardar_movimiento(&movimiento)
        .expect("No se pudo guardar el movimiento original");

    assert_eq!(consultar_saldo(&repo, &cuenta_id), Decimal::new(150, 0));

    let ajuste = Ajuste {
        id: ajuste_id,
        movimiento_original_id: movimiento_id,
        cuenta_id,
        tipo_original: TipoMovimiento::Ingreso,
        variacion_monto: Decimal::new(-20, 0),
    };

    let dto = repo
        .guardar_ajuste(&ajuste)
        .expect("No se pudo guardar el ajuste");

    assert_eq!(dto.id, ajuste_id.to_string());
    assert!(dto.es_correccion);
    assert_eq!(dto.movimiento_original_id, Some(movimiento_id.to_string()));
    assert_eq!(dto.monto_resultante, "30");

    assert_eq!(consultar_saldo(&repo, &cuenta_id), Decimal::new(130, 0));

    let ajustes = repo
        .obtener_ajustes_de_movimiento(&movimiento_id)
        .expect("No se pudieron consultar los ajustes");

    assert_eq!(ajustes.len(), 1);
    assert_eq!(ajustes[0], ajuste);

    let conexion = repo.conexion.lock().unwrap();
    let (fecha_ajuste, datos_evento): (String, String) = conexion
        .query_row(
            "SELECT ajuste.fecha, eventos.datos
             FROM ajuste
             JOIN eventos ON eventos.tipo = 'MovimientoCorregido'
             WHERE ajuste.id = ?1",
            [ajuste_id.to_string()],
            |fila| Ok((fila.get(0)?, fila.get(1)?)),
        )
        .expect("No se pudo consultar la fecha del ajuste y su evento");
    let datos_evento: serde_json::Value =
        serde_json::from_str(&datos_evento).expect("El evento debe contener JSON válido");
    assert_eq!(datos_evento["fecha"], fecha_ajuste);
}

#[test]
fn historial_ordena_las_correcciones_por_secuencia_y_no_por_uuid() {
    let repo = crear_repositorio();
    let cuenta_id = Uuid::from_u128(1000);
    let movimiento_id = Uuid::from_u128(4100);

    repo.guardar_movimiento(&Movimiento {
        id: movimiento_id,
        cuenta_id,
        tipo: TipoMovimiento::Ingreso,
        monto: Decimal::new(50, 0),
        fecha: NaiveDate::from_ymd_opt(2026, 10, 22).expect("Fecha de prueba inválida"),
        categoria_id: Uuid::from_u128(8),
        nota: None,
    })
    .expect("No se pudo guardar el movimiento original");

    let primera = Ajuste {
        id: Uuid::from_u128(9000),
        movimiento_original_id: movimiento_id,
        cuenta_id,
        tipo_original: TipoMovimiento::Ingreso,
        variacion_monto: Decimal::new(-10, 0),
    };
    let segunda = Ajuste {
        id: Uuid::from_u128(1),
        movimiento_original_id: movimiento_id,
        cuenta_id,
        tipo_original: TipoMovimiento::Ingreso,
        variacion_monto: Decimal::new(-10, 0),
    };

    repo.guardar_ajuste(&primera)
        .expect("No se pudo guardar la primera corrección");
    repo.guardar_ajuste(&segunda)
        .expect("No se pudo guardar la segunda corrección");

    let historial = repo
        .obtener_historial_de_cuenta(&cuenta_id)
        .expect("No se pudo consultar el historial");
    let correcciones: Vec<_> = historial
        .into_iter()
        .filter(|movimiento| movimiento.es_correccion)
        .collect();

    assert_eq!(correcciones.len(), 2);
    assert_eq!(correcciones[0].id, segunda.id.to_string());
    assert_eq!(correcciones[1].id, primera.id.to_string());
    assert_eq!(correcciones[0].monto_resultante, "30");
    assert_eq!(correcciones[1].monto_resultante, "40");
}

#[test]
fn obtener_categorias_devuelve_las_categorias_de_la_migracion() {
    let repo = crear_repositorio();

    let categorias = repo
        .obtener_categorias()
        .expect("No se pudieron consultar las categorías");

    assert_eq!(categorias.len(), 11);

    assert!(
        categorias
            .iter()
            .any(|categoria| categoria.id == Uuid::from_u128(1))
    );

    assert!(
        categorias
            .iter()
            .any(|categoria| categoria.id == Uuid::from_u128(8))
    );
}
