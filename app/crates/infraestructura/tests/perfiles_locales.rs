use std::str::FromStr;

use aplicacion::casos_uso::obtener_saldo_inicial_cuenta;
use aplicacion::puertos::RepositorioEventos;
use aplicacion::puertos::{RepositorioCategorias, RepositorioCuentas, RepositorioMovimientos};
use chrono::NaiveDate;
use contrato::{crear_cuenta::CrearCuentaRequest, cuenta::TipoCuentaDTO};
use dominio::{
    categoria::{Categoria, TipoCategoria},
    movimiento::{Movimiento, TipoMovimiento},
};
use infraestructura::{
    RepositorioCategoriasSqlite, RepositorioCuentasSqlite, RepositorioEventosSqlite,
    RepositorioMovimientosSqlite, RepositorioPerfilesSqlite, bd,
};
use rusqlite::{Connection, OpenFlags, params};
use rust_decimal::Decimal;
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

fn nueva_bd() -> (String, Connection) {
    let uri = format!("file:perfiles-{}?mode=memory&cache=shared", Uuid::new_v4());
    let mut conexion = abrir_compartida(&uri);
    bd::migrar(&mut conexion).unwrap();
    (uri, conexion)
}

fn insertar_perfil(conexion: &Connection, perfil_id: &str, usuario_auth_id: &str) {
    conexion
        .execute(
            "INSERT INTO perfiles_locales (id, usuario_auth_id, creado_en)
             VALUES (?1, ?2, '2026-11-30T00:00:00Z')",
            params![perfil_id, usuario_auth_id],
        )
        .unwrap();
}

fn insertar_cuenta(conexion: &Connection, id: &str, perfil_id: &str) {
    conexion
        .execute(
            "INSERT INTO cuenta
             (id, nombre, tipo, moneda_codigo, saldo, creada_en, activa)
             VALUES (?1, ?2, 'Efectivo', 'VES', 100000000, '2026-11-01', 1)",
            params![id, format!("Cuenta {id}")],
        )
        .unwrap();
    conexion
        .execute(
            "INSERT INTO cuenta_propietario (cuenta_id, perfil_id) VALUES (?1, ?2)",
            params![id, perfil_id],
        )
        .unwrap();
}

fn activar(conexion: &Connection, perfil_id: &str) {
    conexion
        .execute(
            "UPDATE meta SET valor = ?1 WHERE clave = 'perfil_activo'",
            [perfil_id],
        )
        .unwrap();
}

#[test]
fn la_identidad_de_autenticacion_se_vincula_a_un_perfil_local_estable() {
    let (uri, _conexion) = nueva_bd();
    let perfiles = RepositorioPerfilesSqlite::new(abrir_compartida(&uri));

    let ana = perfiles.activar_usuario("auth-ana").unwrap();
    let ana_repetida = perfiles.activar_usuario("auth-ana").unwrap();
    let beto = perfiles.activar_usuario("auth-beto").unwrap();

    assert_eq!(ana, ana_repetida);
    assert_ne!(ana, beto);
    assert_eq!(Uuid::parse_str(&ana).unwrap().to_string(), ana);
}

#[test]
fn el_ultimo_perfil_activo_se_conserva_para_el_modo_local() {
    let (uri, _conexion) = nueva_bd();
    let perfil_id = {
        let perfiles = RepositorioPerfilesSqlite::new(abrir_compartida(&uri));
        perfiles.activar_usuario("auth-ana").unwrap()
    };

    let perfiles_reabiertos = RepositorioPerfilesSqlite::new(abrir_compartida(&uri));
    assert_eq!(
        perfiles_reabiertos.obtener_perfil_activo().unwrap(),
        Some(perfil_id)
    );
}

#[test]
fn el_saldo_inicial_del_detalle_se_lee_del_evento_de_creacion_con_precision_exacta() {
    let (uri, _conexion) = nueva_bd();
    let perfiles = RepositorioPerfilesSqlite::new(abrir_compartida(&uri));
    perfiles.activar_usuario("auth-cuenta-detalle").unwrap();

    let cuentas = RepositorioCuentasSqlite::new(abrir_compartida(&uri));
    let eventos = RepositorioEventosSqlite::new(abrir_compartida(&uri));
    let cuenta = cuentas
        .guardar_cuenta(&CrearCuentaRequest {
            nombre: "Cuenta USDT".to_string(),
            tipo: TipoCuentaDTO::Efectivo,
            moneda_codigo: "USDT".to_string(),
            saldo_inicial: "1234.567890".to_string(),
        })
        .unwrap();

    let resultado = obtener_saldo_inicial_cuenta::ejecutar(&cuenta.id, &cuentas, &eventos).unwrap();

    assert_eq!(resultado.cuenta_id, cuenta.id);
    assert_eq!(resultado.saldo_inicial, "1234.567890");
}

