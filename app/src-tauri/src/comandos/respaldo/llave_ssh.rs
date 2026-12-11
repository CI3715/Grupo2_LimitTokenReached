//! Frase de la llave SSH del respaldo Git por perfil.
//!
//! En escritorio se guarda en el almacén seguro del sistema. En Android, donde
//! no hay `keyring`, se usa un archivo privado de la aplicación con permisos
//! restringidos, igual que la sesión local.

#[cfg(target_os = "android")]
use std::path::PathBuf;
use tauri::AppHandle;
#[cfg(target_os = "android")]
use tauri::Manager;

const SERVICIO_KEYRING: &str = "cuentas-claras";

fn cuenta(perfil_id: &str) -> String {
    format!("respaldo-git-{perfil_id}")
}

#[cfg(not(target_os = "android"))]
pub fn guardar_frase(app: &AppHandle, perfil_id: &str, frase: &str) -> Result<(), String> {
    let _ = app;
    let entrada = clave(perfil_id)?;
    entrada
        .set_password(frase)
        .map_err(|_| "No se pudo guardar la frase de la llave SSH.".to_string())
}

#[cfg(not(target_os = "android"))]
pub fn leer_frase(app: &AppHandle, perfil_id: &str) -> Result<Option<String>, String> {
    let _ = app;
    let entrada = clave(perfil_id)?;
    match entrada.get_password() {
        Ok(frase) => Ok(Some(frase)),
        Err(keyring::Error::NoEntry) => Ok(None),
        Err(_) => Err("No se pudo leer la frase de la llave SSH.".to_string()),
    }
}

#[cfg(not(target_os = "android"))]
pub fn borrar_frase(app: &AppHandle, perfil_id: &str) -> Result<(), String> {
    let _ = app;
    let entrada = clave(perfil_id)?;
    match entrada.delete_credential() {
        Ok(()) | Err(keyring::Error::NoEntry) => Ok(()),
        Err(_) => Err("No se pudo borrar la frase de la llave SSH.".to_string()),
    }
}

#[cfg(not(target_os = "android"))]
fn clave(perfil_id: &str) -> Result<keyring::Entry, String> {
    keyring::Entry::new(SERVICIO_KEYRING, &cuenta(perfil_id))
        .map_err(|_| "No se pudo acceder al almacén seguro del sistema.".to_string())
}

#[cfg(target_os = "android")]
pub fn guardar_frase(app: &AppHandle, perfil_id: &str, frase: &str) -> Result<(), String> {
    use std::os::unix::fs::PermissionsExt;

    let ruta = ruta_frase(app, perfil_id)?;
    let directorio = ruta
        .parent()
        .ok_or_else(|| "No se pudo determinar la carpeta privada de la aplicación.".to_string())?;
    std::fs::create_dir_all(directorio)
        .map_err(|_| "No se pudo crear el almacén local de la frase SSH.".to_string())?;
    std::fs::write(&ruta, frase)
        .map_err(|_| "No se pudo guardar la frase de la llave SSH.".to_string())?;
    std::fs::set_permissions(&ruta, std::fs::Permissions::from_mode(0o600))
        .map_err(|_| "No se pudieron proteger los permisos de la frase SSH.".to_string())
}

#[cfg(target_os = "android")]
pub fn leer_frase(app: &AppHandle, perfil_id: &str) -> Result<Option<String>, String> {
    match std::fs::read_to_string(ruta_frase(app, perfil_id)?) {
        Ok(frase) => Ok(Some(frase)),
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => Ok(None),
        Err(_) => Err("No se pudo leer la frase de la llave SSH.".to_string()),
    }
}

#[cfg(target_os = "android")]
pub fn borrar_frase(app: &AppHandle, perfil_id: &str) -> Result<(), String> {
    match std::fs::remove_file(ruta_frase(app, perfil_id)?) {
        Ok(()) => Ok(()),
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => Ok(()),
        Err(_) => Err("No se pudo borrar la frase de la llave SSH.".to_string()),
    }
}

#[cfg(target_os = "android")]
fn ruta_frase(app: &AppHandle, perfil_id: &str) -> Result<PathBuf, String> {
    app.path()
        .app_config_dir()
        .map(|directorio| directorio.join(format!("respaldo-git-{perfil_id}.pass")))
        .map_err(|_| "No se pudo obtener la carpeta privada de la aplicación.".to_string())
}
