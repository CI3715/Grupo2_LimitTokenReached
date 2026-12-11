import { invoke } from "@tauri-apps/api/core";
import type {
  ArchivarCategoriaRequest,
  DesarchivarCategoriaRequest,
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

export function unarchiveCategory(
  request: DesarchivarCategoriaRequest,
): Promise<CategoriaDTO> {
  return invoke<CategoriaDTO>("desarchivar_categoria", { datos: request });
}

export function categoryHasUsage(
  request: EliminarCategoriaRequest,
): Promise<boolean> {
  return invoke<boolean>("categoria_tiene_uso", { datos: request });
}

export function deleteCategory(
  request: EliminarCategoriaRequest,
): Promise<void> {
  return invoke<void>("eliminar_categoria", { datos: request });
}
