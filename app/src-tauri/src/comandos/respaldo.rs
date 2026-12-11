//! Comandos Tauri del respaldo cifrado y de la sincronización del libro por carpeta y Git.
//!
//! Solo exponen los casos de uso de la Entrega 8. La interfaz (doble entrada de la
//! frase, advertencia de irrecuperabilidad y botón “Sincronizar ahora”) queda fuera
//! de este crate.

mod llave_ssh;

use std::path::{Path, PathBuf};

use aplicacion::puertos::{
    AlmacenArchivos, CifradorRespaldo, Reloj, ReporteSincronizacionLibro, RepositorioEventos,
    SerializadorLibro,
};
use contrato::respaldo_sincronizacion::{EventoRechazadoDTO, ReporteSincronizacionDTO};
use contrato::{
    ConfigRespaldoDTO, DestinoRespaldoDTO, ExportarLibroRequest, ExportarLibroResponse,
    ImportarLibroRequest, ImportarLibroResponse, ResultadoSyncDTO,
};
use dominio::libro::{EventoRechazado, ResumenFusion};
use infraestructura::{
    DestinoRespaldoGuardado, RepositorioPerfilesSqlite, TransporteCarpeta, TransporteGit, bd,
};
use tauri::{AppHandle, Manager, State};

#[derive(Debug, serde::Serialize)]
enum CodigoErrorRespaldo {
    FraseIncorrectaOArchivoDanado,
    VersionFormatoNoSoportada,
    DestinoInaccesibleOSinConexion,
    CredencialesGitInvalidas,
    EventoConflictoContenido,
    FraseDemasiadoCorta,
    DestinoNoConfigurado,
    ErrorOperacion,
}

/// Convierte el destino persistido al DTO que usa la interfaz.
fn a_destino_dto(destino: DestinoRespaldoGuardado) -> DestinoRespaldoDTO {
    DestinoRespaldoDTO {
        tipo: destino.tipo,
        ruta_o_url: destino.ruta_o_url,
        ruta_llave_ssh: destino.ruta_llave_ssh,
        tiene_frase_llave: destino.tiene_frase_llave,
    }
}

#[derive(Debug, serde::Serialize)]
pub struct ErrorRespaldoDTO {
    codigo: CodigoErrorRespaldo,
}

fn error_respaldo(error: String) -> ErrorRespaldoDTO {
    let codigo = match error.as_str() {
        mensaje if mensaje.starts_with("Frase de paso incorrecta o archivo dañado") => {
            CodigoErrorRespaldo::FraseIncorrectaOArchivoDanado
        }
        mensaje if mensaje.starts_with("Versión de formato no soportada") => {
            CodigoErrorRespaldo::VersionFormatoNoSoportada
        }
        mensaje
            if mensaje.starts_with("Las credenciales fueron rechazadas")
                || mensaje.starts_with("No se pudo autenticar con la llave SSH") =>
        {
            CodigoErrorRespaldo::CredencialesGitInvalidas
        }
        mensaje
            if mensaje.starts_with("No se pudo llegar a la carpeta")
                || mensaje.starts_with("No se pudo llegar al repositorio") =>
        {
            CodigoErrorRespaldo::DestinoInaccesibleOSinConexion
        }
        mensaje
            if mensaje.starts_with("Evento con identificador repetido y contenido distinto") =>
        {
            CodigoErrorRespaldo::EventoConflictoContenido
        }
        mensaje if mensaje.starts_with("La frase de paso debe tener al menos 12 caracteres") => {
            CodigoErrorRespaldo::FraseDemasiadoCorta
        }
        mensaje if mensaje.starts_with("Configura un repositorio Git") => {
            CodigoErrorRespaldo::DestinoNoConfigurado
        }
        _ => CodigoErrorRespaldo::ErrorOperacion,
    };
    ErrorRespaldoDTO { codigo }
}

fn mapear_rechazados(rechazados: &[EventoRechazado]) -> Vec<EventoRechazadoDTO> {
    rechazados
        .iter()
        .map(|evento| EventoRechazadoDTO {
            id_evento: evento.id.clone(),
            motivo: evento.motivo.clone(),
        })
        .collect()
}