#[test]
fn las_cuentas_y_categorias_se_filtran_por_perfil_y_no_se_pueden_cruzar() {
    let (uri, conexion) = nueva_bd();
    let perfil_a = Uuid::new_v4().to_string();
    let perfil_b = Uuid::new_v4().to_string();
    insertar_perfil(&conexion, &perfil_a, "auth-a");
    insertar_perfil(&conexion, &perfil_b, "auth-b");

    let cuenta_a = Uuid::new_v4().to_string();
    let cuenta_b = Uuid::new_v4().to_string();
    insertar_cuenta(&conexion, &cuenta_a, &perfil_a);
    insertar_cuenta(&conexion, &cuenta_b, &perfil_b);

    let categoria_b = Uuid::new_v4();
    conexion
        .execute(
            "INSERT INTO categoria (id, nombre, tipo, creada_en)
             VALUES (?1, 'Privada B', 'Gasto', '2026-11-30T00:00:00Z')",
            [categoria_b.to_string()],
        )
        .unwrap();
    conexion
        .execute(
            "INSERT INTO categoria_propietario (categoria_id, perfil_id)
             VALUES (?1, ?2)",
            params![categoria_b.to_string(), perfil_b],
        )
        .unwrap();

    let cuentas = RepositorioCuentasSqlite::new(abrir_compartida(&uri));
    let categorias = RepositorioCategoriasSqlite::new(abrir_compartida(&uri));
    let movimientos = RepositorioMovimientosSqlite::new(abrir_compartida(&uri));

    activar(&conexion, &perfil_a);
    let lista_a = cuentas.obtener_cuentas().unwrap();
    assert_eq!(lista_a.len(), 1);
    assert_eq!(lista_a[0].id, cuenta_a);
    assert!(cuentas.obtener_cuenta_por_id(&cuenta_b).is_err());
    assert!(
        categorias
            .obtener_categorias()
            .unwrap()
            .iter()
            .all(|categoria| categoria.id != categoria_b)
    );

    let movimiento_ajeno = Movimiento {
        id: Uuid::new_v4(),
        cuenta_id: Uuid::parse_str(&cuenta_b).unwrap(),
        tipo: TipoMovimiento::Gasto,
        monto: Decimal::from_str("5").unwrap(),
        fecha: NaiveDate::from_ymd_opt(2026, 11, 30).unwrap(),
        categoria_id: Uuid::from_u128(1),
        nota: None,
    };
    assert!(movimientos.guardar_movimiento(&movimiento_ajeno).is_err());

    activar(&conexion, &perfil_b);
    let lista_b = cuentas.obtener_cuentas().unwrap();
    assert_eq!(lista_b.len(), 1);
    assert_eq!(lista_b[0].id, cuenta_b);
    assert!(
        categorias
            .obtener_categorias()
            .unwrap()
            .iter()
            .any(|categoria| categoria.id == categoria_b)
    );
}

#[test]
fn la_migracion_heredada_requiere_decision_explicita_y_transfiere_solo_al_confirmar() {
    let (uri, conexion) = nueva_bd();
    let cuenta_legada = Uuid::new_v4().to_string();
    insertar_cuenta(&conexion, &cuenta_legada, bd::PERFIL_LEGADO_ID);
    let categorias = RepositorioCategoriasSqlite::new(abrir_compartida(&uri));
    let categoria_legada = Uuid::new_v4().to_string();
    categorias
        .guardar_categoria(&Categoria {
            id: Uuid::parse_str(&categoria_legada).unwrap(),
            nombre: "Categoría legada".to_string(),
            tipo: TipoCategoria::Gasto,
            padre_id: None,
            archivada: false,
        })
        .unwrap();
    conexion
        .execute(
            "INSERT INTO categoria_por_grupo
             (perfil_id, grupo_id, categoria_id, actualizada_en)
             VALUES (?1, 'grupo-legado', ?2, '2026-12-01T00:00:00Z')",
            params![bd::PERFIL_LEGADO_ID, categoria_legada],
        )
        .unwrap();

    let perfiles = RepositorioPerfilesSqlite::new(abrir_compartida(&uri));
    let perfil_a = perfiles.activar_usuario("auth-a").unwrap();
    assert!(perfiles.hay_datos_heredados_pendientes().unwrap());
    perfiles.resolver_datos_heredados(false).unwrap();
    assert!(!perfiles.hay_datos_heredados_pendientes().unwrap());
    let perfil_categoria: String = conexion
        .query_row(
            "SELECT perfil_id FROM categoria_por_grupo WHERE grupo_id = 'grupo-legado'",
            [],
            |fila| fila.get(0),
        )
        .unwrap();
    assert_eq!(perfil_categoria, bd::PERFIL_LEGADO_ID);

    let perfil_b = perfiles.activar_usuario("auth-b").unwrap();
    assert_ne!(perfil_a, perfil_b);
    assert!(perfiles.hay_datos_heredados_pendientes().unwrap());
    perfiles.resolver_datos_heredados(true).unwrap();
    assert!(!perfiles.hay_datos_heredados_pendientes().unwrap());

    let propietario: String = conexion
        .query_row(
            "SELECT perfil_id FROM cuenta_propietario WHERE cuenta_id = ?1",
            [&cuenta_legada],
            |fila| fila.get(0),
        )
        .unwrap();
    assert_eq!(propietario, perfil_b);
    let perfil_categoria: String = conexion
        .query_row(
            "SELECT perfil_id FROM categoria_por_grupo WHERE grupo_id = 'grupo-legado'",
            [],
            |fila| fila.get(0),
        )
        .unwrap();
    assert_eq!(perfil_categoria, perfil_b);
}

