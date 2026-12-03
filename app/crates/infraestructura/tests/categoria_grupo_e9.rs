//! Integración de la categoría por defecto de un grupo (Entrega 9).

use aplicacion::casos_uso::elegir_categoria_grupo;
use contrato::sincronizacion::CategoriaGrupoSeleccionDTO;
use infraestructura::{RepositorioCategoriasSqlite, RepositorioSincronizacionSqlite, bd};
use rusqlite::{Connection, OpenFlags, params};
use uuid::Uuid;

const ALIMENTACION: &str = "00000000-0000-0000-0000-000000000001";
const OTROS_GASTOS: &str = "00000000-0000-0000-0000-000000000007";
const SALARIO: &str = "00000000-0000-0000-0000-000000000008";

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

fn repositorios() -> (RepositorioSincronizacionSqlite, RepositorioCategoriasSqlite) {
    let uri = format!(
        "file:categoria-grupo-{}?mode=memory&cache=shared",
        Uuid::new_v4()
    );
    let mut conexion = abrir_compartida(&uri);
    bd::migrar(&mut conexion).unwrap();

    (
        RepositorioSincronizacionSqlite::new(abrir_compartida(&uri)),
        RepositorioCategoriasSqlite::new(abrir_compartida(&uri)),
    )
}

fn seleccion(grupo_id: &str, categoria_id: &str) -> CategoriaGrupoSeleccionDTO {
    CategoriaGrupoSeleccionDTO {
        grupo_id: grupo_id.to_string(),
        categoria_id: categoria_id.to_string(),
    }
}

fn archivar(categorias: &RepositorioCategoriasSqlite, categoria_id: &str) {
    let conexion = categorias.conexion.lock().unwrap();
    conexion
        .execute(
            "UPDATE categoria SET archivada = 1 WHERE id = ?1",
            [categoria_id],
        )
        .unwrap();
}

#[test]
fn guarda_una_categoria_de_gasto_disponible() {
    let (sync, categorias) = repositorios();

    let categoria =
        elegir_categoria_grupo::ejecutar(seleccion("grupo-1", ALIMENTACION), &sync, &categorias)
            .expect("La categoría debería aceptarse");

    assert_eq!(categoria.id, ALIMENTACION);
    assert_eq!(
        elegir_categoria_grupo::obtener("grupo-1", &sync).unwrap(),
        Some(seleccion("grupo-1", ALIMENTACION))
    );
}

#[test]
fn rechaza_una_categoria_de_ingreso() {
    let (sync, categorias) = repositorios();

    let error = elegir_categoria_grupo::ejecutar(seleccion("grupo-1", SALARIO), &sync, &categorias)
        .expect_err("Una categoría de ingreso debería rechazarse");

    assert!(error.contains("no está disponible para gastos"));
    assert_eq!(
        elegir_categoria_grupo::obtener("grupo-1", &sync).unwrap(),
        None
    );
}

#[test]
fn rechaza_una_categoria_archivada() {
    let (sync, categorias) = repositorios();
    archivar(&categorias, ALIMENTACION);

    let error =
        elegir_categoria_grupo::ejecutar(seleccion("grupo-1", ALIMENTACION), &sync, &categorias)
            .expect_err("Una categoría archivada debería rechazarse");

    assert!(error.contains("no está disponible para gastos"));
}

#[test]
fn rechaza_una_subcategoria_cuyo_padre_esta_archivado() {
    let (sync, categorias) = repositorios();
    {
        let conexion = categorias.conexion.lock().unwrap();
        conexion
            .execute(
                "INSERT INTO categoria (id, nombre, tipo, padre_id, archivada)
                 VALUES ('00000000-0000-0000-0000-000000000100', 'Mercado', 'Gasto', ?1, 0)",
                params![ALIMENTACION],
            )
            .unwrap();
    }
    archivar(&categorias, ALIMENTACION);

    let error = elegir_categoria_grupo::ejecutar(
        seleccion("grupo-1", "00000000-0000-0000-0000-000000000100"),
        &sync,
        &categorias,
    )
    .expect_err("Una subcategoría con padre archivado debería rechazarse");

    assert!(error.contains("no está disponible para gastos"));
}

#[test]
fn usa_otros_gastos_cuando_no_hay_seleccion() {
    let (sync, categorias) = repositorios();

    let categoria = elegir_categoria_grupo::categoria_efectiva("grupo-1", &sync, &categorias)
        .expect("Debería caer en Otros gastos");

    assert_eq!(categoria.id, OTROS_GASTOS);
}

#[test]
fn usa_otros_gastos_cuando_la_categoria_elegida_se_archiva() {
    let (sync, categorias) = repositorios();
    elegir_categoria_grupo::ejecutar(seleccion("grupo-1", ALIMENTACION), &sync, &categorias)
        .unwrap();

    archivar(&categorias, ALIMENTACION);

    let categoria = elegir_categoria_grupo::categoria_efectiva("grupo-1", &sync, &categorias)
        .expect("Debería caer en Otros gastos");

    assert_eq!(categoria.id, OTROS_GASTOS);
}
