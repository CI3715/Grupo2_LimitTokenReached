mod almacen_archivos;
pub mod comandos;

use almacen_archivos::AlmacenArchivosTauri;
use aplicacion::puertos::{
    AlmacenArchivos, CifradorRespaldo, ClienteSocial, Reloj, RepositorioCategorias,
    RepositorioColaGastos, RepositorioCuentas, RepositorioEventos, RepositorioMonedas,
    RepositorioMovimientos, RepositorioPatrimonio, RepositorioPreferencias,
    RepositorioPresupuestos, RepositorioSincronizacion, RepositorioTasas, SerializadorLibro,
};
use infraestructura::{
    CifradorRespaldoAesGcm, ClienteSocialHttp, RelojSistema, RepositorioCategoriasSqlite,
    RepositorioColaGastosSqlite, RepositorioCuentasSqlite, RepositorioEventosSqlite,
    RepositorioMonedasSqlite, RepositorioMovimientosSqlite, RepositorioPatrimonioSqlite,
    RepositorioPerfilesSqlite, RepositorioPreferenciasSqlite, RepositorioPresupuestosSqlite,
    RepositorioSincronizacionSqlite, RepositorioTasasSqlite, SerializadorLibroPlano, bd,
};
use tauri::Manager;

#[tauri::command]
fn finalizar_inicio(app: tauri::AppHandle) -> Result<(), String> {
    let ventana_principal = app
        .get_webview_window("main")
        .ok_or_else(|| "No se encontró la ventana principal.".to_string())?;
    ventana_principal
        .show()
        .map_err(|error| error.to_string())?;

    if let Some(pantalla_carga) = app.get_webview_window("splashscreen") {
        if let Err(error) = pantalla_carga.close() {
            log::warn!("No se pudo cerrar la pantalla de carga: {error}");
        }
    }

    Ok(())
}

