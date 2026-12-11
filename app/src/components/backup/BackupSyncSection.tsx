"use client";

import { FormProvider } from "react-hook-form";
import { Button } from "@/components/global/buttons/Button";
import { BackupSyncDestinationFields } from "@/components/backup/BackupSyncDestinationFields";
import { BackupSyncFeedback } from "@/components/backup/BackupSyncFeedback";
import { BackupSyncStatus } from "@/components/backup/BackupSyncStatus";
import { useBackupSyncForm } from "@/components/backup/useBackupSyncForm";
import type {
  BackupOperations,
  BackupSyncDestination,
} from "@/types/backup";
import type { DeviceSyncFormValues } from "@/types/schemas";

type BackupSyncSectionProps = {
  backup: Pick<BackupOperations, "syncResult" | "syncError" | "syncing">;
  pickerNotice: string;
  syncNotice: string;
  savedDestination: BackupSyncDestination | null;
  lastSyncLabel: string;
  choosePath: (
    file: File | undefined,
    setValue: (path: string) => void,
  ) => void;
  selectSshKey: () => Promise<string | null>;
  onSync: (values: DeviceSyncFormValues) => Promise<boolean>;
  onSyncNow: (
    destination: BackupSyncDestination,
    passphrase: string,
  ) => Promise<boolean>;
};

export function BackupSyncSection({
  backup,
  pickerNotice,
  syncNotice,
  savedDestination,
  lastSyncLabel,
  choosePath,
  selectSshKey,
  onSync,
  onSyncNow,
}: BackupSyncSectionProps) {
  const {
    form,
    selectedMode,
    syncPassphrase,
    chooseSshKey,
    submit,
    synchronizeNow,
  } = useBackupSyncForm({ savedDestination, selectSshKey, onSync, onSyncNow });

  return (
    <section className="backup-panel" aria-labelledby="backup-sync-title">
      <div className="backup-panel-heading">
        <span className="backup-icon" aria-hidden="true">
          ⇄
        </span>
        <div>
          <h2 id="backup-sync-title">Sincronización de dispositivos</h2>
          <p>Comparte cambios entre dispositivos mediante un destino común.</p>
        </div>
      </div>
      <FormProvider {...form}>
        <form className="backup-form form-stack" onSubmit={submit}>
          <BackupSyncDestinationFields
            selectedMode={selectedMode}
            savedDestination={savedDestination}
            choosePath={choosePath}
            onChooseSshKey={() => void chooseSshKey()}
          />
          <BackupSyncFeedback
            selectedMode={selectedMode}
            pickerNotice={pickerNotice}
            syncNotice={syncNotice}
            syncError={backup.syncError}
          />
          <Button
            className="account-primary"
            type="submit"
            disabled={backup.syncing}
          >
            {backup.syncing ? "Sincronizando…" : "Guardar destino y sincronizar"}
          </Button>
        </form>
      </FormProvider>
      <BackupSyncStatus
        backup={backup}
        savedDestination={savedDestination}
        lastSyncLabel={lastSyncLabel}
        syncPassphrase={syncPassphrase}
        onSyncNow={synchronizeNow}
      />
    </section>
  );
}
