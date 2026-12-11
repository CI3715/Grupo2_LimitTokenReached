"use client";

import { zodResolver } from "@hookform/resolvers/zod";
import { FormProvider, useForm, useWatch } from "react-hook-form";
import { Button } from "@/components/global/buttons/Button";
import { FormField } from "@/components/forms/FormField";
import type { BackupOperations } from "@/types/backup";
import {
  exportBackupSchema,
  type ExportBackupFormValues,
} from "@/types/schemas";

type BackupExportSectionProps = {
  backup: Pick<
    BackupOperations,
    "exportResult" | "exportError" | "exporting"
  >;
  pickerNotice: string;
  selectDirectory: () => Promise<string | null>;
  onExport: (values: ExportBackupFormValues) => Promise<boolean>;
};

export function BackupExportSection({
  backup,
  pickerNotice,
  selectDirectory,
  onExport,
}: BackupExportSectionProps) {
  const exportForm = useForm<ExportBackupFormValues>({
    resolver: zodResolver(exportBackupSchema),
    defaultValues: {
      ruta_destino: "",
      cifrar: true,
      frase_de_paso: "",
      confirmar_frase: "",
    },
  });
  const encryptionEnabled = useWatch({
    control: exportForm.control,
    name: "cifrar",
  });

  async function submitExport(values: ExportBackupFormValues) {
    const success = await onExport(values);
    if (success) {
      exportForm.reset({
        ruta_destino: values.ruta_destino,
        cifrar: values.cifrar,
        frase_de_paso: "",
        confirmar_frase: "",
      });
    }
  }

  async function handleSelectDirectory() {
    const path = await selectDirectory();
    if (path) {
      exportForm.setValue("ruta_destino", path, {
        shouldDirty: true,
        shouldValidate: true,
      });
    }
  }

  return (
    <section className="backup-panel" aria-labelledby="backup-export-title">
      <div className="backup-panel-heading">
        <span className="backup-icon" aria-hidden="true">
          ↑
        </span>
        <div>
          <h2 id="backup-export-title">Exportar copia de seguridad</h2>
          <p>Crea una copia local de tus eventos.</p>
        </div>
      </div>
      <FormProvider {...exportForm}>
        <form
          className="backup-form backup-export-form form-stack"
          onSubmit={exportForm.handleSubmit(submitExport)}
        >
          <FormField<ExportBackupFormValues>
            name="ruta_destino"
            label="Ruta de destino"
            help="En escritorio puedes escribir la ruta o elegir una carpeta. En Android, toca Examinar para elegir dónde guardar el archivo."
            className="backup-export-path"
          >
            {(props) => (
              <>
                <div className="backup-path-control">
                  <input
                    {...exportForm.register("ruta_destino")}
                    {...props}
                    autoComplete="off"
                    placeholder={"C:\\User\\Desktop\\Copia\\"}
                  />
                  <Button
                    type="button"
                    className="account-secondary"
                    onClick={() => void handleSelectDirectory()}
                  >
                    Examinar
                  </Button>
                </div>
                {pickerNotice && (
                  <p className="backup-note" role="status">
                    {pickerNotice}
                  </p>
                )}
              </>
            )}
          </FormField>
          <div className="backup-encryption-control">
            <strong>Cifrar copia de seguridad</strong>
            <div
              className="backup-toggle-group"
              role="group"
              aria-label="Cifrado de la copia"
            >
              <span
                className={`backup-toggle-indicator${!encryptionEnabled ? " is-unciphered" : ""}`}
                aria-hidden="true"
              />
              <Button
                type="button"
                pressed={encryptionEnabled}
                className={encryptionEnabled ? "is-selected" : ""}
                onClick={() =>
                  exportForm.setValue("cifrar", true, {
                    shouldDirty: true,
                    shouldValidate: true,
                  })
                }
              >
                Cifrar
              </Button>
              <Button
                type="button"
                pressed={!encryptionEnabled}
                className={!encryptionEnabled ? "is-selected" : ""}
                onClick={() =>
                  exportForm.setValue("cifrar", false, {
                    shouldDirty: true,
                    shouldValidate: true,
                  })
                }
              >
                No cifrar
              </Button>
            </div>
          </div>
          {!encryptionEnabled && (
            <p className="backup-warning" role="alert">
              La copia quedará sin cifrar y contendrá información financiera
              legible.
            </p>
          )}
          {encryptionEnabled && (
            <div className="form-grid form-grid-two-columns backup-passphrase-fields">
              <FormField<ExportBackupFormValues>
                name="frase_de_paso"
                label="Frase de paso"
              >
                {(props) => (
                  <input
                    {...exportForm.register("frase_de_paso")}
                    {...props}
                    type="password"
                    autoComplete="new-password"
                  />
                )}
              </FormField>
              <FormField<ExportBackupFormValues>
                name="confirmar_frase"
                label="Repite la frase de paso"
              >
                {(props) => (
                  <input
                    {...exportForm.register("confirmar_frase")}
                    {...props}
                    type="password"
                    autoComplete="new-password"
                  />
                )}
              </FormField>
            </div>
          )}
          {backup.exportError && (
            <p className="backup-error" role="alert">
              {backup.exportError}
            </p>
          )}
          {backup.exportResult && (
            <p className="backup-success" role="status">
              Copia creada con {backup.exportResult.cantidad_eventos} eventos
              {backup.exportResult.ruta_archivo.startsWith("content://")
                ? " en el destino seleccionado."
                : ` en ${backup.exportResult.ruta_archivo}.`}
            </p>
          )}
          <Button
            className="account-primary"
            type="submit"
            disabled={backup.exporting}
          >
            {backup.exporting ? "Exportando…" : "Exportar copia"}
          </Button>
        </form>
      </FormProvider>
    </section>
  );
}
