use std::time::{Duration, Instant};

use aplicacion::casos_uso::{elegir_categoria_grupo, sugerir_categoria};
use aplicacion::puertos::RepositorioCuentas;
use contrato::{
    CrearCuentaRequest, cuenta::TipoCuentaDTO, sincronizacion::CategoriaGrupoSeleccionDTO,
};
use infraestructura::{
    RepositorioCategoriasSqlite, RepositorioCuentasSqlite, RepositorioMovimientosSqlite,
    RepositorioSincronizacionSqlite, bd,
};
use rusqlite::{Connection, OpenFlags, params};
use uuid::Uuid;

const ALIMENTACION: &str = "00000000-0000-0000-0000-000000000001";
const MERCADO: &str = "00000000-0000-0000-0000-000000000101";
const SALUD: &str = "00000000-0000-0000-0000-000000000004";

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
        "file:sugerencias-integracion-{}?mode=memory&cache=shared",
        Uuid::new_v4()
    );
    let mut conexion = abrir_compartida(&uri);
    bd::migrar(&mut conexion).unwrap();
    (uri, conexion)
}

fn registrar_categoria_grupo(
    uri: &str,
    grupo_id: &str,
    categoria_id: &str,
) -> (
    RepositorioSincronizacionSqlite,
    RepositorioCategoriasSqlite,
    RepositorioMovimientosSqlite,
) {
    let sincronizacion = RepositorioSincronizacionSqlite::new(abrir_compartida(uri));
    let categorias = RepositorioCategoriasSqlite::new(abrir_compartida(uri));
    let movimientos = RepositorioMovimientosSqlite::new(abrir_compartida(uri));
    elegir_categoria_grupo::ejecutar(
        CategoriaGrupoSeleccionDTO {
            grupo_id: grupo_id.to_string(),
            categoria_id: categoria_id.to_string(),
        },
        &sincronizacion,
        &categorias,
    )
    .unwrap();
    (sincronizacion, categorias, movimientos)
}

#[test]
fn la_sugerencia_usa_la_categoria_predeterminada_activa_del_grupo() {
    let (uri, conexion) = base_de_pruebas();
    conexion
        .execute(
            "INSERT INTO categoria (id, nombre, tipo, padre_id, archivada)
             VALUES (?1, 'Mercado', 'Gasto', ?2, 0)",
            params![MERCADO, ALIMENTACION],
        )
        .unwrap();
    let (sincronizacion, categorias, movimientos) =
        registrar_categoria_grupo(&uri, "grupo-1", MERCADO);

    let sugerencia = sugerir_categoria::ejecutar(
        "texto sin coincidencias",
        Some("grupo-1"),
        &movimientos,
        &categorias,
        &sincronizacion,
    )
    .unwrap();

    assert_eq!(sugerencia.categoria_id.as_deref(), Some(MERCADO));
    assert_eq!(
        sugerencia.categoria_nombre.as_deref(),
        Some("Alimentación › Mercado")
    );
    assert_eq!(
        sugerencia.motivo,
        aplicacion::motor_sugerencias::MOTIVO_CATEGORIA_GRUPO
    );
}

#[test]
fn una_categoria_predeterminada_archivada_no_se_sugiere() {
    let (uri, conexion) = base_de_pruebas();
    let (sincronizacion, categorias, movimientos) =
        registrar_categoria_grupo(&uri, "grupo-1", ALIMENTACION);
    conexion
        .execute(
            "UPDATE categoria SET archivada = 1 WHERE id = ?1",
            [ALIMENTACION],
        )
        .unwrap();

    let sugerencia = sugerir_categoria::ejecutar(
        "texto sin coincidencias",
        Some("grupo-1"),
        &movimientos,
        &categorias,
        &sincronizacion,
    )
    .unwrap();

    assert_eq!(sugerencia.categoria_id, None);
    assert_eq!(
        sugerencia.motivo,
        aplicacion::motor_sugerencias::MOTIVO_SIN_SUGERENCIA
    );
}

#[test]
fn la_consulta_completa_cumple_el_limite_con_50_000_movimientos() {
    let (uri, mut conexion) = base_de_pruebas();
    let cuentas = RepositorioCuentasSqlite::new(abrir_compartida(&uri));
    let cuenta = cuentas
        .guardar_cuenta(&CrearCuentaRequest {
            nombre: "Cuenta de prueba".to_string(),
            tipo: TipoCuentaDTO::Efectivo,
            moneda_codigo: "VES".to_string(),
            saldo_inicial: "0".to_string(),
        })
        .unwrap();
    let (sincronizacion, categorias, movimientos) =
        registrar_categoria_grupo(&uri, "grupo-1", ALIMENTACION);

    {
        let transaccion = conexion.transaction().unwrap();
        for indice in 0..50_000 {
            let categoria_id = if indice == 49_999 {
                SALUD
            } else {
                ALIMENTACION
            };
            transaccion
                .execute(
                    "INSERT INTO movimiento
                     (id, cuenta_id, tipo, monto, fecha, categoria_id, nota)
                     VALUES (?1, ?2, 'Gasto', 100000000, '2026-12-01', ?3, ?4)",
                    params![
                        format!("movimiento-sugerencia-{indice}"),
                        cuenta.id.as_str(),
                        categoria_id,
                        format!("compra prueba {indice}")
                    ],
                )
                .unwrap();
        }
        transaccion.commit().unwrap();
    }

    let inicio = Instant::now();
    let sugerencia = sugerir_categoria::ejecutar(
        "compra prueba",
        Some("grupo-1"),
        &movimientos,
        &categorias,
        &sincronizacion,
    )
    .unwrap();
    let duracion = inicio.elapsed();

    assert_eq!(sugerencia.categoria_id.as_deref(), Some(ALIMENTACION));
    assert_eq!(
        sugerencia.motivo,
        aplicacion::motor_sugerencias::MOTIVO_PALABRA_EN_COMUN
    );

    let limite = if cfg!(debug_assertions) {
        Duration::from_millis(500)
    } else {
        Duration::from_millis(200)
    };
    assert!(
        duracion < limite,
        "La consulta completa tardó {duracion:?}; el límite es {limite:?}"
    );
}
