use aplicacion::puertos::{
    RepositorioCategorias, RepositorioCuentas, RepositorioMovimientos, RepositorioPresupuestos,
};
use chrono::NaiveDate;
use contrato::{
    categoria::RenombrarCategoriaRequest,
    crear_cuenta::CrearCuentaRequest,
    cuenta::{CuentaDTO, TipoCuentaDTO},
    presupuesto::{DefinirPresupuestoRequest, EliminarPresupuestoRequest},
};
use dominio::{
    categoria::{Categoria, TipoCategoria},
    movimiento::{Ajuste, Movimiento, TipoMovimiento},
};
use infraestructura::{
    RepositorioCategoriasSqlite, RepositorioCuentasSqlite, RepositorioMovimientosSqlite,
    RepositorioPerfilesSqlite, RepositorioPresupuestosSqlite, bd,
};
use rusqlite::{Connection, OpenFlags, OptionalExtension, params};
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

/// Base en memoria exclusiva de cada prueba. En la aplicación real hay una
/// sola `libro.db` y los perfiles son filas, no bases separadas.
fn base_de_pruebas() -> (String, Connection) {
    let uri = format!("file:adopcion-{}?mode=memory&cache=shared", Uuid::new_v4());
    let mut conexion = abrir_compartida(&uri);
    bd::migrar(&mut conexion).unwrap();
    (uri, conexion)
}

fn activar(conexion: &Connection, perfil_id: &str) {
    conexion
        .execute(
            "UPDATE meta SET valor = ?1 WHERE clave = 'perfil_activo'",
            [perfil_id],
        )
        .unwrap();
}

fn crear_cuenta(repo: &RepositorioCuentasSqlite, nombre: &str) -> CuentaDTO {
    repo.guardar_cuenta(&CrearCuentaRequest {
        nombre: nombre.to_string(),
        tipo: TipoCuentaDTO::Efectivo,
        moneda_codigo: "VES".to_string(),
        saldo_inicial: "100".to_string(),
    })
    .unwrap()
}

fn crear_categoria(repo: &RepositorioCategoriasSqlite, nombre: &str) -> String {
    repo.guardar_categoria(&Categoria {
        id: Uuid::new_v4(),
        nombre: nombre.to_string(),
        tipo: TipoCategoria::Gasto,
        padre_id: None,
        archivada: false,
    })
    .unwrap()
    .id
}

fn crear_movimiento(
    repo: &RepositorioMovimientosSqlite,
    cuenta_id: &str,
    categoria_id: &str,
) -> String {
    repo.guardar_movimiento(&Movimiento {
        id: Uuid::new_v4(),
        cuenta_id: Uuid::parse_str(cuenta_id).unwrap(),
        tipo: TipoMovimiento::Gasto,
        monto: Decimal::from(10),
        fecha: NaiveDate::from_ymd_opt(2026, 12, 1).unwrap(),
        categoria_id: Uuid::parse_str(categoria_id).unwrap(),
        nota: None,
    })
    .unwrap()
    .id
}

fn definir_presupuesto(repo: &RepositorioPresupuestosSqlite, categoria_id: &str) {
    repo.definir(
        &DefinirPresupuestoRequest {
            categoria_id: categoria_id.to_string(),
            limite: 100_000_000,
            umbral_porcentaje: 80,
            mes: "2026-12".to_string(),
        },
        "VES",
    )
    .unwrap();
}

fn propietario(conexion: &Connection, tabla: &str, columna: &str, id: &str) -> String {
    conexion
        .query_row(
            &format!("SELECT perfil_id FROM {tabla} WHERE {columna} = ?1"),
            [id],
            |fila| fila.get(0),
        )
        .unwrap()
}