fn preparar_sesion_al_inicio(
    repo_perfiles: &RepositorioPerfilesSqlite,
    borrar_token: impl FnOnce() -> Result<(), String>,
) -> Result<(), String> {
    if !repo_perfiles.preparar_inicio()? {
        if let Err(error) = borrar_token() {
            log::warn!("No se pudo borrar la sesión persistida al iniciar: {error}");
        }
    }
    Ok(())
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .setup(|app| {
            let dir = app.path().app_data_dir()?;
            std::fs::create_dir_all(&dir)?;

            let ruta_db = dir.join("libro.db");

            // Abrir la base de datos SQLite y ejecutar migraciones
            let conn_cuentas = bd::abrir(&ruta_db)?;
            let conn_monedas = bd::abrir(&ruta_db)?;
            let conn_movimientos = bd::abrir(&ruta_db)?;
            let conn_categorias = bd::abrir(&ruta_db)?;
            let conn_tasas = bd::abrir(&ruta_db)?;
            let conn_patrimonio = bd::abrir(&ruta_db)?;
            let conn_preferencias = bd::abrir(&ruta_db)?;
            let conn_presupuestos = bd::abrir(&ruta_db)?;
            let conn_sincronizacion = bd::abrir(&ruta_db)?;
            let conn_cola = bd::abrir(&ruta_db)?;
            let conn_perfiles = bd::abrir(&ruta_db)?;

            // Registrar repositorios
            let repo_cuentas_sqlite =
                RepositorioCuentasSqlite::nuevo_con_reloj(conn_cuentas, Box::new(RelojSistema));
            let state_cuentas: Box<dyn RepositorioCuentas> = Box::new(repo_cuentas_sqlite);
            app.manage(state_cuentas);

            let repo_monedas_sqlite =
                RepositorioMonedasSqlite::nuevo_con_reloj(conn_monedas, Box::new(RelojSistema));
            let state_monedas: Box<dyn RepositorioMonedas> = Box::new(repo_monedas_sqlite);
            app.manage(state_monedas);

            let repo_movimientos_sqlite = RepositorioMovimientosSqlite::nuevo_con_reloj(
                conn_movimientos,
                Box::new(RelojSistema),
            );

            let state_movimientos: Box<dyn RepositorioMovimientos> =
                Box::new(repo_movimientos_sqlite);

            app.manage(state_movimientos);

            let repo_categorias_sqlite = RepositorioCategoriasSqlite::nuevo_con_reloj(
                conn_categorias,
                Box::new(RelojSistema),
            );
            let state_categorias: Box<dyn RepositorioCategorias> = Box::new(repo_categorias_sqlite);

            app.manage(state_categorias);

            let state_tasas: Box<dyn RepositorioTasas> = Box::new(
                RepositorioTasasSqlite::nuevo_con_reloj(conn_tasas, Box::new(RelojSistema)),
            );
            app.manage(state_tasas);

            let state_patrimonio: Box<dyn RepositorioPatrimonio> =
                Box::new(RepositorioPatrimonioSqlite::new(conn_patrimonio));
            app.manage(state_patrimonio);

            let state_preferencias: Box<dyn RepositorioPreferencias> =
                Box::new(RepositorioPreferenciasSqlite::new(conn_preferencias));
            app.manage(state_preferencias);

            let state_presupuestos: Box<dyn RepositorioPresupuestos> =
                Box::new(RepositorioPresupuestosSqlite::nuevo_con_reloj(
                    conn_presupuestos,
                    Box::new(RelojSistema),
                ));
            app.manage(state_presupuestos);

            let state_sincronizacion: Box<dyn RepositorioSincronizacion> =
                Box::new(RepositorioSincronizacionSqlite::nuevo_con_reloj(
                    conn_sincronizacion,
                    Box::new(RelojSistema),
                ));
            app.manage(state_sincronizacion);

            let repo_perfiles =
                RepositorioPerfilesSqlite::nuevo_con_reloj(conn_perfiles, Box::new(RelojSistema));
            // Sin persistencia explícita, cada arranque vuelve al perfil
            // default y descarta la sesión guardada.
            preparar_sesion_al_inicio(&repo_perfiles, || {
                comandos::sesion::borrar_token(app.handle())
            })?;
            app.manage(repo_perfiles);

            let state_cola: Box<dyn RepositorioColaGastos> =
                Box::new(RepositorioColaGastosSqlite::new(conn_cola));
            app.manage(state_cola);

            let reloj: Box<dyn Reloj> = Box::new(RelojSistema);
            app.manage(reloj);

            // Entrega 8: libro de eventos, formato plano y cifrado de respaldos.
            let conn_eventos = bd::abrir(&ruta_db)?;
            let state_eventos: Box<dyn RepositorioEventos> =
                Box::new(RepositorioEventosSqlite::new(conn_eventos));
            app.manage(state_eventos);

            let state_serializador: Box<dyn SerializadorLibro> =
                Box::new(SerializadorLibroPlano::new());
            app.manage(state_serializador);

            let state_cifrador: Box<dyn CifradorRespaldo> = Box::new(CifradorRespaldoAesGcm::new());
            app.manage(state_cifrador);

            let state_almacen: Box<dyn AlmacenArchivos> =
                Box::new(AlmacenArchivosTauri::new(app.handle().clone()));
            app.manage(state_almacen);

            let url_servidor = option_env!("SERVER_HOST_IP").unwrap_or("http://localhost:8000");
            let cliente_social: Box<dyn ClienteSocial> =
                Box::new(ClienteSocialHttp::new(url_servidor));
            app.manage(cliente_social);

            // Iniciar sincronización automática al arrancar y cada 60 segundos
            comandos::sync::iniciar_sincronizacion_automatica(app.handle().clone());

            Ok(())
        })
        .plugin(tauri_plugin_log::Builder::new().build())
        .plugin(tauri_plugin_fs::init())
        .plugin(tauri_plugin_dialog::init())
        .invoke_handler(tauri::generate_handler![
            finalizar_inicio,
            comandos::ping::ping_servidor,
            comandos::autenticacion::registrar_usuario,
            comandos::autenticacion::iniciar_sesion,
            comandos::autenticacion::iniciar_sesion_online,
            comandos::autenticacion::obtener_perfil,
            comandos::autenticacion::obtener_perfil_local,
            comandos::autenticacion::obtener_persistir_sesion,
            comandos::autenticacion::guardar_persistir_sesion,
            comandos::autenticacion::listar_cuentas_default,
            comandos::autenticacion::hay_cuentas_default_pendientes,
            comandos::autenticacion::omitir_cuentas_default,
            comandos::autenticacion::adoptar_cuentas_default,
            comandos::autenticacion::hay_datos_heredados_pendientes,
            comandos::autenticacion::resolver_datos_heredados,
            comandos::autenticacion::cerrar_sesion,
            comandos::social::buscar_usuario,
            comandos::social::invitar_amistad,
            comandos::social::responder_invitacion_amistad,
            comandos::social::listar_amistades,
            comandos::social::eliminar_amistad,
            comandos::social::listar_grupos,
            comandos::social::crear_grupo,
            comandos::social::invitar_miembro_grupo,
            comandos::social::responder_invitacion_grupo,
            comandos::social::registrar_gasto,
            comandos::social::obtener_detalle_grupo,
            comandos::sync::sincronizar_grupos,
            comandos::sync::elegir_cuenta_grupo,
            comandos::sync::obtener_cuenta_grupo,
            comandos::sync::elegir_categoria_grupo,
            comandos::sync::obtener_categoria_grupo,
            comandos::sync::listar_partes_grupo_pendientes,
            comandos::sync::listar_cola_gastos_grupo,
            comandos::sync::estado_sincronizacion,
            comandos::cuentas::crear_cuenta,
            comandos::cuentas::listar_cuentas,
            comandos::cuentas::obtener_saldo_inicial_cuenta,
            comandos::moneda::listar_monedas,
            comandos::moneda::crear_moneda,
            comandos::movimientos::registrar_movimiento,
            comandos::movimientos::corregir_movimiento,
            comandos::movimientos::listar_historial_movimientos,
            comandos::movimientos::sugerir_categoria,
            comandos::tasas::registrar_tasa,
            comandos::tasas::eliminar_tasa,
            comandos::tasas::listar_historial_tasas,
            comandos::patrimonio::consultar_patrimonio,
            comandos::informes::consultar_evolucion_mensual,
            comandos::informes::consultar_reporte_patrimonio,
            comandos::preferencias::cambiar_moneda_base,
            comandos::preferencias::consultar_moneda_base,
            comandos::categorias::crear_categoria,
            comandos::categorias::listar_categorias,
            comandos::categorias::listar_categorias_incluyendo_archivadas,
            comandos::categorias::renombrar_categoria,
            comandos::categorias::archivar_categoria,
            comandos::categorias::desarchivar_categoria,
            comandos::categorias::eliminar_categoria,
            comandos::presupuestos::definir_presupuesto,
            comandos::presupuestos::eliminar_presupuesto,
            comandos::presupuestos::listar_presupuestos,
            comandos::presupuestos::consultar_avances_presupuestos,
            comandos::presupuestos::consultar_reporte_gasto_categorias,
            comandos::moneda::eliminar_moneda,
            comandos::previsualizacion::previsualizar_division,
            comandos::respaldo::exportar_libro,
            comandos::respaldo::importar_libro,
            comandos::respaldo::sincronizar_carpeta_libro,
            comandos::respaldo::obtener_destino_respaldo,
            comandos::respaldo::guardar_destino_respaldo,
            comandos::respaldo::sincronizar_git_libro,
        ])
        .run(tauri::generate_context!())
        .expect("error al iniciar la aplicación");
}

