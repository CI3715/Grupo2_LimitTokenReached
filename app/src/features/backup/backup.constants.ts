export const BACKUP_MESSAGES = {
  destinationLoadError:
    "No se pudo cargar el destino guardado. Configúralo de nuevo.",
  destinationReadLog: "No se pudo leer el destino de sincronización guardado.",
  destinationSaveError: "No se pudo guardar el destino en este dispositivo.",
  destinationSaveLog: "No se pudo guardar el destino de sincronización.",
  destinationPickerError: "No se pudo abrir el selector de destino.",
  destinationPickerLog: "No se pudo abrir el selector del destino de respaldo.",
  androidExportLocationRequired:
    "En Android, toca Examinar para elegir dónde guardar el archivo.",
  androidImportFileRequired:
    "En Android, toca Examinar para seleccionar el archivo y autorizar su lectura.",
  filePickerUnavailable:
    "El selector de archivos solo está disponible en la aplicación instalada. En escritorio también puedes escribir la ruta manualmente.",
  filePickerError: "No se pudo abrir el selector de archivos.",
  filePickerLog: "No se pudo abrir el selector de archivos de respaldo.",
  sshKeyPickerError: "No se pudo abrir el selector de llaves SSH.",
  sshKeyPickerLog: "No se pudo abrir el selector de llaves SSH.",
  folderPickerUnavailable:
    "El selector de carpetas con ruta completa solo está disponible en la aplicación de escritorio. También puedes escribir la ruta manualmente.",
  folderPickerError: "No se pudo abrir el selector de carpetas.",
  folderPickerLog: "No se pudo abrir el selector de carpetas de respaldo.",
  syncCompleted: "Sincronización completada.",
  syncUpToDate: "Sincronización completa: ya se encuentra al día.",
  pickerPathUnavailable: (fileName: string) =>
    `Se seleccionó “${fileName}”, pero el selector no entrega su ruta completa. Escríbela en el campo para continuar.`,
} as const;