#[test]
fn adoptar_una_cuenta_mueve_sus_eventos_categorias_y_presupuestos() {
    let (uri, conexion) = base_de_pruebas();
    let cuentas = RepositorioCuentasSqlite::new(abrir_compartida(&uri));
    let categorias = RepositorioCategoriasSqlite::new(abrir_compartida(&uri));
    let movimientos = RepositorioMovimientosSqlite::new(abrir_compartida(&uri));
    let presupuestos = RepositorioPresupuestosSqlite::new(abrir_compartida(&uri));

    let cuenta_a = crear_cuenta(&cuentas, "Cuenta A");
    let cuenta_b = crear_cuenta(&cuentas, "Cuenta B");
    let categoria_a = crear_categoria(&categorias, "Solo de A");
    let categoria_b = crear_categoria(&categorias, "Solo de B");
    categorias
        .renombrar_categoria(&RenombrarCategoriaRequest {
            categoria_id: categoria_a.clone(),
            nuevo_nombre: "Categoría renombrada de A".to_string(),
        })
        .unwrap();
    let movimiento_a = crear_movimiento(&movimientos, &cuenta_a.id, &categoria_a);
    crear_movimiento(&movimientos, &cuenta_b.id, &categoria_b);
    movimientos
        .guardar_ajuste(&Ajuste {
            id: Uuid::new_v4(),
            movimiento_original_id: Uuid::parse_str(&movimiento_a).unwrap(),
            cuenta_id: Uuid::parse_str(&cuenta_a.id).unwrap(),
            tipo_original: TipoMovimiento::Gasto,
            variacion_monto: Decimal::from(2),
        })
        .unwrap();
    definir_presupuesto(&presupuestos, &categoria_a);

    let perfiles = RepositorioPerfilesSqlite::new(abrir_compartida(&uri));
    let perfil = perfiles.activar_usuario("auth-ana").unwrap();

    assert_eq!(perfiles.listar_cuentas_default().unwrap().len(), 2);
    assert!(perfiles.hay_cuentas_default_pendientes().unwrap());

    perfiles
        .adoptar_cuentas_default(&[cuenta_a.id.clone()])
        .unwrap();

    assert!(!perfiles.hay_cuentas_default_pendientes().unwrap());
    let restantes = perfiles.listar_cuentas_default().unwrap();
    assert_eq!(restantes.len(), 1);
    assert_eq!(restantes[0].id, cuenta_b.id);

    assert_eq!(
        propietario(&conexion, "cuenta_propietario", "cuenta_id", &cuenta_a.id),
        perfil
    );
    assert_eq!(
        propietario(&conexion, "cuenta_propietario", "cuenta_id", &cuenta_b.id),
        bd::PERFIL_LEGADO_ID
    );
    assert_eq!(
        propietario(
            &conexion,
            "categoria_propietario",
            "categoria_id",
            &categoria_a
        ),
        perfil
    );
    assert_eq!(
        propietario(
            &conexion,
            "categoria_propietario",
            "categoria_id",
            &categoria_b
        ),
        bd::PERFIL_LEGADO_ID
    );

    let vistas = cuentas.obtener_cuentas().unwrap();
    assert_eq!(vistas.len(), 1);
    assert_eq!(vistas[0].id, cuenta_a.id);
    assert_eq!(presupuestos.obtener_para_mes("2026-12").unwrap().len(), 1);

    let correcciones_nuevas: i64 = conexion
        .query_row(
            "SELECT COUNT(*)
             FROM eventos e
             JOIN evento_perfil ep ON ep.evento_id = e.id
             WHERE e.tipo = 'MovimientoCorregido' AND ep.perfil_id = ?1",
            [&perfil],
            |fila| fila.get(0),
        )
        .unwrap();
    assert_eq!(correcciones_nuevas, 1);
    let renombrados_nuevos: i64 = conexion
        .query_row(
            "SELECT COUNT(*)
             FROM eventos e
             JOIN evento_perfil ep ON ep.evento_id = e.id
             WHERE e.tipo = 'CategoriaRenombrada'
               AND json_extract(e.datos, '$.id') = ?1
               AND ep.perfil_id = ?2",
            params![categoria_a, perfil],
            |fila| fila.get(0),
        )
        .unwrap();
    assert_eq!(renombrados_nuevos, 1);

    activar(&conexion, bd::PERFIL_LEGADO_ID);
    let cuentas_legado = cuentas.obtener_cuentas().unwrap();
    assert_eq!(cuentas_legado.len(), 1);
    assert_eq!(cuentas_legado[0].id, cuenta_b.id);
    assert!(
        categorias
            .listar_dtos()
            .unwrap()
            .iter()
            .all(|categoria| categoria.id != categoria_a)
    );
    assert!(presupuestos.obtener_para_mes("2026-12").unwrap().is_empty());

    activar(&conexion, &perfil);
    assert!(
        perfiles
            .adoptar_cuentas_default(&[cuenta_a.id.clone()])
            .is_err()
    );
}

