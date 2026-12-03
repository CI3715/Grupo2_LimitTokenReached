use super::sesion::{borrar_token, guardar_token, leer_token};
use aplicacion::puertos::{RepositorioPreferencias, RepositorioSincronizacion};
use contrato::cuenta::CuentaDTO;
use infraestructura::{
    ClienteAutenticacionHttp, InicioSesionHttp, RegistroUsuarioHttp, RepositorioPerfilesSqlite,
    UsuarioHttp,
};
use tauri::{AppHandle, State};

fn cliente_auth() -> ClienteAutenticacionHttp {
    let url = option_env!("SERVER_HOST_IP").unwrap_or("http://localhost:8000");
    ClienteAutenticacionHttp::new(url)
}

fn es_error_de_red(status: Option<u16>) -> bool {
    status.is_none()
}

fn debe_usar_fallback_local(status: Option<u16>, permitir_fallback: bool) -> bool {
    permitir_fallback && es_error_de_red(status)
}

fn iniciar_sesion_local(
    repo_perfiles: &RepositorioPerfilesSqlite,
    repo_preferencias: &dyn RepositorioPreferencias,
    correo: &str,
    contrasena: &str,
    persistir_sesion: bool,
) -> Result<UsuarioHttp, String> {
    let usuario = repo_perfiles.autenticar_local(correo, contrasena)?;
    repo_preferencias.guardar_persistir_sesion(persistir_sesion)?;
    Ok(usuario)
}

async fn iniciar_sesion_con_servidor(
    app: &AppHandle,
    repo_sincronizacion: &dyn RepositorioSincronizacion,
    repo_preferencias: &dyn RepositorioPreferencias,
    repo_perfiles: &RepositorioPerfilesSqlite,
    correo: &str,
    contrasena: &str,
    persistir_sesion: bool,
    permitir_fallback_local: bool,
) -> Result<UsuarioHttp, String> {
    let cliente = cliente_auth();
    let sesion = match cliente
        .iniciar_sesion(&InicioSesionHttp {
            correo: correo.to_string(),
            contrasena: contrasena.to_string(),
        })
        .await
    {
        Ok(sesion) => sesion,
        Err(error)
            if debe_usar_fallback_local(
                error.status().map(|status| status.as_u16()),
                permitir_fallback_local,
            ) =>
        {
            borrar_token(app)?;
            return iniciar_sesion_local(
                repo_perfiles,
                repo_preferencias,
                correo,
                contrasena,
                persistir_sesion,
            );
        }
        Err(error) => return Err(error.mensaje_ui()),
    };

    guardar_token(app, &sesion.token)?;
    match cliente.obtener_perfil(&sesion.token).await {
        Ok(usuario) => {
            if let Err(error) = repo_perfiles.guardar_sesion(&usuario, contrasena) {
                borrar_token(app)?;
                return Err(error);
            }
            repo_preferencias.guardar_persistir_sesion(persistir_sesion)?;
            repo_sincronizacion.guardar_sesion_vencida(false)?;
            Ok(usuario)
        }
        Err(error)
            if debe_usar_fallback_local(
                error.status().map(|status| status.as_u16()),
                permitir_fallback_local,
            ) =>
        {
            borrar_token(app)?;
            iniciar_sesion_local(
                repo_perfiles,
                repo_preferencias,
                correo,
                contrasena,
                persistir_sesion,
            )
        }
        Err(error) if error.status().is_some_and(|status| status.as_u16() == 401) => {
            borrar_token(app)?;
            Err("La sesión no pudo validarse. Inicia sesión de nuevo.".to_string())
        }
        Err(error) => {
            borrar_token(app)?;
            Err(error.mensaje_ui())
        }
    }
}

#[tauri::command(rename_all = "snake_case")]
pub async fn registrar_usuario(
    nombre_usuario: String,
    nombre_visible: String,
    correo: String,
    contrasena: String,
) -> Result<UsuarioHttp, String> {
    let cliente = cliente_auth();
    cliente
        .registrar_usuario(&RegistroUsuarioHttp {
            nombre_usuario,
            nombre_visible,
            correo,
            contrasena,
        })
        .await
        .map_err(|error| error.mensaje_ui())
}

#[tauri::command(rename_all = "snake_case")]
pub async fn iniciar_sesion(
    app: AppHandle,
    repo_sincronizacion: State<'_, Box<dyn RepositorioSincronizacion>>,
    repo_preferencias: State<'_, Box<dyn RepositorioPreferencias>>,
    repo_perfiles: State<'_, RepositorioPerfilesSqlite>,
    correo: String,
    contrasena: String,
    persistir_sesion: bool,
) -> Result<UsuarioHttp, String> {
    iniciar_sesion_con_servidor(
        &app,
        repo_sincronizacion.inner().as_ref(),
        repo_preferencias.inner().as_ref(),
        repo_perfiles.inner(),
        &correo,
        &contrasena,
        persistir_sesion,
        true,
    )
    .await
}

