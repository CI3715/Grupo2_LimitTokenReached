export const TASAS_NOTICE_DURATION_MS = 10_000;

export const TASAS_MESSAGES = {
  currenciesLoadError: "No se pudo cargar el catálogo de monedas.",
  historyLoadError: "No se pudo cargar el historial de tasas.",
  deleteError: "No se pudo eliminar la tasa.",
  rateRegistered: "Tasa registrada y agregada al historial.",
  rateDeleted: "Tasa eliminada; su registro se conserva en el historial.",
  rateDeletedHistoryError:
    "Tasa eliminada, pero no se pudo actualizar el historial.",
  unexpectedError: "Ocurrió un error inesperado.",
} as const;
