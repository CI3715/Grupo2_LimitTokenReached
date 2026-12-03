"use client";

import { useCallback, useEffect, useState } from "react";
import { listMovements } from "@/services/listMovements";
import { useAuthSession } from "@/features/auth/useAuthSession";
import type { MovimientoDTO } from "@/types/movements";

export function useAccountMovements(accountId: string | null) {
  const { perfilLocalId, cargando: authCargando } = useAuthSession();
  const [movements, setMovements] = useState<MovimientoDTO[]>([]);
  const [movementsOwnerKey, setMovementsOwnerKey] = useState<string | null>(null);
  const [error, setError] = useState<string | null>(null);
  const ownerKey =
    perfilLocalId && accountId ? `${perfilLocalId}:${accountId}` : null;

  const refresh = useCallback(async () => {
    if (!accountId || !perfilLocalId) {
      setMovements([]);
      setMovementsOwnerKey(null);
      return [];
    }

    try {
      setError(null);
      const nextMovements = await listMovements(accountId);
      setMovements(nextMovements);
      setMovementsOwnerKey(`${perfilLocalId}:${accountId}`);
      return nextMovements;
    } catch (error: unknown) {
      console.error("No se pudieron cargar los movimientos de la cuenta.", error);
      setError("No se pudieron cargar los movimientos de la cuenta.");
      throw error;
    }
  }, [accountId, perfilLocalId]);

  useEffect(() => {
    if (authCargando) return;
    let active = true;
    async function loadMovements() {
      if (!accountId || !perfilLocalId) return;

      try {
        setError(null);
        const nextMovements = await listMovements(accountId);
        if (active) {
          setMovements(nextMovements);
          setMovementsOwnerKey(`${perfilLocalId}:${accountId}`);
        }
      } catch (error: unknown) {
        console.error("No se pudieron cargar los movimientos de la cuenta.", error);
        if (active) setError("No se pudieron cargar los movimientos de la cuenta.");
      }
    }

    void loadMovements();
    return () => {
      active = false;
    };
  }, [accountId, authCargando, perfilLocalId]);

  return {
    movements:
      !authCargando && movementsOwnerKey === ownerKey ? movements : [],
    error,
    refresh,
  };
}