fn mapear_importacion(resumen: &ResumenFusion, fecha: String) -> ReporteSincronizacionDTO {
    ReporteSincronizacionDTO {
        eventos_nuevos: resumen.insertados as u64,
        eventos_ya_existentes: resumen.ignorados_duplicados as u64,
        eventos_rechazados: mapear_rechazados(&resumen.rechazados),
        fecha_ultima_sincronizacion: fecha,
    }
}

fn mapear_sincronizacion(reporte: &ReporteSincronizacionLibro) -> ResultadoSyncDTO {
    ResultadoSyncDTO {
        exitoso: true,
        eventos_enviados: reporte.eventos_enviados as u64,
        eventos_recibidos: reporte.eventos_recibidos as u64,
        eventos_rechazados: mapear_rechazados(&reporte.rechazados),
        fecha_ultima_sync: reporte.fecha_ultima_sincronizacion.clone(),
    }
}

/// Acepta el formato scp (`usuario@servidor:ruta`) y `ssh://`.
/// Rechaza `https://`, rutas locales y URLs sin usuario.
fn es_url_ssh(ruta: &str) -> bool {
    if let Some(resto) = ruta.strip_prefix("ssh://") {
        return !resto.is_empty() && resto.contains('/');
    }
    if ruta.contains("://") {
        return false;
    }

    let Some((usuario, resto)) = ruta.split_once('@') else {
        return false;
    };
    if usuario.is_empty() || usuario.contains(['/', '\\']) {
        return false;
    }

    match resto.split_once(':') {
        Some((servidor, camino)) => {
            !servidor.is_empty()
                && !servidor.contains(['/', '\\'])
                && !camino.is_empty()
        }
        None => false,
    }
}

/// Valida el destino antes de guardarlo. Para Git solo se aceptan URLs SSH y
/// una llave privada que exista en este dispositivo.
fn normalizar_destino(
    datos: ConfigRespaldoDTO,
) -> Result<(String, String, Option<String>, Option<String>), String> {
    let tipo = datos.tipo.trim().to_lowercase();
    let ruta = datos.ruta_o_url.trim().to_string();
    if ruta.is_empty() {
        return Err("La ruta o URL del destino no puede estar vacía.".to_string());
    }

    match tipo.as_str() {
        "carpeta" => Ok((tipo, ruta, None, None)),
        "git" => {
            if !es_url_ssh(&ruta) {
                return Err(
                    "El repositorio debe usar una URL SSH \
                     (usuario@servidor:ruta/repositorio.git o ssh://…)."
                        .to_string(),
                );
            }

            let llave = datos
                .ruta_llave_ssh
                .as_deref()
                .map(str::trim)
                .filter(|valor| !valor.is_empty())
                .ok_or_else(|| "Selecciona la llave SSH privada de este perfil.".to_string())?
                .to_string();
            if !Path::new(&llave).is_file() {
                return Err(
                    "No se encontró la llave SSH seleccionada. Vuelve a elegirla.".to_string(),
                );
            }

            let frase = datos
                .frase_llave_ssh
                .map(|valor| valor.trim().to_string())
                .filter(|valor| !valor.is_empty());
            Ok((tipo, ruta, Some(llave), frase))
        }
        _ => Err("El tipo de destino debe ser \"carpeta\" o \"git\".".to_string()),
    }
}

/// Devuelve el destino de respaldo configurado para el perfil activo.
#[tauri::command]
pub fn obtener_destino_respaldo(
    repo_perfiles: State<'_, RepositorioPerfilesSqlite>,
) -> Result<Option<DestinoRespaldoDTO>, String> {
    Ok(repo_perfiles
        .obtener_destino_respaldo()?
        .map(a_destino_dto))
}

