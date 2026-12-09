use std::path::Path;

use crate::puertos::{
    AlmacenArchivos, CifradorRespaldo, Reloj, RepositorioEventos, SerializadorLibro,
};

/// Exporta todo el libro filtrado, cifrado con Argon2id + AES-256-GCM y guardado atómicamente.
///
/// La capa de interfaz debe pedir la frase dos veces y advertir que, si la olvida,
/// el respaldo no se puede recuperar (§2.3 de la especificación).
pub fn ejecutar(
    ruta_destino: &Path,
    frase_paso: &str,
    repo_eventos: &dyn RepositorioEventos,
    serializador: &dyn SerializadorLibro,
    cifrador: &dyn CifradorRespaldo,
    reloj: &dyn Reloj,
    almacen: &dyn AlmacenArchivos,
) -> Result<usize, String> {
    let device_id = repo_eventos.obtener_device_id()?;
    let eventos = repo_eventos.listar_eventos_ordenados()?;
    let total_eventos = eventos.len();

    let bytes_planos =
        serializador.serializar_plano(&device_id, &reloj.ahora().to_rfc3339(), &eventos)?;
    let paquete_cifrado = cifrador.cifrar(&bytes_planos, frase_paso)?;
    almacen.escribir_atomico(ruta_destino, &paquete_cifrado)?;

    Ok(total_eventos)
}

/// Exporta el libro sin cifrar, con el mismo formato plano y filtrado de credenciales.
///
/// La interfaz debe advertir claramente que el archivo contiene información confidencial
/// y manejarlo como tal (RNF-04 / §2.3).
pub fn ejecutar_plano(
    ruta_destino: &Path,
    repo_eventos: &dyn RepositorioEventos,
    serializador: &dyn SerializadorLibro,
    reloj: &dyn Reloj,
    almacen: &dyn AlmacenArchivos,
) -> Result<usize, String> {
    let device_id = repo_eventos.obtener_device_id()?;
    let eventos = repo_eventos.listar_eventos_ordenados()?;
    let total_eventos = eventos.len();

    let bytes_planos =
        serializador.serializar_plano(&device_id, &reloj.ahora().to_rfc3339(), &eventos)?;
    almacen.escribir_atomico(ruta_destino, &bytes_planos)?;

    Ok(total_eventos)
}