#[test]
fn no_adopta_una_cuenta_si_su_categoria_se_comparte_con_otra_cuenta_legada() {
    let (uri, conexion) = base_de_pruebas();
    let cuentas = RepositorioCuentasSqlite::new(abrir_compartida(&uri));
    let categorias = RepositorioCategoriasSqlite::new(abrir_compartida(&uri));
    let movimientos = RepositorioMovimientosSqlite::new(abrir_compartida(&uri));

    let cuenta_a = crear_cuenta(&cuentas, "Cuenta A");
    let cuenta_b = crear_cuenta(&cuentas, "Cuenta B");
    let compartida = crear_categoria(&categorias, "Compartida");
    crear_movimiento(&movimientos, &cuenta_a.id, &compartida);
    crear_movimiento(&movimientos, &cuenta_b.id, &compartida);

    let perfiles = RepositorioPerfilesSqlite::new(abrir_compartida(&uri));
    let _perfil = perfiles.activar_usuario("auth-ana").unwrap();

    let error = perfiles
        .adoptar_cuentas_default(&[cuenta_a.id.clone()])
        .unwrap_err();
    assert!(error.contains("se comparte"));
    assert_eq!(
        propietario(&conexion, "cuenta_propietario", "cuenta_id", &cuenta_a.id),
        bd::PERFIL_LEGADO_ID
    );
    assert!(perfiles.hay_cuentas_default_pendientes().unwrap());
}

#[test]
fn omitir_cuentas_default_las_sigue_listando_para_el_boton_manual() {
    let (uri, conexion) = base_de_pruebas();
    let cuentas = RepositorioCuentasSqlite::new(abrir_compartida(&uri));
    let cuenta = crear_cuenta(&cuentas, "Cuenta A");

    let perfiles = RepositorioPerfilesSqlite::new(abrir_compartida(&uri));
    let _perfil = perfiles.activar_usuario("auth-ana").unwrap();
    assert!(perfiles.hay_cuentas_default_pendientes().unwrap());

    perfiles.omitir_cuentas_default().unwrap();

    assert!(!perfiles.hay_cuentas_default_pendientes().unwrap());
    let listadas = perfiles.listar_cuentas_default().unwrap();
    assert_eq!(listadas.len(), 1);
    assert_eq!(listadas[0].id, cuenta.id);
    let _ = conexion;
}

#[test]
fn adoptar_una_cuenta_resuelve_el_conflicto_de_seleccion_de_grupo() {
    let (uri, conexion) = base_de_pruebas();
    let cuentas = RepositorioCuentasSqlite::new(abrir_compartida(&uri));
    let cuenta_legado = crear_cuenta(&cuentas, "Cuenta legado");

    let perfiles = RepositorioPerfilesSqlite::new(abrir_compartida(&uri));
    let perfil = perfiles.activar_usuario("auth-ana").unwrap();
    let cuenta_perfil = crear_cuenta(&cuentas, "Cuenta del perfil");

    let insertar = |grupo: &str, perfil: &str, cuenta: &str| {
        conexion
            .execute(
                "INSERT INTO cuenta_por_grupo
                 (perfil_id, grupo_id, cuenta_id, moneda, actualizada_en)
                 VALUES (?1, ?2, ?3, 'VES', '2026-12-01T00:00:00Z')",
                params![perfil, grupo, cuenta],
            )
            .unwrap();
    };
    insertar("g1", bd::PERFIL_LEGADO_ID, &cuenta_legado.id);
    insertar("g2", bd::PERFIL_LEGADO_ID, &cuenta_legado.id);
    insertar("g1", &perfil, &cuenta_perfil.id);

    perfiles
        .adoptar_cuentas_default(&[cuenta_legado.id.clone()])
        .unwrap();

    let mut consulta = conexion
        .prepare(
            "SELECT perfil_id, grupo_id, cuenta_id
             FROM cuenta_por_grupo
             ORDER BY grupo_id",
        )
        .unwrap();
    let filas: Vec<(String, String, String)> = consulta
        .query_map([], |fila| Ok((fila.get(0)?, fila.get(1)?, fila.get(2)?)))
        .unwrap()
        .map(|fila| fila.unwrap())
        .collect();
    assert_eq!(
        filas,
        vec![
            (perfil.clone(), "g1".to_string(), cuenta_perfil.id.clone()),
            (perfil, "g2".to_string(), cuenta_legado.id.clone()),
        ]
    );
}

