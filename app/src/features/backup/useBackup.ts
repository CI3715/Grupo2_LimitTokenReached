"use client";

import {
  exportBackup,
  importBackup,
  syncBackupDestination,
} from "@/services/backup";
import type {
  BackupSyncDestination,
  DeviceSyncResponse,
  ExportBackupResponse,
  ImportBackupResponse,
} from "@/types/backup";
import { useCallback, useState } from "react";

export function backupErrorMessage(error: unknown) {
  if (
    typeof error === "object" &&
    error !== null &&
    "codigo" in error &&
    typeof error.codigo === "string"
  ) {
    if (error.codigo === "FraseDemasiadoCorta")
      return "La frase de paso debe tener al menos 12 caracteres.";
    return backupErrorMessage(error.codigo);
  }
  const message =
    typeof error === "string"
      ? error
      : error instanceof Error
        ? error.message
        : "";
  const normalized = message.toLocaleLowerCase("es");

  if (
    normalized.includes("frase de paso incorrecta") ||
    normalized.includes("fraseincorrectaoarchivodanado")
  ) {
    return "La frase de paso no es correcta o el archivo está dañado.";
  }
  if (
    normalized.includes("no se pudo llegar al repositorio") ||
    normalized.includes("no se pudo llegar a la carpeta") ||
    normalized.includes("destinoinaccesibleosinconexion")
  ) {
    return "No se pudo acceder al destino. Comprueba la ruta y vuelve a intentarlo.";
  }
  if (
    normalized.includes("acceso denegado") ||
    normalized.includes("os error 5") ||
    normalized.includes("permission denied")
  ) {
    return "No se pudo escribir en esa ubicación. Comprueba que sea una carpeta y que tengas permiso para guardar allí.";
  }
  if (
    normalized.includes("llave ssh") ||
    normalized.includes("credenciales") ||
    normalized.includes("credencialesgitinvalidas")
  ) {
    return "Git no pudo autenticar con la llave SSH de este perfil. Revisa la llave y su frase de paso y vuelve a sincronizar.";
  }
  if (
    normalized.includes("configura un repositorio git") ||
    normalized.includes("destinonoconfigurado")
  ) {
    return "Configura un repositorio Git para este perfil antes de sincronizar.";
  }
  if (
    normalized.includes("versión de formato no soportada") ||
    normalized.includes("versionformatonosoportada")
  ) {
    return "La versión del archivo no es compatible con esta aplicación.";
  }
  if (
    normalized.includes("evento con identificador repetido") ||
    normalized.includes("eventoconflictocontenido")
  ) {
    return "Hay un evento con identificador repetido y contenido diferente.";
  }
  return "No se pudo completar la operación. Inténtalo nuevamente.";
}

export function useBackup() {
  const [exportResult, setExportResult] = useState<ExportBackupResponse | null>(
    null,
  );
  const [importResult, setImportResult] = useState<ImportBackupResponse | null>(
    null,
  );
  const [syncResult, setSyncResult] = useState<DeviceSyncResponse | null>(null);
  const [exportError, setExportError] = useState("");
  const [importError, setImportError] = useState("");
  const [syncError, setSyncError] = useState("");
  const [exporting, setExporting] = useState(false);
  const [importing, setImporting] = useState(false);
  const [syncing, setSyncing] = useState(false);

  const exportar = useCallback(
    async (datos: {
      ruta_destino: string;
      frase_de_paso: string | null;
      cifrar: boolean;
    }) => {
      setExporting(true);
      setExportError("");
      setExportResult(null);
      try {
        const result = await exportBackup(datos);
        setExportResult(result);
        return true;
      } catch (error: unknown) {
        console.error("No se pudo exportar la copia de seguridad.", error);
        setExportError(backupErrorMessage(error));
        return false;
      } finally {
        setExporting(false);
      }
    },
    [],
  );

  const importar = useCallback(
    async (datos: { ruta_archivo: string; frase_de_paso: string }) => {
      setImporting(true);
      setImportError("");
      setImportResult(null);
      try {
        const result = await importBackup(datos);
        setImportResult(result);
        return true;
      } catch (error: unknown) {
        console.error("No se pudo importar la copia de seguridad.", error);
        setImportError(backupErrorMessage(error));
        return false;
      } finally {
        setImporting(false);
      }
    },
    [],
  );

  const sincronizar = useCallback(
    async (destino: BackupSyncDestination, frase: string) => {
      setSyncing(true);
      setSyncError("");
      try {
        const result = await syncBackupDestination(destino, frase);
        setSyncResult(result);
        return result;
      } catch (error: unknown) {
        console.error("No se pudo sincronizar el destino de respaldo.", error);
        setSyncError(backupErrorMessage(error));
        return null;
      } finally {
        setSyncing(false);
      }
    },
    [],
  );

  return {
    exportResult,
    importResult,
    syncResult,
    exportError,
    importError,
    syncError,
    exporting,
    importing,
    syncing,
    exportar,
    importar,
    sincronizar,
  };
}
