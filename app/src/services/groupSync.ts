import { invoke } from "@tauri-apps/api/core";
import type { SyncStatus } from "@/types/accounts";
import type { CategoriaDTO } from "@/types/movements";

export type { SyncStatus } from "@/types/accounts";

export const DEFAULT_GROUP_CATEGORY_ID = "00000000-0000-0000-0000-000000000007";

export type GroupAccountSelection = {
  grupo_id: string;
  cuenta_id: string;
  moneda: string;
};

export type GroupCategorySelection = {
  grupo_id: string;
  categoria_id: string;
};

export function obtenerCuentaGrupo(grupoId: string) {
  return invoke<GroupAccountSelection | null>("obtener_cuenta_grupo", {
    grupo_id: grupoId,
  });
}

export function obtenerCategoriaGrupo(grupoId: string) {
  return invoke<GroupCategorySelection | null>("obtener_categoria_grupo", {
    grupo_id: grupoId,
  });
}

export function elegirCuentaGrupo(
  seleccion: GroupAccountSelection,
  monedaGrupo: string,
) {
  return invoke<number>("elegir_cuenta_grupo", {
    seleccion,
    moneda_grupo: monedaGrupo,
  });
}

export function elegirCategoriaGrupo(seleccion: GroupCategorySelection) {
  return invoke<CategoriaDTO>("elegir_categoria_grupo", { seleccion });
}

export function sincronizarGrupos() {
  return invoke<number>("sincronizar_grupos");
}

export function obtenerEstadoSincronizacion() {
  return invoke<SyncStatus>("estado_sincronizacion");
}
