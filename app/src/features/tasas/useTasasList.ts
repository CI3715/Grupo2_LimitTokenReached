import { useCallback, useEffect, useState } from "react";
import { deleteRate as deleteRateService } from "@/services/deleteRate";
import { listRateHistory } from "@/services/listRateHistory";
import { TASAS_MESSAGES } from "@/features/tasas/tasas.constants";
import { parseErrorValidacion } from "@/types/error_validacion";
import type { TasaDTO } from "@/types/tasas";

type UseTasasListOptions = {
  date: string;
  refreshTrigger: number;
  onNotice: (notice: string) => void;
};

function errorMessage(error: unknown) {
  const validationError = parseErrorValidacion(error);
  if (validationError) return validationError.mensaje;
  if (typeof error === "string") return error;
  if (
    typeof error === "object" &&
    error !== null &&
    "mensaje" in error &&
    typeof error.mensaje === "string"
  ) {
    return error.mensaje;
  }
  return error instanceof Error
    ? error.message
    : TASAS_MESSAGES.unexpectedError;
}

export function useTasasList({
  date,
  refreshTrigger,
  onNotice,
}: UseTasasListOptions) {
  const [loading, setLoading] = useState(true);
  const [rates, setRates] = useState<TasaDTO[]>([]);
  const [deletingId, setDeletingId] = useState<string | null>(null);
  const [error, setError] = useState("");

  const loadRates = useCallback(async (cutoff: string): Promise<boolean> => {
    setLoading(true);
    setError("");
    try {
      const history = await listRateHistory(cutoff);
      setRates(history);
      return true;
    } catch (loadError) {
      console.error(TASAS_MESSAGES.historyLoadError, loadError);
      setError(errorMessage(loadError));
      return false;
    } finally {
      setLoading(false);
    }
  }, []);

  useEffect(() => {
    const request = window.setTimeout(() => {
      void loadRates(date);
    }, 0);
    return () => window.clearTimeout(request);
  }, [date, loadRates, refreshTrigger]);

  const removeRate = useCallback(
    async (rate: TasaDTO) => {
      if (rate.eliminada) return;
      setDeletingId(rate.id);
      setError("");
      onNotice("");
      try {
        await deleteRateService(rate.id);
        const historyUpdated = await loadRates(date);
        onNotice(
          historyUpdated
            ? TASAS_MESSAGES.rateDeleted
            : TASAS_MESSAGES.rateDeletedHistoryError,
        );
      } catch (deleteError) {
        console.error(TASAS_MESSAGES.deleteError, deleteError);
        setError(errorMessage(deleteError));
      } finally {
        setDeletingId(null);
      }
    },
    [date, loadRates, onNotice],
  );

  return { rates, loading, deletingId, error, removeRate };
}
