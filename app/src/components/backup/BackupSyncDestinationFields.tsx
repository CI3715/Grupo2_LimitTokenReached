"use client";

import { useRef } from "react";
import { useFormContext } from "react-hook-form";
import { Button } from "@/components/global/buttons/Button";
import { FormField } from "@/components/forms/FormField";
import type { BackupSyncDestination } from "@/types/backup";
import type { DeviceSyncFormValues } from "@/types/schemas";

type BackupSyncDestinationFieldsProps = {
  selectedMode: DeviceSyncFormValues["tipo"];
  savedDestination: BackupSyncDestination | null;
  choosePath: (
    file: File | undefined,
    setValue: (path: string) => void,
  ) => void;
  onChooseSshKey: () => void;
};

export function BackupSyncDestinationFields({
  selectedMode,
  savedDestination,
  choosePath,
  onChooseSshKey,
}: BackupSyncDestinationFieldsProps) {
  const form = useFormContext<DeviceSyncFormValues>();
  const folderPicker = useRef<HTMLInputElement>(null);

  const setFolderPicker = (element: HTMLInputElement | null) => {
    folderPicker.current = element;
    if (!element) return;
    element.setAttribute("webkitdirectory", "");
  };

  return (
    <>
      <fieldset className="backup-mode-selector">
        <legend>Modo de sincronización</legend>
        <label>
          <input type="radio" value="carpeta" {...form.register("tipo")} />
          Carpeta compartida
        </label>
        <label>
          <input type="radio" value="git" {...form.register("tipo")} />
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
            ? "Usa una URL SSH, por ejemplo git@github.com:usuario/repositorio.git o ssh://servidor/ruta/repositorio.git."
            : "Elige la carpeta compartida entre tus dispositivos."
        }
      >
        {(props) => (
          <div className="backup-path-control">
            <input
              {...form.register("ruta_o_url")}
              {...props}
              autoComplete="off"
              placeholder={
                selectedMode === "git"
                  ? "git@servidor:usuario/repositorio.git"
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
                    choosePath(event.currentTarget.files?.[0], (path) =>
                      form.setValue("ruta_o_url", path, {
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
        <>
          <FormField<DeviceSyncFormValues>
            name="ruta_llave_ssh"
            label="Llave SSH privada de este perfil"
            help="Se guarda solo la ruta en este dispositivo. La llave no se copia ni se envía desde la aplicación."
          >
            {(props) => (
              <div className="backup-path-control">
                <input
                  {...form.register("ruta_llave_ssh")}
                  {...props}
                  autoComplete="off"
                  placeholder="C:\\Users\\tu-usuario\\.ssh\\id_ed25519"
                />
                <Button
                  type="button"
                  className="account-secondary"
                  onClick={onChooseSshKey}
                >
                  Examinar
                </Button>
              </div>
            )}
          </FormField>
          <FormField<DeviceSyncFormValues>
            name="frase_llave_ssh"
            label="Frase de la llave SSH (si tiene)"
            help="Opcional. Se guarda en el almacén seguro del sistema y nunca se escribe en el libro ni en el repositorio."
          >
            {(props) => (
              <input
                {...form.register("frase_llave_ssh")}
                {...props}
                type="password"
                autoComplete="new-password"
              />
            )}
          </FormField>
          <p className="backup-note" role="status">
            Cada perfil sincroniza con su propia llave SSH y su propio
            repositorio; no se usa el gestor de credenciales de la sesión Git
            del sistema.
          </p>
          {savedDestination?.tipo === "git" &&
            savedDestination.tiene_frase_llave && (
              <p className="backup-note" role="status">
                Ya hay una frase guardada para esta llave. Déjala vacía para
                conservarla o escríbela de nuevo si cambió.
              </p>
            )}
        </>
      )}
      <FormField<DeviceSyncFormValues>
        name="frase_de_paso"
        label="Frase de paso de sincronización"
        help="No se guarda en el dispositivo; se mantiene en esta página para permitir nuevas sincronizaciones."
      >
        {(props) => (
          <input
            {...form.register("frase_de_paso")}
            {...props}
            type="password"
            autoComplete="new-password"
          />
        )}
      </FormField>
    </>
  );
}
