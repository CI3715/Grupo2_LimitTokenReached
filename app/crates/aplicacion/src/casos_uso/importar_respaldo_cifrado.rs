use std::collections::HashMap;
use std::fs;
use std::path::Path;

use dominio::libro::{EventoLibro, ResumenFusion};

use crate::puertos::{
    CifradorRespaldo, MAGIA_RESPALDO_CIFRADO, RepositorioEventos, SerializadorLibro,
};

/// Quita copias exactas del mismo evento dentro del archivo importado.
///
/// Un archivo editado a mano puede repetir una línea idéntica. Eso no es un
/// evento que ya existiera en la base: es una copia dentro del mismo archivo.
/// Se elimina antes de fusionar para no contarla como `ignorados_duplicados`.
/// Si el mismo `id` aparece con contenido distinto, se conserva y la fusión lo
/// rechaza con su motivo de conflicto.
fn quitar_copias_identicas(eventos: Vec<EventoLibro>) -> Vec<EventoLibro> {
    let mut vistos: HashMap<String, Vec<EventoLibro>> = HashMap::with_capacity(eventos.len());
    let mut unicos = Vec::with_capacity(eventos.len());

    for evento in eventos {
        let variantes = vistos.entry(evento.id.clone()).or_default();
        if variantes.iter().any(|visto| visto.mismo_contenido(&evento)) {
            continue;
        }
        variantes.push(evento.clone());
        unicos.push(evento);
    }

    unicos
}

/// Descifra (si hace falta) y valida el archivo completo antes de tocar la base.
///
/// Un archivo cifrado se reconoce por su cabecera en claro; si no la tiene se trata
/// como exportación sin cifrar. En ambos casos se valida versión, encabezado y
/// sintaxis antes de abrir la transacción de fusión (§2.4 de la especificación).
pub fn ejecutar(
    ruta_origen: &Path,
    frase_paso: &str,
    repo_eventos: &dyn RepositorioEventos,
    serializador: &dyn SerializadorLibro,
    cifrador: &dyn CifradorRespaldo,
) -> Result<ResumenFusion, String> {
    let paquete = fs::read(ruta_origen)
        .map_err(|e| format!("No se pudo leer el archivo de respaldo: {e}"))?;

    let bytes_planos = if paquete.starts_with(MAGIA_RESPALDO_CIFRADO.as_bytes()) {
        cifrador.descifrar(&paquete, frase_paso)?
    } else {
        paquete
    };

    let libro = serializador.deserializar_plano(&bytes_planos)?;
    let eventos = quitar_copias_identicas(libro.eventos);
    repo_eventos.fusionar_lote_transaccional(&eventos)
}
