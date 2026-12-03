use aplicacion::puertos::RepositorioPreferencias;
use infraestructura::{RepositorioPerfilesSqlite, RepositorioPreferenciasSqlite, UsuarioHttp, bd};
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

/// Base en memoria exclusiva de cada prueba: todas las conexiones del mismo
/// test comparten la misma base, pero no se mezclan con otras pruebas. En la
/// aplicación real hay una sola `libro.db` y los perfiles son filas, no bases.
fn base_de_pruebas() -> (String, Connection) {
    let uri = format!(
        "file:credenciales-{}?mode=memory&cache=shared",
        Uuid::new_v4()
    );
    let mut conexion = abrir_compartida(&uri);
    bd::migrar(&mut conexion).unwrap();
    (uri, conexion)
}

fn usuario_demo() -> UsuarioHttp {
    UsuarioHttp {
        id: "auth-ana".to_string(),
        nombre_usuario: "ana".to_string(),
        nombre_visible: "Ana".to_string(),
        correo: "ana@example.com".to_string(),
        fecha_alta: "2026-12-01T00:00:00Z".to_string(),
    }
}

#[test]
fn guarda_un_hash_argon2id_y_permite_iniciar_sesion_sin_conexion() {
    let (uri, conexion) = base_de_pruebas();
    let perfiles = RepositorioPerfilesSqlite::new(abrir_compartida(&uri));
    let usuario = usuario_demo();

    let perfil_id = perfiles
        .guardar_sesion(&usuario, "Clave-segura-123")
        .unwrap();

    assert_eq!(
        perfiles.obtener_perfil_activo().unwrap(),
        Some(perfil_id.clone())
    );
    let hash: String = conexion
        .query_row(
            "SELECT hash_contrasena FROM perfiles_locales WHERE id = ?1",
            [&perfil_id],
            |fila| fila.get(0),
        )
        .unwrap();
    assert!(hash.starts_with("$argon2id$"));
    assert!(!hash.contains("Clave-segura-123"));

    perfiles.cerrar_sesion_local().unwrap();
    assert_eq!(
        perfiles.obtener_perfil_activo().unwrap().as_deref(),
        Some(bd::PERFIL_LEGADO_ID)
    );
    assert!(perfiles.perfil_local_autenticado().unwrap().is_none());

    let recuperado = perfiles
        .autenticar_local("ANA@example.com", "Clave-segura-123")
        .unwrap();
    assert_eq!(recuperado.id, usuario.id);
    assert_eq!(recuperado.correo, usuario.correo);
    assert_eq!(recuperado.nombre_usuario, usuario.nombre_usuario);
    assert_eq!(recuperado.nombre_visible, usuario.nombre_visible);
    assert_eq!(recuperado.fecha_alta, usuario.fecha_alta);
    assert_eq!(
        perfiles.perfil_local_autenticado().unwrap().map(|u| u.id),
        Some("auth-ana".to_string())
    );

    perfiles.cerrar_sesion_local().unwrap();
    assert!(
        perfiles
            .autenticar_local("ana@example.com", "clave-incorrecta")
            .is_err()
    );
}

#[test]
fn sin_un_login_online_previo_no_hay_credenciales_locales() {
    let (uri, _conexion) = base_de_pruebas();
    let perfiles = RepositorioPerfilesSqlite::new(abrir_compartida(&uri));

    assert!(
        perfiles
            .autenticar_local("nadie@example.com", "cualquiera")
            .is_err()
    );
    assert!(perfiles.perfil_local_autenticado().unwrap().is_none());
}

#[test]
fn por_defecto_el_reinicio_vuelve_al_perfil_default_sin_sesion() {
    let (uri, _conexion) = base_de_pruebas();
    let perfiles = RepositorioPerfilesSqlite::new(abrir_compartida(&uri));
    let preferencias = RepositorioPreferenciasSqlite::new(abrir_compartida(&uri));

    assert!(!preferencias.obtener_persistir_sesion().unwrap());
    perfiles
        .guardar_sesion(&usuario_demo(), "Clave-segura-123")
        .unwrap();

    assert!(!perfiles.preparar_inicio().unwrap());
    assert_eq!(
        perfiles.obtener_perfil_activo().unwrap().as_deref(),
        Some(bd::PERFIL_LEGADO_ID)
    );
    assert!(perfiles.perfil_local_autenticado().unwrap().is_none());
}

#[test]
fn si_se_pide_persistir_la_sesion_se_conserva_al_reiniciar() {
    let (uri, _conexion) = base_de_pruebas();
    let perfiles = RepositorioPerfilesSqlite::new(abrir_compartida(&uri));
    let preferencias = RepositorioPreferenciasSqlite::new(abrir_compartida(&uri));

    preferencias.guardar_persistir_sesion(true).unwrap();
    let perfil_id = perfiles
        .guardar_sesion(&usuario_demo(), "Clave-segura-123")
        .unwrap();

    assert!(perfiles.preparar_inicio().unwrap());
    assert_eq!(perfiles.obtener_perfil_activo().unwrap(), Some(perfil_id));
    assert_eq!(
        perfiles
            .perfil_local_autenticado()
            .unwrap()
            .map(|u| u.correo),
        Some("ana@example.com".to_string())
    );
}