#[tauri::command(rename_all = "snake_case")]
pub async fn iniciar_sesion_online(
    app: AppHandle,
    repo_sincronizacion: State<'_, Box<dyn RepositorioSincronizacion>>,
    repo_preferencias: State<'_, Box<dyn RepositorioPreferencias>>,
    repo_perfiles: State<'_, RepositorioPerfilesSqlite>,
    correo: String,
    contrasena: String,
) -> Result<UsuarioHttp, String> {
    let persistir_sesion = repo_preferencias
        .inner()
        .as_ref()
        .obtener_persistir_sesion()?;

    iniciar_sesion_con_servidor(
        &app,
        repo_sincronizacion.inner().as_ref(),
        repo_preferencias.inner().as_ref(),
        repo_perfiles.inner(),
        &correo,
        &contrasena,
        persistir_sesion,
        false,
    )
    .await
}

#[tauri::command]
pub async fn obtener_perfil(
    app: AppHandle,
    repo_perfiles: State<'_, RepositorioPerfilesSqlite>,
) -> Result<UsuarioHttp, String> {
    let Some(token) = leer_token(&app)? else {
        return repo_perfiles
            .perfil_local_autenticado()?
            .ok_or_else(|| "No hay una sesión iniciada.".to_string());
    };

    match cliente_auth().obtener_perfil(&token).await {
        Ok(usuario) => {
            repo_perfiles.sincronizar_perfil(&usuario)?;
            Ok(usuario)
        }
        Err(error) if error.status().is_some_and(|s| s.as_u16() == 401) => {
            borrar_token(&app)?;
            repo_perfiles.cerrar_sesion_local()?;
            Err("Tu sesión venció, inicia sesión de nuevo.".to_string())
        }
        Err(error) if es_error_de_red(error.status().map(|status| status.as_u16())) => {
            repo_perfiles
                .perfil_local_autenticado()?
                .ok_or_else(|| error.mensaje_ui())
        }
        Err(error) => Err(error.mensaje_ui()),
    }
}

#[tauri::command]
pub fn obtener_perfil_local(
    repo_perfiles: State<'_, RepositorioPerfilesSqlite>,
) -> Result<Option<String>, String> {
    repo_perfiles.obtener_perfil_activo()
}

#[tauri::command]
pub fn obtener_persistir_sesion(
    repo_preferencias: State<'_, Box<dyn RepositorioPreferencias>>,
) -> Result<bool, String> {
    repo_preferencias
        .inner()
        .as_ref()
        .obtener_persistir_sesion()
}

#[tauri::command(rename_all = "snake_case")]
pub fn guardar_persistir_sesion(
    persistir_sesion: bool,
    repo_preferencias: State<'_, Box<dyn RepositorioPreferencias>>,
) -> Result<(), String> {
    repo_preferencias
        .inner()
        .as_ref()
        .guardar_persistir_sesion(persistir_sesion)
}

#[tauri::command]
pub fn listar_cuentas_default(
    repo_perfiles: State<'_, RepositorioPerfilesSqlite>,
) -> Result<Vec<CuentaDTO>, String> {
    repo_perfiles.listar_cuentas_default()
}

#[tauri::command]
pub fn hay_cuentas_default_pendientes(
    repo_perfiles: State<'_, RepositorioPerfilesSqlite>,
) -> Result<bool, String> {
    repo_perfiles.hay_cuentas_default_pendientes()
}

#[tauri::command]
pub fn omitir_cuentas_default(
    repo_perfiles: State<'_, RepositorioPerfilesSqlite>,
) -> Result<(), String> {
    repo_perfiles.omitir_cuentas_default()
}

#[tauri::command(rename_all = "snake_case")]
pub fn adoptar_cuentas_default(
    cuenta_ids: Vec<String>,
    repo_perfiles: State<'_, RepositorioPerfilesSqlite>,
) -> Result<(), String> {
    repo_perfiles.adoptar_cuentas_default(&cuenta_ids)
}

#[tauri::command]
pub fn hay_datos_heredados_pendientes(
    repo_perfiles: State<'_, RepositorioPerfilesSqlite>,
) -> Result<bool, String> {
    repo_perfiles.hay_datos_heredados_pendientes()
}

#[tauri::command(rename_all = "snake_case")]
pub fn resolver_datos_heredados(
    asignar_al_perfil: bool,
    repo_perfiles: State<'_, RepositorioPerfilesSqlite>,
) -> Result<(), String> {
    repo_perfiles.resolver_datos_heredados(asignar_al_perfil)
}

#[tauri::command]
pub fn cerrar_sesion(
    app: AppHandle,
    repo_perfiles: State<'_, RepositorioPerfilesSqlite>,
) -> Result<(), String> {
    repo_perfiles.cerrar_sesion_local()?;
    borrar_token(&app)
}

#[cfg(test)]
mod tests {
    use super::debe_usar_fallback_local;

    #[test]
    fn el_fallback_local_solo_se_permite_en_el_login_normal() {
        assert!(debe_usar_fallback_local(None, true));
        assert!(!debe_usar_fallback_local(None, false));
        assert!(!debe_usar_fallback_local(Some(401), true));
        assert!(!debe_usar_fallback_local(Some(400), true));
    }
}
