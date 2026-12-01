use super::sesion::{borrar_token, guardar_token, leer_token};
use aplicacion::puertos::RepositorioSincronizacion;
use infraestructura::{
    ClienteAutenticacionHttp, InicioSesionHttp, RegistroUsuarioHttp, RepositorioPerfilesSqlite,
    UsuarioHttp,
};
use tauri::{AppHandle, State};

fn cliente_auth() -> ClienteAutenticacionHttp {
    let url = option_env!("SERVER_HOST_IP").unwrap_or("http://localhost:8000");
    ClienteAutenticacionHttp::new(url)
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
    repo_perfiles: State<'_, RepositorioPerfilesSqlite>,
    correo: String,
    contrasena: String,
) -> Result<UsuarioHttp, String> {
    let cliente = cliente_auth();
    let sesion = cliente
        .iniciar_sesion(&InicioSesionHttp { correo, contrasena })
        .await
        .map_err(|error| error.mensaje_ui())?;

    guardar_token(&app, &sesion.token)?;
    match cliente.obtener_perfil(&sesion.token).await {
        Ok(usuario) => {
            if let Err(error) = repo_perfiles.activar_usuario(&usuario.id) {
                borrar_token(&app)?;
                return Err(error);
            }
            repo_sincronizacion
                .inner()
                .as_ref()
                .guardar_sesion_vencida(false)?;
            Ok(usuario)
        }
        Err(error) if error.status().is_some_and(|s| s.as_u16() == 401) => {
            borrar_token(&app)?;
            Err("La sesión no pudo validarse. Inicia sesión de nuevo.".to_string())
        }
        Err(error) => {
            borrar_token(&app)?;
            Err(error.mensaje_ui())
        }
    }
}

#[tauri::command]
pub async fn obtener_perfil(
    app: AppHandle,
    repo_perfiles: State<'_, RepositorioPerfilesSqlite>,
) -> Result<UsuarioHttp, String> {
    let Some(token) = leer_token(&app)? else {
        return Err("No hay una sesión iniciada.".to_string());
    };

    match cliente_auth().obtener_perfil(&token).await {
        Ok(usuario) => {
            if let Err(error) = repo_perfiles.activar_usuario(&usuario.id) {
                return Err(error);
            }
            Ok(usuario)
        }
        Err(error) if error.status().is_some_and(|s| s.as_u16() == 401) => {
            borrar_token(&app)?;
            Err("Tu sesión venció, inicia sesión de nuevo.".to_string())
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
) -> Result<(), String> {
    borrar_token(&app)
}
