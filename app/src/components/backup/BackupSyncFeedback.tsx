"use client";

import type { DeviceSyncFormValues } from "@/types/schemas";

type BackupSyncFeedbackProps = {
  selectedMode: DeviceSyncFormValues["tipo"];
  pickerNotice: string;
  syncNotice: string;
  syncError: string;
};

export function BackupSyncFeedback({
  selectedMode,
  pickerNotice,
  syncNotice,
  syncError,
}: BackupSyncFeedbackProps) {
  const showSshHint =
    syncError.toLowerCase().includes("llave ssh") && selectedMode === "git";

  return (
    <>
      {pickerNotice && (
        <p className="backup-note" role="status">
          {pickerNotice}
        </p>
      )}
      {syncNotice && (
        <p className="backup-note" role="status">
          {syncNotice}
        </p>
      )}
      {syncError && (
        <div className="backup-error-panel" role="alert">
          <p>{syncError}</p>
          {showSshHint && (
            <p>
              Revisa que la llave SSH elegida sea la correcta y que su frase de
              paso coincida. La frase de paso de sincronización se conserva para
              el reintento.
            </p>
          )}
        </div>
      )}
    </>
  );
}
