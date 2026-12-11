"use client";

import { useCallback, useEffect, useState } from "react";
import {
  archiveCategory,
  categoryHasUsage,
  deleteCategory,
  renameCategory,
  unarchiveCategory,
} from "@/services/manageCategories";
import { createCategory as createCategoryService } from "@/services/createCategory";
import { listCategoriesIncludingArchived } from "@/services/listCategories";
import {
  errorText,
  type ArchivarCategoriaRequest,
  type CrearCategoriaRequest,
  type DesarchivarCategoriaRequest,
  type EliminarCategoriaRequest,
  type RenombrarCategoriaRequest,
} from "@/types/categories";
import type { CategoriaDTO } from "@/types/movements";

export function useCategoryManagement(
  perfilLocalId: string | null,
  authCargando: boolean,
) {
  const [categories, setCategories] = useState<CategoriaDTO[]>([]);
  const [loadedProfile, setLoadedProfile] = useState<string | null>(null);
  const [loading, setLoading] = useState(true);
  const [busy, setBusy] = useState(false);
  const [error, setError] = useState("");
  const [notice, setNotice] = useState("");

  const load = useCallback(async () => {
    if (!perfilLocalId) return;
    setLoading(true);
    setError("");
    try {
      const result = await listCategoriesIncludingArchived();
      setCategories(result);
      setLoadedProfile(perfilLocalId);
    } catch (caught: unknown) {
      console.error("No se pudieron cargar las categorías.", caught);
      setCategories([]);
      setLoadedProfile(perfilLocalId);
      setError("No se pudieron cargar las categorías: " + errorText(caught));
    } finally {
      setLoading(false);
    }
  }, [perfilLocalId]);

  useEffect(() => {
    if (authCargando || !perfilLocalId) return;
    const request = window.setTimeout(() => void load(), 0);
    return () => window.clearTimeout(request);
  }, [authCargando, load, perfilLocalId]);

  async function create(request: CrearCategoriaRequest): Promise<boolean> {
    if (busy || !request.nombre.trim()) return false;
    setBusy(true);
    setError("");
    setNotice("");
    try {
      await createCategoryService({
        ...request,
        nombre: request.nombre.trim(),
      });
      setNotice("Categoría creada correctamente.");
      await load();
      return true;
    } catch (caught: unknown) {
      console.error("No se pudo crear la categoría.", caught);
      setError("No se pudo crear la categoría: " + errorText(caught));
      return false;
    } finally {
      setBusy(false);
    }
  }

  async function rename(
    category: CategoriaDTO,
    newName: string,
  ): Promise<boolean> {
    if (busy || !newName.trim()) return false;
    setBusy(true);
    setError("");
    setNotice("");
    try {
      const request: RenombrarCategoriaRequest = {
        categoria_id: category.id,
        nuevo_nombre: newName.trim(),
      };
      await renameCategory(request);
      setNotice("Nombre actualizado.");
      await load();
      return true;
    } catch (caught: unknown) {
      console.error("No se pudo renombrar la categoría.", caught);
      setError("No se pudo renombrar la categoría: " + errorText(caught));
      return false;
    } finally {
      setBusy(false);
    }
  }

  async function archive(category: CategoriaDTO): Promise<void> {
    if (busy) return;
    setBusy(true);
    setError("");
    setNotice("");
    try {
      const request: ArchivarCategoriaRequest = {
        categoria_id: category.id,
      };
      await archiveCategory(request);
      setNotice(`«${category.nombre}» fue archivada.`);
      await load();
    } catch (caught: unknown) {
      console.error("No se pudo archivar la categoría.", caught);
      setError("No se pudo archivar la categoría: " + errorText(caught));
    } finally {
      setBusy(false);
    }
  }

  async function unarchive(category: CategoriaDTO): Promise<void> {
    if (busy) return;
    setBusy(true);
    setError("");
    setNotice("");
    try {
      const request: DesarchivarCategoriaRequest = {
        categoria_id: category.id,
      };
      await unarchiveCategory(request);
      setNotice(`«${category.nombre}» fue desarchivada.`);
      await load();
    } catch (caught: unknown) {
      console.error("No se pudo desarchivar la categoría.", caught);
      setError("No se pudo desarchivar la categoría: " + errorText(caught));
    } finally {
      setBusy(false);
    }
  }

  async function remove(category: CategoriaDTO): Promise<void> {
    if (busy) return;
    setBusy(true);
    setError("");
    setNotice("");
    try {
      const request: EliminarCategoriaRequest = {
        categoria_id: category.id,
      };
      await deleteCategory(request);
      setNotice(`«${category.nombre}» fue eliminada.`);
      await load();
    } catch (caught: unknown) {
      console.error("No se pudo eliminar la categoría.", caught);
      setError(
        `No se pudo eliminar «${category.nombre}». Si tiene movimientos o historial asociado, archívala en su lugar. ${errorText(caught)}`,
      );
    } finally {
      setBusy(false);
    }
  }

  async function checkUsage(category: CategoriaDTO): Promise<boolean | null> {
    if (busy) return null;
    setBusy(true);
    setError("");
    setNotice("");
    try {
      return await categoryHasUsage({ categoria_id: category.id });
    } catch (caught: unknown) {
      console.error("No se pudo verificar el uso de la categoría.", caught);
      setError(
        `No se pudo verificar si «${category.nombre}» puede eliminarse: ${errorText(caught)}`,
      );
      return null;
    } finally {
      setBusy(false);
    }
  }

  return {
    categories,
    loading,
    busy,
    error,
    notice,
    dataIsCurrent: Boolean(perfilLocalId && loadedProfile === perfilLocalId),
    load,
    create,
    rename,
    archive,
    unarchive,
    remove,
    checkUsage,
  };
}
