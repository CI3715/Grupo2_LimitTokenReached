import { invoke } from "@tauri-apps/api/core";
import type {
  ArchivarCategoriaRequest,
  EliminarCategoriaRequest,
  RenombrarCategoriaRequest,
} from "@/types/categories";
import type { CategoriaDTO } from "@/types/movements";

export function renameCategory(
  request: RenombrarCategoriaRequest,
): Promise<CategoriaDTO> {
  return invoke<CategoriaDTO>("renombrar_categoria", { datos: request });
}

export function archiveCategory(
  request: ArchivarCategoriaRequest,
): Promise<CategoriaDTO> {
  return invoke<CategoriaDTO>("archivar_categoria", { datos: request });
}

export function deleteCategory(
  request: EliminarCategoriaRequest,
): Promise<void> {
  return invoke<void>("eliminar_categoria", { datos: request });
}