#[cfg(test)]
mod tests {
    use std::{
        cell::Cell,
        path::{Path, PathBuf},
        time::{SystemTime, UNIX_EPOCH},
    };

    use aplicacion::puertos::RepositorioPreferencias;
    use infraestructura::{
        RepositorioPerfilesSqlite, RepositorioPreferenciasSqlite, UsuarioHttp, bd,
    };

    use super::preparar_sesion_al_inicio;

    fn ruta_temporal() -> PathBuf {
        let nonce = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap()
            .as_nanos();
        std::env::temp_dir().join(format!("perfiles-inicio-{}-{nonce}.db", std::process::id()))
    }

    fn usuario_demo() -> UsuarioHttp {
        UsuarioHttp {
            id: "auth-inicio".to_string(),
            nombre_usuario: "ana".to_string(),
            nombre_visible: "Ana".to_string(),
            correo: "ana@example.com".to_string(),
            fecha_alta: "2026-12-01T00:00:00Z".to_string(),
        }
    }

    fn limpiar_base(ruta: &Path) {
        let _ = std::fs::remove_file(ruta);
        for extension in ["-wal", "-shm"] {
            let mut sidecar = ruta.as_os_str().to_os_string();
            sidecar.push(extension);
            let _ = std::fs::remove_file(PathBuf::from(sidecar));
        }
    }

