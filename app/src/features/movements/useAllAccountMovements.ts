"use client";

import { useCallback, useEffect, useMemo, useState } from "react";
import { useAuthSession } from "@/features/auth/useAuthSession";
import { listMovements } from "@/services/listMovements";
import type { Account } from "@/types/accounts";
import type { MovimientoDTO } from "@/types/movements";

export function useAllAccountMovements(accounts: Account[]) {
  const { perfilLocalId, cargando: authCargando } = useAuthSession();
  const [result, setResult] = useState<{
    key: string;
    history: MovimientoDTO[];
    error: string | null;
  } | null>(null);
  const [revision, setRevision] = useState(0);
  const accountIds = useMemo(
    () => accounts.map((account) => account.id).sort().join("|"),
    [accounts],
  );
  const refresh = useCallback(() => setRevision((value) => value + 1), []);
  const requestKey =
    perfilLocalId && accountIds
      ? `${perfilLocalId}:${accountIds}:${revision}`
      : null;

  useEffect(() => {
    if (authCargando || !requestKey) return;

    let active = true;
    const ids = accountIds.split("|");
    void Promise.all(ids.map((id) => listMovements(id)))
      .then((movements) => {
        if (active) {
          setResult({ key: requestKey, history: movements.flat(), error: null });
        }
      })
      .catch((caught: unknown) => {
        console.error("No se pudo cargar el historial local para sugerencias.", caught);
        if (active) {
          setResult({
            key: requestKey,
            history: [],
            error: "No se pudo cargar el historial local.",
          });
        }
      })

    return () => {
      active = false;
    };
  }, [accountIds, authCargando, requestKey]);

  return {
    history: requestKey && result?.key === requestKey ? result.history : [],
    loading: Boolean(requestKey && result?.key !== requestKey),
    error: requestKey && result?.key === requestKey ? result.error : null,
    refresh,
  };
}
