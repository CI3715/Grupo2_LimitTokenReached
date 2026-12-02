use aplicacion::puertos::RepositorioPreferencias;
use infraestructura::{RepositorioPreferenciasSqlite, bd};
use uuid::Uuid;

#[test]
fn conserva_la_moneda_base_al_reabrir_la_base_de_datos() {
    let ruta =
        std::env::temp_dir().join(format!("cuentas-claras-preferencias-{}.db", Uuid::new_v4()));

    let repo = RepositorioPreferenciasSqlite::new(bd::abrir(&ruta).unwrap());
    assert_eq!(repo.obtener_moneda_base().unwrap(), "USD");
    repo.guardar_moneda_base("GBP").unwrap();
    drop(repo);

    let repo = RepositorioPreferenciasSqlite::new(bd::abrir(&ruta).unwrap());
    assert_eq!(repo.obtener_moneda_base().unwrap(), "GBP");
    drop(repo);

    std::fs::remove_file(&ruta).unwrap();
    for extension in ["-wal", "-shm"] {
        let mut sidecar = ruta.as_os_str().to_os_string();
        sidecar.push(extension);
        let sidecar = std::path::PathBuf::from(sidecar);
        if sidecar.exists() {
            std::fs::remove_file(sidecar).unwrap();
        }
    }
}

#[test]
fn persistir_sesion_es_falso_por_defecto_y_se_guarda_en_meta() {
    let ruta = std::env::temp_dir().join(format!("cuentas-claras-sesion-{}.db", Uuid::new_v4()));

    let repo = RepositorioPreferenciasSqlite::new(bd::abrir(&ruta).unwrap());
    assert!(!repo.obtener_persistir_sesion().unwrap());

    repo.guardar_persistir_sesion(true).unwrap();
    drop(repo);

    let repo = RepositorioPreferenciasSqlite::new(bd::abrir(&ruta).unwrap());
    assert!(repo.obtener_persistir_sesion().unwrap());
    repo.guardar_persistir_sesion(false).unwrap();
    assert!(!repo.obtener_persistir_sesion().unwrap());
    drop(repo);

    std::fs::remove_file(&ruta).unwrap();
    for extension in ["-wal", "-shm"] {
        let mut sidecar = ruta.as_os_str().to_os_string();
        sidecar.push(extension);
        let sidecar = std::path::PathBuf::from(sidecar);
        if sidecar.exists() {
            std::fs::remove_file(sidecar).unwrap();
        }
    }
}
