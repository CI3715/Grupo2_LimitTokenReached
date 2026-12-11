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
        pickerNotice={model.exportPickerNotice}
        selectDirectory={model.selectExportDestination}
        onExport={model.exportar}
      />
      <BackupImportSection
        backup={backup}
        pickerNotice={model.pickerNotice}
        selectImportFile={model.selectImportFile}
        onImport={model.importar}
      />
      <BackupSyncSection
        backup={backup}
        pickerNotice={model.pickerNotice}
        syncNotice={model.syncNotice}
        savedDestination={model.savedDestination}
        lastSyncLabel={model.lastSyncLabel}
        choosePath={model.choosePath}
        selectSshKey={model.selectSshKey}
        onSync={model.sincronizar}
        onSyncNow={model.sincronizarAhora}
      />
    </div>
  );
}
