use aplicacion::puertos::{RepositorioEventos, RepositorioMonedas, RepositorioPresupuestos};
use contrato::{
    moneda::CrearMonedaRequest,
    presupuesto::{DefinirPresupuestoRequest, EliminarPresupuestoRequest},
};
use infraestructura::{
    RepositorioEventosSqlite, RepositorioMonedasSqlite, RepositorioPresupuestosSqlite, bd,
};
use rusqlite::{Connection, OpenFlags};
use uuid::Uuid;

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

fn repositorios() -> (String, RepositorioPresupuestosSqlite) {
    let uri = format!(
        "file:presupuestos-{}?mode=memory&cache=shared",
        Uuid::new_v4()
    );
    let mut conexion = abrir_compartida(&uri);
    bd::migrar(&mut conexion).unwrap();
    conexion
        .execute(
            "INSERT INTO perfiles_locales (id, usuario_auth_id, creado_en)
             VALUES ('perfil-prueba', 'auth-prueba', '2026-11-30T00:00:00Z')",
            [],
        )
        .unwrap();
    conexion
        .execute(
            "UPDATE meta SET valor = 'perfil-prueba' WHERE clave = 'perfil_activo'",
            [],
        )
        .unwrap();
    let repo = RepositorioPresupuestosSqlite::new(abrir_compartida(&uri));
    (uri, repo)
}

fn definicion(categoria_id: &str, mes: &str, limite: i64) -> DefinirPresupuestoRequest {
    DefinirPresupuestoRequest {
        categoria_id: categoria_id.to_string(),
        limite,
        umbral_porcentaje: 80,
        mes: mes.to_string(),
    }
}

#[test]
fn conserva_historial_de_presupuestos_por_mes_y_reconstruye_desde_eventos() {
    let (uri, repo) = repositorios();
    let categoria_id = Uuid::from_u128(1).to_string();
    let primero = repo
        .definir(
            &definicion(&categoria_id, "2026-01", 100_000_000_000),
            "USD",
        )
        .unwrap();
    let segundo = repo
        .definir(
            &definicion(&categoria_id, "2026-02", 200_000_000_000),
            "USD",
        )
        .unwrap();

    assert_eq!(repo.obtener_para_mes("2025-12").unwrap().len(), 0);
    assert_eq!(
        repo.obtener_para_mes("2026-01").unwrap()[0].limite,
        100_000_000_000
    );
    assert_eq!(
        repo.obtener_para_mes("2026-02").unwrap()[0].limite,
        200_000_000_000
    );

    let eventos = RepositorioEventosSqlite::new(abrir_compartida(&uri));
    eventos.reconstruir_proyecciones_desde_eventos().unwrap();
    assert_eq!(repo.obtener_para_mes("2026-02").unwrap()[0].id, segundo.id);
    assert_eq!(repo.obtener_para_mes("2026-01").unwrap()[0].id, primero.id);
}

#[test]
fn eliminar_un_presupuesto_no_altera_los_meses_anteriores() {
    let (_uri, repo) = repositorios();
    let categoria_id = Uuid::from_u128(1).to_string();
    let budget = repo
        .definir(
            &definicion(&categoria_id, "2026-01", 100_000_000_000),
            "USD",
        )
        .unwrap();
    repo.eliminar(
        &EliminarPresupuestoRequest {
            presupuesto_id: budget.id,
        },
        "2026-03",
    )
    .unwrap();

    assert_eq!(repo.obtener_para_mes("2026-02").unwrap().len(), 1);
    assert!(repo.obtener_para_mes("2026-03").unwrap().is_empty());
    assert!(repo.obtener_para_mes("2026-12").unwrap().is_empty());
}

#[test]
fn rechaza_presupuesto_en_categoria_de_ingreso_o_inexistente() {
    let (_uri, repo) = repositorios();
    let categoria_ingreso = Uuid::from_u128(8).to_string();
    assert!(
        repo.definir(
            &definicion(&categoria_ingreso, "2026-01", 100_000_000_000),
            "USD"
        )
        .is_err()
    );
    assert!(
        repo.definir(&definicion("no-existe", "2026-01", 100), "USD")
            .is_err()
    );
}

#[test]
fn no_permite_presupuestar_categoria_archivada_o_de_otro_perfil() {
    let (uri, repo) = repositorios();
    let categoria_id = Uuid::from_u128(1).to_string();
    let conexion = abrir_compartida(&uri);
    conexion
        .execute(
            "UPDATE categoria SET archivada = 1 WHERE id = ?1",
            [&categoria_id],
        )
        .unwrap();
    assert!(
        repo.definir(&definicion(&categoria_id, "2026-01", 100), "USD")
            .is_err()
    );

    conexion
        .execute(
            "UPDATE categoria SET archivada = 0 WHERE id = ?1",
            [&categoria_id],
        )
        .unwrap();
    conexion
        .execute(
            "INSERT INTO perfiles_locales (id, usuario_auth_id, creado_en)
             VALUES ('perfil-ajeno', 'auth-ajeno', '2026-11-30T00:00:00Z')",
            [],
        )
        .unwrap();
    conexion
        .execute(
            "INSERT INTO categoria_propietario (categoria_id, perfil_id)
             VALUES (?1, 'perfil-ajeno')",
            [&categoria_id],
        )
        .unwrap();
    assert!(
        repo.definir(&definicion(&categoria_id, "2026-01", 100), "USD")
            .is_err()
    );
}

#[test]
fn una_moneda_referenciada_por_un_presupuesto_no_se_puede_eliminar() {
    let (uri, presupuestos) = repositorios();
    let monedas = RepositorioMonedasSqlite::new(abrir_compartida(&uri));
    monedas
        .guardar_moneda(&CrearMonedaRequest {
            codigo: "XYZ".to_string(),
            nombre: "Moneda de prueba".to_string(),
            simbolo: "X".to_string(),
            decimales: 2,
        })
        .unwrap();
    presupuestos
        .definir(
            &definicion(&Uuid::from_u128(1).to_string(), "2026-01", 100),
            "XYZ",
        )
        .unwrap();

    let error = monedas.eliminar_moneda("XYZ").unwrap_err();
    assert!(
        error.contains("asociada a un presupuesto"),
        "Error inesperado al eliminar moneda de presupuesto: {error}"
    );
}
