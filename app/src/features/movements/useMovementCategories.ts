"use client";

import { useCallback, useEffect, useState } from "react";
import { listCategories } from "@/services/listCategories";
import { useAuthSession } from "@/features/auth/useAuthSession";
import type { CategoriaDTO } from "@/types/movements";

export function useMovementCategories() {
  const { perfilLocalId, cargando: authCargando } = useAuthSession();
  const [categories, setCategories] = useState<CategoriaDTO[]>([]);
  const [categoriesProfileId, setCategoriesProfileId] = useState<string | null>(null);
  const [loading, setLoading] = useState(true);
  const [error, setError] = useState<string | null>(null);

  const refresh = useCallback(async () => {
    if (!perfilLocalId) {
      return [];
    }
    setLoading(true);
    setError(null);
    try {
      const nextCategories = await listCategories();
      setCategories(nextCategories);
      setCategoriesProfileId(perfilLocalId);
      setError(null);
    } catch (caught: unknown) {
      console.error("No se pudieron cargar las categorías.", caught);
      setCategories([]);
      setCategoriesProfileId(perfilLocalId);
      setError("No se pudieron cargar las categorías.");
    } finally {
      setLoading(false);
    }
  }, [perfilLocalId]);

  useEffect(() => {
    if (authCargando) return;
    if (!perfilLocalId) return;

    let active = true;
    void listCategories()
      .then((nextCategories) => {
        if (active) {
          setCategories(nextCategories);
          setCategoriesProfileId(perfilLocalId);
          setError(null);
        }
      })
      .catch((caught: unknown) => {
        console.error("No se pudieron cargar las categorías.", caught);
        if (active) {
          setCategories([]);
          setCategoriesProfileId(perfilLocalId);
          setError("No se pudieron cargar las categorías.");
        }
      })
      .finally(() => {
        if (active) {
          setCategoriesProfileId(perfilLocalId);
          setLoading(false);
        }
      });
    return () => {
      active = false;
    };
  }, [authCargando, perfilLocalId]);

  return {
    categories:
      !authCargando &&
      perfilLocalId &&
      categoriesProfileId === perfilLocalId
        ? categories
        : [],
    loading:
      authCargando ||
      Boolean(
        perfilLocalId &&
          (loading || categoriesProfileId !== perfilLocalId),
      ),
    error,
    refresh,
  };
}