#[test]
fn adopcion_transfiere_preferencias_de_categoria_solo_para_categorias_adoptadas() {
    let (uri, conexion) = base_de_pruebas();
    let cuentas = RepositorioCuentasSqlite::new(abrir_compartida(&uri));
    let categorias = RepositorioCategoriasSqlite::new(abrir_compartida(&uri));
    let movimientos = RepositorioMovimientosSqlite::new(abrir_compartida(&uri));
    let cuenta = crear_cuenta(&cuentas, "Cuenta legado");
    let categoria_adoptada = crear_categoria(&categorias, "Categoría adoptada");
    let categoria_no_adoptada = crear_categoria(&categorias, "Categoría conservada");
    crear_movimiento(&movimientos, &cuenta.id, &categoria_adoptada);

    let perfiles = RepositorioPerfilesSqlite::new(abrir_compartida(&uri));
    let perfil = perfiles.activar_usuario("auth-ana").unwrap();
    let categoria_del_perfil = crear_categoria(&categorias, "Categoría de Ana");

    let insertar = |perfil_id: &str, grupo_id: &str, categoria_id: &str| {
        conexion
            .execute(
                "INSERT INTO categoria_por_grupo
                 (perfil_id, grupo_id, categoria_id, actualizada_en)
                 VALUES (?1, ?2, ?3, '2026-12-01T00:00:00Z')",
                params![perfil_id, grupo_id, categoria_id],
            )
            .unwrap();
    };
    insertar(bd::PERFIL_LEGADO_ID, "grupo-adoptado", &categoria_adoptada);
    insertar(bd::PERFIL_LEGADO_ID, "grupo-conflicto", &categoria_adoptada);
    insertar(
        bd::PERFIL_LEGADO_ID,
        "grupo-conservado",
        &categoria_no_adoptada,
    );
    insertar(&perfil, "grupo-conflicto", &categoria_del_perfil);

    perfiles.adoptar_cuentas_default(&[cuenta.id]).unwrap();

    let preferencias: Vec<(String, String, String)> = {
        let mut consulta = conexion
            .prepare(
                "SELECT perfil_id, grupo_id, categoria_id
                 FROM categoria_por_grupo
                 ORDER BY perfil_id, grupo_id",
            )
            .unwrap();
        consulta
            .query_map([], |fila| Ok((fila.get(0)?, fila.get(1)?, fila.get(2)?)))
            .unwrap()
            .map(|fila| fila.unwrap())
            .collect()
    };
    assert_eq!(
        preferencias,
        vec![
            (
                perfil.clone(),
                "grupo-adoptado".to_string(),
                categoria_adoptada,
            ),
            (perfil, "grupo-conflicto".to_string(), categoria_del_perfil,),
            (
                bd::PERFIL_LEGADO_ID.to_string(),
                "grupo-conservado".to_string(),
                categoria_no_adoptada,
            ),
        ]
    );
}