#[test]
fn las_cuentas_nuevas_se_asocian_al_perfil_que_estaba_activo_al_crearlas() {
    let (uri, conexion) = nueva_bd();
    let perfiles = RepositorioPerfilesSqlite::new(abrir_compartida(&uri));
    let perfil_a = perfiles.activar_usuario("auth-a").unwrap();
    let cuentas = RepositorioCuentasSqlite::new(abrir_compartida(&uri));
    let cuenta = cuentas
        .guardar_cuenta(&CrearCuentaRequest {
            nombre: "Cuenta de Ana".to_string(),
            tipo: TipoCuentaDTO::Efectivo,
            moneda_codigo: "VES".to_string(),
            saldo_inicial: "125.50".to_string(),
        })
        .unwrap();

    let propietario: String = conexion
        .query_row(
            "SELECT perfil_id FROM cuenta_propietario WHERE cuenta_id = ?1",
            [&cuenta.id],
            |fila| fila.get(0),
        )
        .unwrap();
    assert_eq!(propietario, perfil_a);

    let perfil_b = perfiles.activar_usuario("auth-b").unwrap();
    assert_ne!(perfil_a, perfil_b);
    assert!(cuentas.obtener_cuentas().unwrap().is_empty());
}

#[test]
fn listar_dtos_expone_solo_las_categorias_visibles_del_perfil() {
    let (uri, conexion) = nueva_bd();
    let perfiles = RepositorioPerfilesSqlite::new(abrir_compartida(&uri));
    let perfil_a = perfiles.activar_usuario("auth-a").unwrap();
    let categorias = RepositorioCategoriasSqlite::new(abrir_compartida(&uri));
    let categoria = Categoria {
        id: Uuid::new_v4(),
        nombre: "Personal de Ana".to_string(),
        tipo: TipoCategoria::Gasto,
        padre_id: None,
        archivada: false,
    };
    categorias.guardar_categoria(&categoria).unwrap();

    assert!(
        categorias
            .listar_dtos()
            .unwrap()
            .iter()
            .any(|dto| dto.id == categoria.id.to_string())
    );

    let perfil_b = perfiles.activar_usuario("auth-b").unwrap();
    activar(&conexion, &perfil_b);
    assert!(
        categorias
            .listar_dtos()
            .unwrap()
            .iter()
            .all(|dto| dto.id != categoria.id.to_string())
    );
    assert_ne!(perfil_a, perfil_b);
}

#[test]
fn la_exportacion_de_eventos_solo_lista_el_perfil_activo() {
    let (uri, conexion) = nueva_bd();
    let perfiles = RepositorioPerfilesSqlite::new(abrir_compartida(&uri));
    let perfil_a = perfiles.activar_usuario("auth-a").unwrap();
    let evento_a = bd::insertar_evento(
        &conexion,
        "DatoLocal",
        &serde_json::json!({"valor": "solo-a"}),
    )
    .unwrap();

    let perfil_b = perfiles.activar_usuario("auth-b").unwrap();
    let evento_b = bd::insertar_evento(
        &conexion,
        "DatoLocal",
        &serde_json::json!({"valor": "solo-b"}),
    )
    .unwrap();

    let eventos = RepositorioEventosSqlite::new(abrir_compartida(&uri));
    assert_eq!(
        eventos
            .listar_eventos_ordenados()
            .unwrap()
            .iter()
            .map(|evento| evento.id.as_str())
            .collect::<Vec<_>>(),
        vec![evento_b.as_str()]
    );

    activar(&conexion, &perfil_a);
    assert_eq!(
        eventos
            .listar_eventos_ordenados()
            .unwrap()
            .iter()
            .map(|evento| evento.id.as_str())
            .collect::<Vec<_>>(),
        vec![evento_a.as_str()]
    );
    assert_ne!(perfil_a, perfil_b);
}
