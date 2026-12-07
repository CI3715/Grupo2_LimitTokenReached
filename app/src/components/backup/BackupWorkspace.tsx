import { BackupExportSection } from "@/components/backup/BackupExportSection";
import { BackupImportSection } from "@/components/backup/BackupImportSection";
import { BackupSyncSection } from "@/components/backup/BackupSyncSection";
import type { BackupWorkspaceModel } from "@/types/backup";

export function BackupWorkspace({ model }: { model: BackupWorkspaceModel }) {
  const { backup } = model;

  return (
    <div className="backup-sections">
      <BackupExportSection
        backup={backup}
        onExport={model.exportar}
      />
      <BackupImportSection
        backup={backup}
        pickerNotice={model.pickerNotice}
        choosePath={model.choosePath}
        onImport={model.importar}
      />
      <BackupSyncSection
        backup={backup}
        pickerNotice={model.pickerNotice}
        syncNotice={model.syncNotice}
        savedDestination={model.savedDestination}
        lastSyncLabel={model.lastSyncLabel}
        choosePath={model.choosePath}
        onSync={model.sincronizar}
        onSyncNow={model.sincronizarAhora}
      />
    </div>
  );
}
