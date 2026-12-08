use std::fs;
use std::path::{Path, PathBuf};

use aplicacion::puertos::AlmacenArchivos;

/// Adaptador de disco para el puerto [`AlmacenArchivos`].
#[derive(Debug, Default, Clone, Copy)]
pub struct AlmacenArchivosFs;

impl AlmacenArchivosFs {
    pub fn new() -> Self {
        Self
    }
}

fn ruta_temporal_atomica(destino: &Path) -> PathBuf {
    let mut temp = destino.as_os_str().to_os_string();
    temp.push(".tmp");
    PathBuf::from(temp)
}

impl AlmacenArchivos for AlmacenArchivosFs {
    fn leer(&self, ruta: &Path) -> Result<Vec<u8>, String> {
        fs::read(ruta).map_err(|e| format!("No se pudo leer el archivo de respaldo: {e}"))
    }

    fn escribir_atomico(&self, destino: &Path, bytes: &[u8]) -> Result<(), String> {
        if let Some(padre) = destino.parent()
            && !padre.as_os_str().is_empty()
        {
            fs::create_dir_all(padre)
                .map_err(|e| format!("No se pudo crear la carpeta de destino: {e}"))?;
        }

        let ruta_tmp = ruta_temporal_atomica(destino);
        fs::write(&ruta_tmp, bytes)
            .map_err(|e| format!("No se pudo escribir el archivo temporal de respaldo: {e}"))?;
        fs::rename(&ruta_tmp, destino).map_err(|e| {
            let _ = fs::remove_file(&ruta_tmp);
            format!("No se pudo finalizar el guardado del respaldo: {e}")
        })
    }
}
