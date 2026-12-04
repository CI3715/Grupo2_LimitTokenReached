//! Integración de la categoría por defecto de un grupo (Entrega 9).

use aplicacion::casos_uso::aplicar_eventos_grupo::{
    ResultadoPreparacion, preparar_evento_con_categoria,
};
use aplicacion::casos_uso::elegir_categoria_grupo;
use aplicacion::puertos::{RepositorioCuentas, RepositorioSincronizacion};
use contrato::sincronizacion::CategoriaGrupoSeleccionDTO;
use contrato::{CuentaDTO, CuentaGrupoSeleccionDTO, EventoCambioDTO, TipoCuentaDTO};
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

fn repositorios_y_conexion() -> (
    RepositorioSincronizacionSqlite,
    RepositorioCategoriasSqlite,
    Connection,
) {
    let uri = format!(
        "file:categoria-grupo-{}?mode=memory&cache=shared",
        Uuid::new_v4()
    );
    let mut conexion = abrir_compartida(&uri);
    bd::migrar(&mut conexion).unwrap();

    (
        RepositorioSincronizacionSqlite::new(abrir_compartida(&uri)),
        RepositorioCategoriasSqlite::new(abrir_compartida(&uri)),
        conexion,
    )
}

fn repositorios() -> (RepositorioSincronizacionSqlite, RepositorioCategoriasSqlite) {
    let (sync, categorias, _) = repositorios_y_conexion();
    (sync, categorias)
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

#[test]
fn aplica_la_categoria_configurada_al_gasto_del_grupo() {
    let (sync, categorias, conexion) = repositorios_y_conexion();
    elegir_categoria_grupo::ejecutar(seleccion("grupo-1", ALIMENTACION), &sync, &categorias)
        .unwrap();
    conexion
        .execute(
            "INSERT INTO cuenta
             (id, nombre, tipo, moneda_codigo, saldo, creada_en, activa)
             VALUES ('00000000-0000-4000-8000-000000000010', 'Cuenta USD', 'Banco', 'USD',
                     10000000000, '2026-11-16', 1)",
            [],
        )
        .unwrap();
    sync.guardar_cuenta_grupo(&CuentaGrupoSeleccionDTO {
        grupo_id: "grupo-1".to_string(),
        cuenta_id: "00000000-0000-4000-8000-000000000010".to_string(),
        moneda: "USD".to_string(),
    })
    .unwrap();

    let evento = EventoCambioDTO {
        id_evento: "evento-hotel".to_string(),
        tipo: "GastoDeGrupoRegistrado".to_string(),
        grupo_id: "grupo-1".to_string(),
        gasto_id: "gasto-hotel".to_string(),
        concepto: "Hotel".to_string(),
        fecha: "2026-11-16T00:00:00Z".to_string(),
        moneda: "USD".to_string(),
        monto_parte: "33.34".to_string(),
        incluye_redondeo: true,
        posicion_cursor: 7,
    };
    let categoria = elegir_categoria_grupo::categoria_efectiva("grupo-1", &sync, &categorias)
        .expect("Debería resolver la categoría elegida para el grupo");
    let categoria_id = Uuid::parse_str(&categoria.id).unwrap();

    let resultado =
        preparar_evento_con_categoria(&evento, Some("Viaje"), categoria_id, &sync, &CuentasPrueba)
            .unwrap();

    match resultado {
        ResultadoPreparacion::Aplicar { movimiento, .. } => {
            assert_eq!(movimiento.categoria_id, categoria_id);
        }
        _ => panic!("Se esperaba un movimiento aplicable"),
    }
}

struct CuentasPrueba;

impl RepositorioCuentas for CuentasPrueba {
    fn guardar_cuenta(&self, _request: &contrato::CrearCuentaRequest) -> Result<CuentaDTO, String> {
        Err("No implementado".to_string())
    }

    fn obtener_cuentas(&self) -> Result<Vec<CuentaDTO>, String> {
        Ok(vec![CuentaDTO {
            id: "00000000-0000-4000-8000-000000000010".to_string(),
            nombre: "Cuenta USD".to_string(),
            tipo: TipoCuentaDTO::Banco,
            moneda_codigo: "USD".to_string(),
            saldo: "100.00".to_string(),
            creada_en: "2026-11-16T00:00:00Z".to_string(),
            activa: true,
        }])
    }

    fn obtener_cuenta_por_id(&self, id: &str) -> Result<CuentaDTO, String> {
        self.obtener_cuentas()?
            .into_iter()
            .find(|cuenta| cuenta.id == id)
            .ok_or_else(|| "Cuenta no encontrada".to_string())
    }
}
