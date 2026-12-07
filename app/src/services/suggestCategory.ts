import { invoke } from "@tauri-apps/api/core";
import type { MovementCategorySuggestion } from "@/types/movements";

// Espejo de crates/contrato/src/sugerencia.rs.
interface SugerenciaCategoriaDTO {
  categoria_id: string | null;
  categoria_nombre: string | null;
  motivo: string;
}

/**
 * Pide la sugerencia de categoría al motor local del backend (RF-INF-06).
 *
 * El motor recibe el catálogo y el historial del perfil activo en cada
 * llamada, por lo que toda la lógica y el estado viven en SQLite. El frontend
 * solo presenta la respuesta.
 */
export async function suggestCategory(
  texto: string,
  grupoId?: string | null,
): Promise<MovementCategorySuggestion | null> {
  const resultado = await invoke<SugerenciaCategoriaDTO>("sugerir_categoria", {
    texto,
    grupo_id: grupoId ?? null,
  });

  if (!resultado?.categoria_id) return null;

  return {
    categoriaId: resultado.categoria_id,
    categoriaNombre: resultado.categoria_nombre ?? "",
    nota: texto,
    motivo: resultado.motivo,
  };
}