/// Guarda el destino de respaldo del perfil activo y, si se indicó, la frase
/// de la llave SSH en el almacén seguro del sistema.
#[tauri::command]
pub fn guardar_destino_respaldo(
    datos: ConfigRespaldoDTO,
    repo_perfiles: State<'_, RepositorioPerfilesSqlite>,
    app: AppHandle,
) -> Result<DestinoRespaldoDTO, String> {
    let (tipo, ruta, llave, frase_nueva) = normalizar_destino(datos)?;
    let perfil_id = repo_perfiles
        .obtener_perfil_activo()?
        .unwrap_or_else(|| bd::PERFIL_LEGADO_ID.to_string());
    let anterior = repo_perfiles.obtener_destino_respaldo()?;
    let llave_anterior = anterior
        .as_ref()
        .and_then(|destino| destino.ruta_llave_ssh.as_deref());
    let cambia_llave = tipo == "git" && llave_anterior != llave.as_deref();

    let tiene_frase = if let Some(frase) = frase_nueva {
        llave_ssh::guardar_frase(&app, &perfil_id, &frase)?;
        true
    } else if tipo == "git" && cambia_llave {
        llave_ssh::borrar_frase(&app, &perfil_id)?;
        false
    } else {
        tipo == "git"
            && anterior
                .as_ref()
                .is_some_and(|destino| destino.tiene_frase_llave)
    };

    repo_perfiles.guardar_destino_respaldo(&tipo, &ruta, llave.as_deref(), tiene_frase)?;

    Ok(DestinoRespaldoDTO {
        tipo,
        ruta_o_url: ruta,
        ruta_llave_ssh: llave,
        tiene_frase_llave: tiene_frase,
    })
}

/// Exporta el libro filtrado. Si `cifrar` es `false`, escribe el formato plano;
/// en ese caso la frase se ignora y la interfaz debe advertir que el archivo
/// contiene información confidencial.
fn exportar_libro_impl(
    datos: ExportarLibroRequest,
    repo_eventos: &dyn RepositorioEventos,
    serializador: &dyn SerializadorLibro,
    cifrador: &dyn CifradorRespaldo,
    reloj: &dyn Reloj,
    almacen: &dyn AlmacenArchivos,
) -> Result<ExportarLibroResponse, String> {
    if datos.ruta_destino.trim().is_empty() {
        return Err("La ruta de destino no puede estar vacía.".to_string());
    }

    let ruta = PathBuf::from(&datos.ruta_destino);
    let cantidad_eventos = if datos.cifrar {
        let frase = datos
            .frase_de_paso
            .ok_or_else(|| "La frase de paso es obligatoria para exportar cifrado.".to_string())?;

        aplicacion::casos_uso::exportar_respaldo_cifrado::ejecutar(
            &ruta,
            &frase,
            repo_eventos,
            serializador,
            cifrador,
            reloj,
            almacen,
        )?
    } else {
        aplicacion::casos_uso::exportar_respaldo_cifrado::ejecutar_plano(
            &ruta,
            repo_eventos,
            serializador,
            reloj,
            almacen,
        )?
    };

    Ok(ExportarLibroResponse {
        exitoso: true,
        ruta_archivo: datos.ruta_destino,
        cantidad_eventos: cantidad_eventos as u64,
    })
}

#[tauri::command]
pub fn exportar_libro(
    datos: ExportarLibroRequest,
    repo_eventos: State<'_, Box<dyn RepositorioEventos>>,
    serializador: State<'_, Box<dyn SerializadorLibro>>,
    cifrador: State<'_, Box<dyn CifradorRespaldo>>,
    reloj: State<'_, Box<dyn Reloj>>,
    almacen: State<'_, Box<dyn AlmacenArchivos>>,
) -> Result<ExportarLibroResponse, ErrorRespaldoDTO> {
    exportar_libro_impl(
        datos,
        repo_eventos.inner().as_ref(),
        serializador.inner().as_ref(),
        cifrador.inner().as_ref(),
        reloj.inner().as_ref(),
        almacen.inner().as_ref(),
    )
    .map_err(error_respaldo)
}

