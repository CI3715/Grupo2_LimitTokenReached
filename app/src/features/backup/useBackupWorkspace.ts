"use client";

import { useCallback, useEffect, useState } from "react";
import { isTauri } from "@tauri-apps/api/core";
import { open } from "@tauri-apps/plugin-dialog";
import { useBackup } from "@/features/backup/useBackup";
import {
  BACKUP_DESTINATION_STORAGE_KEY,
  BACKUP_MESSAGES,
} from "@/features/backup/backup.constants";
import type {
  BackupSyncDestination,
  BackupWorkspaceModel,
} from "@/types/backup";
import type {
  DeviceSyncFormValues,
  ExportBackupFormValues,
  ImportBackupFormValues,
} from "@/types/schemas";

function exportDestinationPath(destination: string) {
  const path = destination.trim();
  if (/\.ccbak$/i.test(path)) return path;

  const directory = path.replace(/[\\/]+$/, "");
  const separator = path.includes("\\") ? "\\" : "/";
  return `${directory}${separator}respaldo.ccbak`;
}

function isBackupSyncDestination(value: unknown): value is BackupSyncDestination {
  return (
    typeof value === "object" &&
    value !== null &&
    "tipo" in value &&
    (value.tipo === "carpeta" || value.tipo === "git") &&
    "ruta_o_url" in value &&
    typeof value.ruta_o_url === "string"
  );
}

function filePath(file: File | undefined) {
  if (!file || !("path" in file)) return "";
  const path = file.path;
  return typeof path === "string" ? path : "";
}

function formattedDate(value: string) {
  const date = new Date(value);
  return Number.isNaN(date.getTime())
    ? value
    : new Intl.DateTimeFormat("es-VE", {
        dateStyle: "medium",
        timeStyle: "short",
      }).format(date);
}

export function useBackupWorkspace(): BackupWorkspaceModel {
  const backup = useBackup();
  const {
    exportar: exportBackupAction,
    importar: importBackupAction,
    sincronizar: syncBackupAction,
    syncResult,
  } = backup;
  const [pickerNotice, setPickerNotice] = useState("");
  const [exportPickerNotice, setExportPickerNotice] = useState("");
  const [syncNotice, setSyncNotice] = useState("");
  const [savedDestination, setSavedDestination] =
    useState<BackupSyncDestination | null>(null);

  useEffect(() => {
    void Promise.resolve().then(() => {
      try {
        const stored = window.localStorage.getItem(
          BACKUP_DESTINATION_STORAGE_KEY,
        );
        if (!stored) return;
        const config: unknown = JSON.parse(stored);
        if (isBackupSyncDestination(config)) setSavedDestination(config);
      } catch (error: unknown) {
        console.error(BACKUP_MESSAGES.destinationReadLog, error);
        setSyncNotice(BACKUP_MESSAGES.destinationLoadError);
      }
    });
  }, []);

  const choosePath = useCallback(
    (file: File | undefined, setValue: (path: string) => void) => {
      const path = filePath(file);
      if (path) {
        setValue(path);
        setPickerNotice("");
      } else if (file) {
        setPickerNotice(BACKUP_MESSAGES.pickerPathUnavailable(file.name));
      }
    },
    [],
  );

  const selectImportFile = useCallback(async () => {
    setPickerNotice("");
    if (!isTauri()) {
      setPickerNotice(BACKUP_MESSAGES.filePickerUnavailable);
      return null;
    }

    try {
      const selected = await open({
        multiple: false,
        directory: false,
        filters: [
          {
            name: "Copia de seguridad",
            extensions: ["ccbak"],
          },
        ],
      });
      return typeof selected === "string" ? selected : null;
    } catch (error: unknown) {
      console.error(BACKUP_MESSAGES.filePickerLog, error);
      setPickerNotice(BACKUP_MESSAGES.filePickerError);
      return null;
    }
  }, []);

  const selectExportDirectory = useCallback(async () => {
    setExportPickerNotice("");
    if (!isTauri()) {
      setExportPickerNotice(BACKUP_MESSAGES.folderPickerUnavailable);
      return null;
    }

    try {
      const selected = await open({
        multiple: false,
        directory: true,
      });
      return typeof selected === "string" ? selected : null;
    } catch (error: unknown) {
      console.error(BACKUP_MESSAGES.folderPickerLog, error);
      setExportPickerNotice(BACKUP_MESSAGES.folderPickerError);
      return null;
    }
  }, []);

  const exportar = useCallback(
    (values: ExportBackupFormValues) =>
      exportBackupAction({
        ruta_destino: exportDestinationPath(values.ruta_destino),
        cifrar: values.cifrar,
        frase_de_paso: values.cifrar ? values.frase_de_paso : null,
      }),
    [exportBackupAction],
  );

  const importar = useCallback(
    (values: ImportBackupFormValues) => importBackupAction(values),
    [importBackupAction],
  );

  const sincronizarAhora = useCallback(
    async (destination: BackupSyncDestination, passphrase: string) => {
      const successful = await syncBackupAction(destination, passphrase);
      setSyncNotice(successful ? BACKUP_MESSAGES.syncCompleted : "");
      return successful;
    },
    [syncBackupAction],
  );

  const sincronizar = useCallback(
    async (values: DeviceSyncFormValues) => {
      setSyncNotice("");
      const config: BackupSyncDestination = {
        tipo: values.tipo,
        ruta_o_url: values.ruta_o_url,
      };
      try {
        window.localStorage.setItem(
          BACKUP_DESTINATION_STORAGE_KEY,
          JSON.stringify(config),
        );
        setSavedDestination(config);
      } catch (error: unknown) {
        console.error(BACKUP_MESSAGES.destinationSaveLog, error);
        setSyncNotice(BACKUP_MESSAGES.destinationSaveError);
        return false;
      }

      return sincronizarAhora(config, values.frase_de_paso);
    },
    [sincronizarAhora],
  );

  return {
    backup,
    exportPickerNotice,
    pickerNotice,
    syncNotice,
    savedDestination,
    lastSyncLabel: syncResult
      ? formattedDate(syncResult.fecha_ultima_sync)
      : "sin registros en esta sesión",
    choosePath,
    selectExportDirectory,
    selectImportFile,
    exportar,
    importar,
    sincronizar,
    sincronizarAhora,
  };
}