#[test]
fn adopcion_es_atomica_si_una_de_las_cuentas_no_es_default() {
    let (uri, conexion) = base_de_pruebas();
    let cuentas = RepositorioCuentasSqlite::new(abrir_compartida(&uri));
    let cuenta_default = crear_cuenta(&cuentas, "Cuenta default");

    let perfiles = RepositorioPerfilesSqlite::new(abrir_compartida(&uri));
    let perfil_b = perfiles.activar_usuario("auth-b").unwrap();
    let cuenta_b = crear_cuenta(&cuentas, "Cuenta de B");
    let perfil_a = perfiles.activar_usuario("auth-a").unwrap();

    let error = perfiles
        .adoptar_cuentas_default(&[cuenta_default.id.clone(), cuenta_b.id.clone()])
        .unwrap_err();
    assert!(error.contains("otro perfil"));

    let propietario_default: Option<String> = conexion
        .query_row(
            "SELECT perfil_id FROM cuenta_propietario WHERE cuenta_id = ?1",
            [&cuenta_default.id],
            |fila| fila.get(0),
        )
        .optional()
        .unwrap();
    assert_eq!(propietario_default.as_deref(), Some(bd::PERFIL_LEGADO_ID));
    assert_eq!(
        propietario(&conexion, "cuenta_propietario", "cuenta_id", &cuenta_b.id),
        perfil_b
    );
    assert_eq!(perfiles.obtener_perfil_activo().unwrap(), Some(perfil_a));
    assert_eq!(
        perfiles.listar_cuentas_default().unwrap()[0].id,
        cuenta_default.id
    );
}