/// Importa un respaldo cifrado o plano. El caso de uso valida todo el archivo
/// antes de abrir la transacción de fusión, por lo que un archivo inválido no
/// modifica el libro.
fn importar_libro_impl(
    datos: ImportarLibroRequest,
    repo_eventos: &dyn RepositorioEventos,
    serializador: &dyn SerializadorLibro,
    cifrador: &dyn CifradorRespaldo,
    reloj: &dyn Reloj,
    almacen: &dyn AlmacenArchivos,
) -> Result<ImportarLibroResponse, String> {
    if datos.ruta_archivo.trim().is_empty() {
        return Err("La ruta del archivo no puede estar vacía.".to_string());
    }

    let resumen = aplicacion::casos_uso::importar_respaldo_cifrado::ejecutar(
        &PathBuf::from(&datos.ruta_archivo),
        &datos.frase_de_paso,
        repo_eventos,
        serializador,
        cifrador,
        almacen,
    )?;

    Ok(ImportarLibroResponse {
        exitoso: true,
        reporte: mapear_importacion(&resumen, reloj.ahora().to_rfc3339()),
    })
}

#[tauri::command]
pub fn importar_libro(
    datos: ImportarLibroRequest,
    repo_eventos: State<'_, Box<dyn RepositorioEventos>>,
    serializador: State<'_, Box<dyn SerializadorLibro>>,
    cifrador: State<'_, Box<dyn CifradorRespaldo>>,
    reloj: State<'_, Box<dyn Reloj>>,
    almacen: State<'_, Box<dyn AlmacenArchivos>>,
) -> Result<ImportarLibroResponse, ErrorRespaldoDTO> {
    importar_libro_impl(
        datos,
        repo_eventos.inner().as_ref(),
        serializador.inner().as_ref(),
        cifrador.inner().as_ref(),
        reloj.inner().as_ref(),
        almacen.inner().as_ref(),
    )
    .map_err(|error| {
        let respuesta = error_respaldo(error.clone());
        if matches!(&respuesta.codigo, CodigoErrorRespaldo::ErrorOperacion) {
            log::error!("Error técnico al importar el respaldo local: {error}");
        }
        respuesta
    })
}

/// Sincroniza el libro con una carpeta compartida: trae los lotes `*.ccbak`,
/// fusiona los eventos recibidos y publica un lote nuevo e inmutable con los
/// eventos locales que aún no se habían enviado.
fn sincronizar_carpeta_libro_impl(
    ruta_carpeta: String,
    frase_de_paso: String,
    repo_eventos: &dyn RepositorioEventos,
    serializador: &dyn SerializadorLibro,
    cifrador: &dyn CifradorRespaldo,
    reloj: &dyn Reloj,
) -> Result<ResultadoSyncDTO, String> {
    if ruta_carpeta.trim().is_empty() {
        return Err("La ruta de la carpeta compartida no puede estar vacía.".to_string());
    }

    let transporte = TransporteCarpeta::new(PathBuf::from(&ruta_carpeta));
    let reporte = aplicacion::casos_uso::sincronizar_libro::ejecutar(
        &transporte,
        &frase_de_paso,
        repo_eventos,
        serializador,
        cifrador,
        reloj,
    )?;

    Ok(mapear_sincronizacion(&reporte))
}

#[tauri::command]
pub fn sincronizar_carpeta_libro(
    ruta_carpeta: String,
    frase_de_paso: String,
    repo_eventos: State<'_, Box<dyn RepositorioEventos>>,
    serializador: State<'_, Box<dyn SerializadorLibro>>,
    cifrador: State<'_, Box<dyn CifradorRespaldo>>,
    reloj: State<'_, Box<dyn Reloj>>,
) -> Result<ResultadoSyncDTO, ErrorRespaldoDTO> {
    sincronizar_carpeta_libro_impl(
        ruta_carpeta,
        frase_de_paso,
        repo_eventos.inner().as_ref(),
        serializador.inner().as_ref(),
        cifrador.inner().as_ref(),
        reloj.inner().as_ref(),
    )
    .map_err(error_respaldo)
}

