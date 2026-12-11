"use client";

import { DashboardShell } from "@/components/accounts/DashboardShell";
import { BackupWorkspace } from "@/components/backup/BackupWorkspace";
import { useBackupWorkspace } from "@/features/backup/useBackupWorkspace";
import { useAuthSession } from "@/features/auth/useAuthSession";
import "./respaldo.css";

export default function BackupPage() {
  const { usuario, perfilLocalId } = useAuthSession();

  return (
    <DashboardShell
      pageClassName="backup-page"
      active="backup"
      sesionActiva={Boolean(usuario)}
    >
      <header className="accounts-header">
        <div>
          <p className="breadcrumb">
            Sistema <span>/</span> Respaldo
          </p>
          <h1>Respaldo</h1>
          <p>
            Guarda copias de seguridad y sincroniza tus cambios locales en otros dispositivos
          </p>
        </div>
      </header>
      <BackupWorkspaceForProfile
        key={perfilLocalId ?? "sin-perfil"}
        perfilLocalId={perfilLocalId}
      />
    </DashboardShell>
  );
}

function BackupWorkspaceForProfile({
  perfilLocalId,
}: {
  perfilLocalId: string | null;
}) {
  // La clave de este componente cambia con el perfil: al cambiar de perfil se
  // remontan el destino cargado, los formularios y el reporte de sincronización.
  const backupWorkspace = useBackupWorkspace(perfilLocalId);

  return <BackupWorkspace model={backupWorkspace} />;
}
