use std::path::Path;

use aplicacion::puertos::AlmacenArchivos;
use infraestructura::AlmacenArchivosFs;
use tauri::AppHandle;

#[cfg(target_os = "android")]
use std::{io::Write, str::FromStr};
#[cfg(target_os = "android")]
use tauri_plugin_fs::{FilePath, FsExt, OpenOptions};

pub struct AlmacenArchivosTauri {
    #[cfg(target_os = "android")]
    app: AppHandle,
    archivos_locales: AlmacenArchivosFs,
}

impl AlmacenArchivosTauri {
    pub fn new(_app: AppHandle) -> Self {
        Self {
            #[cfg(target_os = "android")]
            app: _app,
            archivos_locales: AlmacenArchivosFs::new(),
        }
    }
}

impl AlmacenArchivos for AlmacenArchivosTauri {
    fn leer(&self, ruta: &Path) -> Result<Vec<u8>, String> {
        #[cfg(target_os = "android")]
        if let Some(uri) = ruta.to_str().filter(|ruta| ruta.starts_with("content://")) {
            let ruta = FilePath::from_str(uri).map_err(|error| error.to_string())?;
            return self
                .app
                .fs()
                .read(ruta)
                .map_err(|error| format!("No se pudo leer el archivo de respaldo: {error}"));
        }

        self.archivos_locales.leer(ruta)
    }

    fn escribir_atomico(&self, destino: &Path, bytes: &[u8]) -> Result<(), String> {
        #[cfg(target_os = "android")]
        if let Some(uri) = destino
            .to_str()
            .filter(|ruta| ruta.starts_with("content://"))
        {
            let ruta = FilePath::from_str(uri).map_err(|error| error.to_string())?;
            let mut opciones = OpenOptions::new();
            opciones.read(false).write(true).truncate(true);
            let mut archivo =
                self.app.fs().open(ruta, opciones).map_err(|error| {
                    format!("No se pudo abrir el destino del respaldo: {error}")
                })?;
            archivo
                .write_all(bytes)
                .map_err(|error| format!("No se pudo escribir el respaldo: {error}"))?;
            return Ok(());
        }

        self.archivos_locales.escribir_atomico(destino, bytes)
    }
}
