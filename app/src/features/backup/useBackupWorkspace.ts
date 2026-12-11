"use client";

import { useCallback, useEffect, useState } from "react";
import { isTauri } from "@tauri-apps/api/core";
import { open, save } from "@tauri-apps/plugin-dialog";
import { useBackup } from "@/features/backup/useBackup";
import { BACKUP_MESSAGES } from "@/features/backup/backup.constants";
import {
  loadBackupDestination,
  saveBackupDestination,
} from "@/services/backup";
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
  if (!path || /^content:\/\//i.test(path) || /\.ccbak$/i.test(path)) {
    return path;
  }

  const directory = path.replace(/[\\/]+$/, "");
  const separator = path.includes("\\") ? "\\" : "/";
  return `${directory}${separator}respaldo.ccbak`;
}

function isAndroidTauri() {
  return (
    isTauri() &&
    typeof navigator !== "undefined" &&
    /Android/i.test(navigator.userAgent)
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

function destinationErrorMessage(error: unknown) {
  if (typeof error === "string" && error.trim()) return error;
  if (error instanceof Error && error.message) return error.message;
  return BACKUP_MESSAGES.destinationSaveError;
}

export function useBackupWorkspace(
  perfilLocalId: string | null,
): BackupWorkspaceModel {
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
    if (!perfilLocalId) return;

    let activo = true;
    void loadBackupDestination()
      .then((destino) => {
        if (activo) setSavedDestination(destino);
      })
      .catch((error: unknown) => {
        console.error(BACKUP_MESSAGES.destinationReadLog, error);
        if (activo) setSyncNotice(BACKUP_MESSAGES.destinationLoadError);
      });
    return () => {
      activo = false;
    };
  }, [perfilLocalId]);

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

  const selectExportDestination = useCallback(async () => {
    setExportPickerNotice("");
    if (!isTauri()) {
      setExportPickerNotice(BACKUP_MESSAGES.folderPickerUnavailable);
      return null;
    }

    try {
      if (isAndroidTauri()) {
        const selected = await save({
          defaultPath: "respaldo.ccbak",
          filters: [
            {
              name: "Copia de seguridad",
              extensions: ["ccbak"],
            },
          ],
        });
        return typeof selected === "string" ? selected : null;
      }

      const selected = await open({
        multiple: false,
        directory: true,
      });
      return typeof selected === "string" ? selected : null;
    } catch (error: unknown) {
      console.error(BACKUP_MESSAGES.destinationPickerLog, error);
      setExportPickerNotice(
        isAndroidTauri()
          ? BACKUP_MESSAGES.destinationPickerError
          : BACKUP_MESSAGES.folderPickerError,
      );
      return null;
    }
  }, []);

  const selectSshKey = useCallback(async () => {
    setPickerNotice("");
    if (!isTauri()) {
      setPickerNotice(BACKUP_MESSAGES.filePickerUnavailable);
      return null;
    }

    try {
      const selected = await open({
        multiple: false,
        directory: false,
        title: "Elegir llave SSH privada",
      });
      return typeof selected === "string" ? selected : null;
    } catch (error: unknown) {
      console.error(BACKUP_MESSAGES.sshKeyPickerLog, error);
      setPickerNotice(BACKUP_MESSAGES.sshKeyPickerError);
      return null;
    }
  }, []);

  const exportar = useCallback(
    async (values: ExportBackupFormValues) => {
      const rutaDestino = exportDestinationPath(values.ruta_destino);
      if (isAndroidTauri() && !/^content:\/\//i.test(rutaDestino)) {
        setExportPickerNotice(BACKUP_MESSAGES.androidExportLocationRequired);
        return false;
      }
      setExportPickerNotice("");
      return exportBackupAction({
        ruta_destino: rutaDestino,
        cifrar: values.cifrar,
        frase_de_paso: values.cifrar ? values.frase_de_paso : null,
      });
    },
    [exportBackupAction],
  );

  const importar = useCallback(
    (values: ImportBackupFormValues) => {
      if (
        isAndroidTauri() &&
        !/^content:\/\//i.test(values.ruta_archivo.trim())
      ) {
        setPickerNotice(BACKUP_MESSAGES.androidImportFileRequired);
        return Promise.resolve(false);
      }
      setPickerNotice("");
      return importBackupAction(values);
    },
    [importBackupAction],
  );

  const sincronizarAhora = useCallback(
    async (destination: BackupSyncDestination, passphrase: string) => {
      const result = await syncBackupAction(destination, passphrase);
      if (!result) {
        setSyncNotice("");
        return false;
      }

      const alDia =
        result.eventos_enviados === 0 &&
        result.eventos_recibidos === 0 &&
        result.eventos_rechazados.length === 0;
      setSyncNotice(
        alDia ? BACKUP_MESSAGES.syncUpToDate : BACKUP_MESSAGES.syncCompleted,
      );
      return true;
    },
    [syncBackupAction],
  );

  const sincronizar = useCallback(
    async (values: DeviceSyncFormValues) => {
      setSyncNotice("");
      const esGit = values.tipo === "git";
      let configuracion: BackupSyncDestination;

      try {
        configuracion = await saveBackupDestination({
          tipo: values.tipo,
          ruta_o_url: values.ruta_o_url.trim(),
          ruta_llave_ssh: esGit ? values.ruta_llave_ssh.trim() : null,
          frase_llave_ssh: esGit ? values.frase_llave_ssh.trim() : null,
        });
        if (perfilLocalId) {
          setSavedDestination(configuracion);
        }
      } catch (error: unknown) {
        console.error(BACKUP_MESSAGES.destinationSaveLog, error);
        setSyncNotice(destinationErrorMessage(error));
        return false;
      }

      return sincronizarAhora(configuracion, values.frase_de_paso);
    },
    [perfilLocalId, sincronizarAhora],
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
    selectExportDestination,
    selectImportFile,
    selectSshKey,
    exportar,
    importar,
    sincronizar,
    sincronizarAhora,
  };
}