/// Sincroniza el libro con un repositorio Git propio del usuario usando la
/// llave SSH del perfil. `frase_llave_ssh` llega del almacén seguro y solo se
/// usa para responder a `ssh`; nunca se guarda en el clon.
fn sincronizar_git_libro_impl(
    configuracion: &ConfigRespaldoDTO,
    frase_llave_ssh: Option<String>,
    frase_de_paso: &str,
    ruta_clon: &Path,
    repo_eventos: &dyn RepositorioEventos,
    serializador: &dyn SerializadorLibro,
    cifrador: &dyn CifradorRespaldo,
    reloj: &dyn Reloj,
) -> Result<ResultadoSyncDTO, String> {
    if configuracion.tipo != "git" {
        return Err("El tipo de destino debe ser \"git\".".to_string());
    }
    if configuracion.ruta_o_url.trim().is_empty() {
        return Err("La URL del repositorio no puede estar vacía.".to_string());
    }

    let transporte = match configuracion
        .ruta_llave_ssh
        .as_deref()
        .map(str::trim)
        .filter(|valor| !valor.is_empty())
    {
        Some(llave) => TransporteGit::new(configuracion.ruta_o_url.clone(), ruta_clon)
            .con_llave_ssh(llave, frase_llave_ssh),
        None => TransporteGit::new(configuracion.ruta_o_url.clone(), ruta_clon),
    };
    let reporte = aplicacion::casos_uso::sincronizar_libro::ejecutar(
        &transporte,
        frase_de_paso,
        repo_eventos,
        serializador,
        cifrador,
        reloj,
    )?;

    Ok(mapear_sincronizacion(&reporte))
}

#[tauri::command]
pub fn sincronizar_git_libro(
    frase_de_paso: String,
    repo_eventos: State<'_, Box<dyn RepositorioEventos>>,
    serializador: State<'_, Box<dyn SerializadorLibro>>,
    cifrador: State<'_, Box<dyn CifradorRespaldo>>,
    reloj: State<'_, Box<dyn Reloj>>,
    repo_perfiles: State<'_, RepositorioPerfilesSqlite>,
    app: AppHandle,
) -> Result<ResultadoSyncDTO, ErrorRespaldoDTO> {
    const ERROR_REPOSITORIO: &str = "No se pudo llegar al repositorio; se reintentará.";

    let destino = repo_perfiles
        .obtener_destino_respaldo()
        .map_err(error_respaldo)?
        .filter(|destino| destino.tipo == "git")
        .ok_or_else(|| {
            error_respaldo(
                "Configura un repositorio Git para este perfil antes de sincronizar.".to_string(),
            )
        })?;
    let ruta_llave_ssh = destino
        .ruta_llave_ssh
        .clone()
        .map(|valor| valor.trim().to_string())
        .filter(|valor| !valor.is_empty())
        .ok_or_else(|| {
            error_respaldo(
                "Configura un repositorio Git con su llave privada para este perfil antes de sincronizar."
                    .to_string(),
            )
        })?;
    let perfil_id = repo_perfiles
        .obtener_perfil_activo()
        .map_err(error_respaldo)?
        .unwrap_or_else(|| bd::PERFIL_LEGADO_ID.to_string());
    let frase_llave_ssh = llave_ssh::leer_frase(&app, &perfil_id).map_err(error_respaldo)?;

    let directorio = app
        .path()
        .app_data_dir()
        .map_err(|_| error_respaldo(ERROR_REPOSITORIO.to_string()))?;
    let ruta_clon = directorio.join("respaldo-git").join(&perfil_id);
    std::fs::create_dir_all(&ruta_clon)
        .map_err(|_| error_respaldo(ERROR_REPOSITORIO.to_string()))?;

    let configuracion = ConfigRespaldoDTO {
        tipo: destino.tipo,
        ruta_o_url: destino.ruta_o_url,
        ruta_llave_ssh: Some(ruta_llave_ssh),
        frase_llave_ssh: None,
    };

    sincronizar_git_libro_impl(
        &configuracion,
        frase_llave_ssh,
        &frase_de_paso,
        &ruta_clon,
        repo_eventos.inner().as_ref(),
        serializador.inner().as_ref(),
        cifrador.inner().as_ref(),
        reloj.inner().as_ref(),
    )
    .map_err(error_respaldo)
}

#[cfg(test)]
mod pruebas;
