"use client";

import { Button } from "@/components/global/buttons/Button";
import type {
  BackupOperations,
  BackupSyncDestination,
} from "@/types/backup";

type BackupSyncStatusProps = {
  backup: Pick<BackupOperations, "syncResult" | "syncing">;
  savedDestination: BackupSyncDestination | null;
  lastSyncLabel: string;
  syncPassphrase: string;
  onSyncNow: () => void;
};

export function BackupSyncStatus({
  backup,
  savedDestination,
  lastSyncLabel,
  syncPassphrase,
  onSyncNow,
}: BackupSyncStatusProps) {
  return (
    <div className="backup-sync-status">
      <h3>Estado de sincronización</h3>
      <p>
        La sincronización sólo se ejecuta cuando pulsas “Guardar destino y
        sincronizar” o “Sincronizar ahora”.
      </p>
      <p>Última sincronización exitosa: {lastSyncLabel}</p>
      {!savedDestination && (
        <p className="backup-note" role="status">
          Guarda un destino con “Guardar destino y sincronizar” para habilitar
          “Sincronizar ahora”.
        </p>
      )}
      {backup.syncResult && (
        <div className="backup-report">
          <h4>Reporte de esta sincronización</h4>
          <dl className="backup-counts">
            <div>
              <dt>Enviados</dt>
              <dd>{backup.syncResult.eventos_enviados}</dd>
            </div>
            <div>
              <dt>Recibidos</dt>
              <dd>{backup.syncResult.eventos_recibidos}</dd>
            </div>
            <div>
              <dt>Rechazados</dt>
              <dd>{backup.syncResult.eventos_rechazados.length}</dd>
            </div>
          </dl>
          {backup.syncResult.eventos_rechazados.length > 0 && (
            <ul className="backup-rejected">
              {backup.syncResult.eventos_rechazados.map((event) => (
                <li key={event.id_evento}>
                  <strong>{event.id_evento}</strong>
                  <span>{event.motivo}</span>
                </li>
              ))}
            </ul>
          )}
        </div>
      )}
      <Button
        type="button"
        className="account-secondary"
        disabled={backup.syncing || !savedDestination || !syncPassphrase.trim()}
        onClick={onSyncNow}
      >
        {backup.syncing ? "Sincronizando…" : "Sincronizar ahora"}
      </Button>
    </div>
  );
}
