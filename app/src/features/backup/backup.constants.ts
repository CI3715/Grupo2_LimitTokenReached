export const BACKUP_DESTINATION_STORAGE_KEY =
  "cuentas-claras.backup-destination";

export const BACKUP_MESSAGES = {
  destinationLoadError:
    "No se pudo cargar el destino guardado. Configúralo de nuevo.",
  destinationReadLog: "No se pudo leer el destino de sincronización guardado.",
  destinationSaveError: "No se pudo guardar el destino en este dispositivo.",
  destinationSaveLog: "No se pudo guardar el destino de sincronización.",
  syncCompleted: "Sincronización completada.",
  pickerPathUnavailable: (fileName: string) =>
    `Se seleccionó “${fileName}”, pero el selector no entrega su ruta completa. Escríbela en el campo para continuar.`,
} as const;
