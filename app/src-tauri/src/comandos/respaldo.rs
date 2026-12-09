//! Comandos Tauri del respaldo cifrado y de la sincronización del libro por carpeta y Git.
//!
//! Solo exponen los casos de uso de la Entrega 8. La interfaz (doble entrada de la
//! frase, advertencia de irrecuperabilidad y botón “Sincronizar ahora”) queda fuera
//! de este crate.

use std::path::{Path, PathBuf};

use aplicacion::puertos::{
    AlmacenArchivos, CifradorRespaldo, Reloj, ReporteSincronizacionLibro, RepositorioEventos,
    SerializadorLibro,
};
use contrato::respaldo_sincronizacion::{EventoRechazadoDTO, ReporteSincronizacionDTO};
use contrato::{
    ConfigDestinoSyncDTO, ExportarLibroRequest, ExportarLibroResponse, ImportarLibroRequest,
    ImportarLibroResponse, ResultadoSyncDTO,
};
use dominio::libro::{EventoRechazado, ResumenFusion};
use infraestructura::{TransporteCarpeta, TransporteGit};
use tauri::{AppHandle, Manager, State};

#[derive(Debug, serde::Serialize)]
enum CodigoErrorRespaldo {
    FraseIncorrectaOArchivoDanado,
    VersionFormatoNoSoportada,
    DestinoInaccesibleOSinConexion,
    CredencialesGitInvalidas,
    EventoConflictoContenido,
    FraseDemasiadoCorta,
    ErrorOperacion,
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
        mensaje if mensaje.starts_with("Las credenciales fueron rechazadas") => {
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

/// Sincroniza el libro con un repositorio Git propio del usuario.
fn sincronizar_git_libro_impl(
    configuracion: ConfigDestinoSyncDTO,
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
    if configuracion.credenciales.is_some() {
        return Err(
            "Las credenciales se gestionan con el helper de Git; no se envían en la configuración."
                .to_string(),
        );
    }

    let transporte = TransporteGit::new(configuracion.ruta_o_url.clone(), ruta_clon);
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
    configuracion: ConfigDestinoSyncDTO,
    frase_de_paso: String,
    repo_eventos: State<'_, Box<dyn RepositorioEventos>>,
    serializador: State<'_, Box<dyn SerializadorLibro>>,
    cifrador: State<'_, Box<dyn CifradorRespaldo>>,
    reloj: State<'_, Box<dyn Reloj>>,
    app: AppHandle,
) -> Result<ResultadoSyncDTO, ErrorRespaldoDTO> {
    const ERROR_REPOSITORIO: &str = "No se pudo llegar al repositorio; se reintentará.";
    let directorio = app
        .path()
        .app_data_dir()
        .map_err(|_| error_respaldo(ERROR_REPOSITORIO.to_string()))?;
    std::fs::create_dir_all(&directorio)
        .map_err(|_| error_respaldo(ERROR_REPOSITORIO.to_string()))?;

    sincronizar_git_libro_impl(
        configuracion,
        &frase_de_paso,
        &directorio.join("git"),
        repo_eventos.inner().as_ref(),
        serializador.inner().as_ref(),
        cifrador.inner().as_ref(),
        reloj.inner().as_ref(),
    )
    .map_err(error_respaldo)
}

#[cfg(test)]
mod pruebas;
