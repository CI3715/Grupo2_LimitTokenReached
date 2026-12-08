"use client";

import { useEffect, useRef } from "react";
import { zodResolver } from "@hookform/resolvers/zod";
import { FormProvider, useForm, useWatch } from "react-hook-form";
import { Button } from "@/components/global/buttons/Button";
import { FormField } from "@/components/forms/FormField";
import type {
  BackupOperations,
  BackupSyncDestination,
} from "@/types/backup";
import {
  deviceSyncSchema,
  type DeviceSyncFormValues,
} from "@/types/schemas";

type BackupSyncSectionProps = {
  backup: Pick<
    BackupOperations,
    "syncResult" | "syncError" | "syncing"
  >;
  pickerNotice: string;
  syncNotice: string;
  savedDestination: BackupSyncDestination | null;
  lastSyncLabel: string;
  choosePath: (
    file: File | undefined,
    setValue: (path: string) => void,
  ) => void;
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
  onSync,
  onSyncNow,
}: BackupSyncSectionProps) {
  const syncForm = useForm<DeviceSyncFormValues>({
    resolver: zodResolver(deviceSyncSchema),
    defaultValues: {
      tipo: "carpeta",
      ruta_o_url: "",
      frase_de_paso: "",
    },
  });
  const selectedMode = useWatch({ control: syncForm.control, name: "tipo" });
  const syncDestination = useWatch({
    control: syncForm.control,
    name: "ruta_o_url",
  });
  const syncPassphrase = useWatch({
    control: syncForm.control,
    name: "frase_de_paso",
  });
  const folderPicker = useRef<HTMLInputElement>(null);

  useEffect(() => {
    if (!savedDestination) return;
    syncForm.setValue("tipo", savedDestination.tipo);
    syncForm.setValue("ruta_o_url", savedDestination.ruta_o_url);
  }, [savedDestination, syncForm]);

  const setFolderPicker = (element: HTMLInputElement | null) => {
    folderPicker.current = element;
    if (!element) return;
    element.setAttribute("webkitdirectory", "");
  };

  async function submitSync(values: DeviceSyncFormValues) {
    await onSync(values);
  }

  function synchronizeNow() {
    const destination: BackupSyncDestination = {
      tipo: selectedMode,
      ruta_o_url: syncDestination.trim(),
    };
    void onSyncNow(destination, syncPassphrase);
  }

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
      <FormProvider {...syncForm}>
        <form
          className="backup-form form-stack"
          onSubmit={syncForm.handleSubmit(submitSync)}
        >
          <fieldset className="backup-mode-selector">
            <legend>Modo de sincronización</legend>
            <label>
              <input
                type="radio"
                value="carpeta"
                {...syncForm.register("tipo")}
              />
              Carpeta compartida
            </label>
            <label>
              <input type="radio" value="git" {...syncForm.register("tipo")} />
              Repositorio Git
            </label>
          </fieldset>
          <FormField<DeviceSyncFormValues>
            name="ruta_o_url"
            label={
              selectedMode === "git" ? "URL del repositorio" : "Ruta de la carpeta"
            }
            help={
              selectedMode === "git"
                ? "Por ejemplo, la URL HTTPS del repositorio remoto."
                : "Elige la carpeta compartida entre tus dispositivos."
            }
          >
            {(props) => (
              <div className="backup-path-control">
                <input
                  {...syncForm.register("ruta_o_url")}
                  {...props}
                  autoComplete="off"
                  placeholder={
                    selectedMode === "git"
                      ? "https://…"
                      : "C:\\Datos\\Compartida"
                  }
                />
                {selectedMode === "carpeta" && (
                  <>
                    <input
                      ref={setFolderPicker}
                      className="backup-file-picker"
                      type="file"
                      aria-label="Elegir carpeta compartida"
                      onChange={(event) => {
                        choosePath(
                          event.currentTarget.files?.[0],
                          (path) =>
                            syncForm.setValue("ruta_o_url", path, {
                              shouldValidate: true,
                            }),
                        );
                        event.currentTarget.value = "";
                      }}
                      id="backup-folder-picker"
                    />
                    <Button
                      type="button"
                      className="account-secondary"
                      onClick={() => folderPicker.current?.click()}
                    >
                      Examinar
                    </Button>
                  </>
                )}
              </div>
            )}
          </FormField>
          {selectedMode === "git" && (
            <p className="backup-note" role="status">
              Git usará el gestor de credenciales configurado en este
              dispositivo. Las credenciales no se guardan ni se envían desde la
              aplicación.
            </p>
          )}
          <FormField<DeviceSyncFormValues>
            name="frase_de_paso"
            label="Frase de paso de sincronización"
            help="No se guarda en el dispositivo; se mantiene en esta página para permitir nuevas sincronizaciones."
          >
            {(props) => (
              <input
                {...syncForm.register("frase_de_paso")}
                {...props}
                type="password"
                autoComplete="new-password"
              />
            )}
          </FormField>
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
          {backup.syncError && (
            <div className="backup-error-panel" role="alert">
              <p>{backup.syncError}</p>
              {backup.syncError.includes("credenciales") &&
                selectedMode === "git" && (
                  <p>
                    Actualiza las credenciales de este repositorio en el gestor
                    de credenciales de Git y pulsa “Sincronizar ahora” para
                    reintentar. La frase de paso se conserva para el reintento.
                  </p>
                )}
            </div>
          )}
          <Button
            className="account-primary"
            type="submit"
            disabled={backup.syncing}
          >
            {backup.syncing ? "Sincronizando…" : "Guardar destino y sincronizar"}
          </Button>
        </form>
      </FormProvider>
      <div className="backup-sync-status">
        <h3>Estado de sincronización</h3>
        <p>
          La sincronización sólo se ejecuta cuando pulsas “Guardar destino y
          sincronizar” o “Sincronizar ahora”.
        </p>
        <p>Última sincronización exitosa: {lastSyncLabel}</p>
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
          disabled={
            backup.syncing ||
            !syncDestination.trim() ||
            !syncPassphrase.trim()
          }
          onClick={synchronizeNow}
        >
          {backup.syncing ? "Sincronizando…" : "Sincronizar ahora"}
        </Button>
      </div>
    </section>
  );
}