    #[test]
    fn inicio_sin_persistencia_restaura_perfil_default_y_borra_token() {
        let ruta = ruta_temporal();
        let repo_perfiles = RepositorioPerfilesSqlite::new(bd::abrir(&ruta).unwrap());
        let repo_preferencias = RepositorioPreferenciasSqlite::new(bd::abrir(&ruta).unwrap());
        let perfil_id = repo_perfiles
            .guardar_sesion(&usuario_demo(), "clave-de-prueba")
            .unwrap();
        assert_eq!(
            repo_perfiles.obtener_perfil_activo().unwrap(),
            Some(perfil_id)
        );
        let token_presente = Cell::new(true);

        preparar_sesion_al_inicio(&repo_perfiles, || {
            token_presente.set(false);
            Ok(())
        })
        .unwrap();

        assert!(!token_presente.get());
        assert_eq!(
            repo_perfiles.obtener_perfil_activo().unwrap().as_deref(),
            Some(bd::PERFIL_LEGADO_ID)
        );
        assert!(repo_perfiles.perfil_local_autenticado().unwrap().is_none());
        assert!(!repo_preferencias.obtener_persistir_sesion().unwrap());
        drop(repo_preferencias);
        drop(repo_perfiles);
        limpiar_base(&ruta);
    }

    #[test]
    fn inicio_con_persistencia_conserva_perfil_sesion_y_token() {
        let ruta = ruta_temporal();
        let repo_perfiles = RepositorioPerfilesSqlite::new(bd::abrir(&ruta).unwrap());
        let repo_preferencias = RepositorioPreferenciasSqlite::new(bd::abrir(&ruta).unwrap());
        repo_preferencias.guardar_persistir_sesion(true).unwrap();
        let perfil_id = repo_perfiles
            .guardar_sesion(&usuario_demo(), "clave-de-prueba")
            .unwrap();
        let token_presente = Cell::new(true);

        preparar_sesion_al_inicio(&repo_perfiles, || {
            token_presente.set(false);
            Ok(())
        })
        .unwrap();

        assert!(token_presente.get());
        assert_eq!(
            repo_perfiles.obtener_perfil_activo().unwrap(),
            Some(perfil_id)
        );
        assert_eq!(
            repo_perfiles
                .perfil_local_autenticado()
                .unwrap()
                .unwrap()
                .correo,
            "ana@example.com"
        );
        assert!(repo_preferencias.obtener_persistir_sesion().unwrap());
        drop(repo_preferencias);
        drop(repo_perfiles);
        limpiar_base(&ruta);
    }
}