#[test]
fn adopcion_mueve_eventos_y_perfiles_de_proyeccion_sin_reconstruir() {
    let (uri, conexion) = base_de_pruebas();
    let cuentas = RepositorioCuentasSqlite::new(abrir_compartida(&uri));
    let categorias = RepositorioCategoriasSqlite::new(abrir_compartida(&uri));
    let movimientos = RepositorioMovimientosSqlite::new(abrir_compartida(&uri));
    let presupuestos = RepositorioPresupuestosSqlite::new(abrir_compartida(&uri));

    let cuenta = crear_cuenta(&cuentas, "Cuenta antes");
    let categoria = crear_categoria(&categorias, "Categoría adoptada");
    let movimiento = crear_movimiento(&movimientos, &cuenta.id, &categoria);

    bd::insertar_evento(
        &conexion,
        "CuentaRenombrada",
        &serde_json::json!({"id": cuenta.id, "nombre": "Cuenta renombrada"}),
        &infraestructura::RelojSistema,
    )
    .unwrap();
    bd::insertar_evento(
        &conexion,
        "CuentaArchivada",
        &serde_json::json!({"id": cuenta.id}),
        &infraestructura::RelojSistema,
    )
    .unwrap();
    bd::insertar_evento(
        &conexion,
        "GastoDeGrupoAplicado",
        &serde_json::json!({
            "id_evento": "evento-grupo-1",
            "movimiento_id": movimiento,
            "grupo_id": "grupo-1",
            "gasto_id": "gasto-1"
        }),
        &infraestructura::RelojSistema,
    )
    .unwrap();
    conexion
        .execute(
            "INSERT INTO eventos_grupo_aplicados (id_evento, movimiento_id, aplicado_en)
             VALUES (?1, ?2, '2026-12-01T00:00:00Z')",
            params!["evento-grupo-1", movimiento],
        )
        .unwrap();

    let presupuesto = presupuestos
        .definir(
            &DefinirPresupuestoRequest {
                categoria_id: categoria.clone(),
                limite: 100_000_000,
                umbral_porcentaje: 80,
                mes: "2026-12".to_string(),
            },
            "VES",
        )
        .unwrap();
    presupuestos
        .eliminar(
            &EliminarPresupuestoRequest {
                presupuesto_id: presupuesto.id,
            },
            "2026-12",
        )
        .unwrap();

    conexion
        .execute(
            "UPDATE cuenta SET nombre = 'Cuenta renombrada', activa = 0 WHERE id = ?1",
            [&cuenta.id],
        )
        .unwrap();

    // Simula un movimiento importado cuyo evento precede al de creación de
    // la cuenta. Adoptar no debe reconstruir las proyecciones desde ese orden.
    let movimiento_importado = Uuid::new_v4().to_string();
    let evento_importado = Uuid::new_v4().to_string();
    bd::insertar_evento_con_id(
        &conexion,
        &evento_importado,
        "MovimientoRegistrado",
        "2000-01-01T00:00:00Z",
        "dispositivo-importado",
        &serde_json::json!({
            "id": movimiento_importado,
            "cuenta_id": cuenta.id,
            "tipo": "Gasto",
            "monto": "0.01",
            "fecha": "2000-01-01",
            "categoria_id": "00000000-0000-0000-0000-000000000001",
            "nota": null
        }),
    )
    .unwrap();
    conexion
        .execute(
            "INSERT INTO movimiento
             (id, cuenta_id, tipo, monto, fecha, categoria_id, nota)
             VALUES (?1, ?2, 'Gasto', 1000000, '2000-01-01',
                     '00000000-0000-0000-0000-000000000001', NULL)",
            params![movimiento_importado, cuenta.id],
        )
        .unwrap();
    conexion
        .execute(
            "UPDATE cuenta SET saldo = saldo - 1000000 WHERE id = ?1",
            [&cuenta.id],
        )
        .unwrap();

    let perfiles = RepositorioPerfilesSqlite::new(abrir_compartida(&uri));
    let perfil = perfiles.activar_usuario("auth-ana").unwrap();
    perfiles
        .adoptar_cuentas_default(&[cuenta.id.clone()])
        .unwrap();

    for tipo in [
        "CuentaCreada",
        "CuentaRenombrada",
        "CuentaArchivada",
        "MovimientoRegistrado",
        "GastoDeGrupoAplicado",
        "CategoriaCreada",
        "PresupuestoDefinido",
        "PresupuestoEliminado",
    ] {
        let perfil_evento: String = conexion
            .query_row(
                "SELECT ep.perfil_id
                 FROM eventos e
                 JOIN evento_perfil ep ON ep.evento_id = e.id
                 WHERE e.tipo = ?1
                 ORDER BY e.seq DESC LIMIT 1",
                [tipo],
                |fila| fila.get(0),
            )
            .unwrap();
        assert_eq!(perfil_evento, perfil, "el evento {tipo} debe adoptarse");
    }

    let cuenta_reconstruida = cuentas.obtener_cuenta_por_id(&cuenta.id).unwrap();
    assert_eq!(cuenta_reconstruida.nombre, "Cuenta renombrada");
    assert!(!cuenta_reconstruida.activa);
    assert!(presupuestos.obtener_para_mes("2026-12").unwrap().is_empty());
    let presupuestos_movidos: i64 = conexion
        .query_row(
            "SELECT COUNT(*) FROM presupuesto_evento
             WHERE categoria_id = ?1 AND perfil_id = ?2",
            params![categoria, perfil],
            |fila| fila.get(0),
        )
        .unwrap();
    assert_eq!(presupuestos_movidos, 2);

    let aplicados: i64 = conexion
        .query_row(
            "SELECT COUNT(*) FROM eventos_grupo_aplicados
             WHERE id_evento = 'evento-grupo-1'",
            [],
            |fila| fila.get(0),
        )
        .unwrap();
    assert_eq!(aplicados, 1);
}

#[test]
fn las_cuentas_adoptadas_quedan_aisladas_entre_perfiles() {
    let (uri, conexion) = base_de_pruebas();
    let cuentas = RepositorioCuentasSqlite::new(abrir_compartida(&uri));
    let cuenta_default = crear_cuenta(&cuentas, "Cuenta default");
    let perfiles = RepositorioPerfilesSqlite::new(abrir_compartida(&uri));

    let perfil_a = perfiles.activar_usuario("auth-a").unwrap();
    perfiles
        .adoptar_cuentas_default(&[cuenta_default.id.clone()])
        .unwrap();
    let perfil_b = perfiles.activar_usuario("auth-b").unwrap();
    let cuenta_b = crear_cuenta(&cuentas, "Cuenta B");

    activar(&conexion, &perfil_a);
    let cuentas_a = cuentas.obtener_cuentas().unwrap();
    assert_eq!(cuentas_a.len(), 1);
    assert_eq!(cuentas_a[0].id, cuenta_default.id);

    activar(&conexion, &perfil_b);
    let cuentas_b = cuentas.obtener_cuentas().unwrap();
    assert_eq!(cuentas_b.len(), 1);
    assert_eq!(cuentas_b[0].id, cuenta_b.id);
}
