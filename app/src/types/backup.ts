import type {
  DeviceSyncFormValues,
  ExportBackupFormValues,
  ImportBackupFormValues,
} from "@/types/schemas";

export type RejectedBackupEvent = {
  id_evento: string;
  motivo: string;
};

export type ImportBackupReport = {
  eventos_nuevos: number;
  eventos_ya_existentes: number;
  eventos_rechazados: RejectedBackupEvent[];
  fecha_ultima_sincronizacion: string;
};

export type ImportBackupResponse = {
  exitoso: boolean;
  reporte: ImportBackupReport;
};

export type ExportBackupResponse = {
  exitoso: boolean;
  ruta_archivo: string;
  cantidad_eventos: number;
};

export type DeviceSyncResponse = {
  exitoso: boolean;
  eventos_enviados: number;
  eventos_recibidos: number;
  eventos_rechazados: RejectedBackupEvent[];
  fecha_ultima_sync: string;
};

export type BackupSyncDestination =
  | { tipo: "carpeta"; ruta_o_url: string }
  | {
      tipo: "git";
      ruta_o_url: string;
      ruta_llave_ssh?: string;
      tiene_frase_llave?: boolean;
    };

export type BackupDestinationConfig = {
  tipo: "carpeta" | "git";
  ruta_o_url: string;
  ruta_llave_ssh?: string | null;
  frase_llave_ssh?: string | null;
};

export type BackupOperations = {
  exportResult: ExportBackupResponse | null;
  importResult: ImportBackupResponse | null;
  syncResult: DeviceSyncResponse | null;
  exportError: string;
  importError: string;
  syncError: string;
  exporting: boolean;
  importing: boolean;
  syncing: boolean;
  exportar: (datos: {
    ruta_destino: string;
    frase_de_paso: string | null;
    cifrar: boolean;
  }) => Promise<boolean>;
  importar: (datos: {
    ruta_archivo: string;
    frase_de_paso: string;
  }) => Promise<boolean>;
  sincronizar: (
    destino: BackupSyncDestination,
    frase: string,
  ) => Promise<DeviceSyncResponse | null>;
};

export type BackupWorkspaceModel = {
  backup: BackupOperations;
  exportPickerNotice: string;
  pickerNotice: string;
  syncNotice: string;
  savedDestination: BackupSyncDestination | null;
  lastSyncLabel: string;
  choosePath: (
    file: File | undefined,
    setValue: (path: string) => void,
  ) => void;
  selectExportDestination: () => Promise<string | null>;
  selectImportFile: () => Promise<string | null>;
  selectSshKey: () => Promise<string | null>;
  exportar: (values: ExportBackupFormValues) => Promise<boolean>;
  importar: (values: ImportBackupFormValues) => Promise<boolean>;
  sincronizar: (values: DeviceSyncFormValues) => Promise<boolean>;
  sincronizarAhora: (
    destination: BackupSyncDestination,
    passphrase: string,
  ) => Promise<boolean>;
};
