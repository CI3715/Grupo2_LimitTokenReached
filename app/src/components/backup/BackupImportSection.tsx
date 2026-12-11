"use client";

import { zodResolver } from "@hookform/resolvers/zod";
import { FormProvider, useForm } from "react-hook-form";
import { Button } from "@/components/global/buttons/Button";
import { FormField } from "@/components/forms/FormField";
import type { BackupOperations } from "@/types/backup";
import {
  importBackupSchema,
  type ImportBackupFormValues,
} from "@/types/schemas";

type BackupImportSectionProps = {
  backup: Pick<
    BackupOperations,
    "importResult" | "importError" | "importing"
  >;
  pickerNotice: string;
  selectImportFile: () => Promise<string | null>;
  onImport: (values: ImportBackupFormValues) => Promise<boolean>;
};

export function BackupImportSection({
  backup,
  pickerNotice,
  selectImportFile,
  onImport,
}: BackupImportSectionProps) {
  const importForm = useForm<ImportBackupFormValues>({
    resolver: zodResolver(importBackupSchema),
    defaultValues: { ruta_archivo: "", frase_de_paso: "" },
  });

  async function submitImport(values: ImportBackupFormValues) {
    const success = await onImport(values);
    if (success) {
      importForm.reset({
        ruta_archivo: values.ruta_archivo,
        frase_de_paso: "",
      });
    }
  }

  async function handleSelectFile() {
    const path = await selectImportFile();
    if (path) {
      importForm.setValue("ruta_archivo", path, { shouldValidate: true });
    }
  }

  return (
    <section className="backup-panel" aria-labelledby="backup-import-title">
      <div className="backup-panel-heading">
        <span className="backup-icon" aria-hidden="true">
          ↓
        </span>
        <div>
          <h2 id="backup-import-title">Importar copia de seguridad</h2>
          <p>Fusiona los eventos de una copia con este dispositivo.</p>
        </div>
      </div>
      <FormProvider {...importForm}>
        <form
          className="backup-form backup-import-form form-stack"
          onSubmit={importForm.handleSubmit(submitImport)}
        >
          <FormField<ImportBackupFormValues>
            name="ruta_archivo"
            label="Archivo de respaldo"
            help="Selecciona un archivo .ccbak. En Android, usa Examinar para otorgar acceso al archivo."
            className="backup-import-path"
          >
            {(props) => (
              <div className="backup-path-control">
                <input
                  {...importForm.register("ruta_archivo")}
                  {...props}
                  autoComplete="off"
                  placeholder={"C:\\Copias\\respaldo.ccbak"}
                />
                <Button
                  type="button"
                  className="account-secondary"
                  onClick={() => void handleSelectFile()}
                >
                  Examinar
                </Button>
              </div>
            )}
          </FormField>
          <FormField<ImportBackupFormValues>
            name="frase_de_paso"
            label="Frase de paso"
            className="backup-import-passphrase"
          >
            {(props) => (
              <input
                {...importForm.register("frase_de_paso")}
                {...props}
                type="password"
                autoComplete="current-password"
              />
            )}
          </FormField>
          {pickerNotice && (
            <p className="backup-note" role="status">
              {pickerNotice}
            </p>
          )}
          {backup.importError && (
            <p className="backup-error" role="alert">
              {backup.importError}
            </p>
          )}
          <Button
            className="account-primary"
            type="submit"
            disabled={backup.importing}
          >
            {backup.importing ? "Importando…" : "Importar copia"}
          </Button>
        </form>
      </FormProvider>
      {backup.importResult && (
        <div className="backup-report" role="status">
          <h3>Resumen de importación</h3>
          <dl className="backup-counts">
            <div>
              <dt>Eventos nuevos</dt>
              <dd>{backup.importResult.reporte.eventos_nuevos}</dd>
            </div>
            <div>
              <dt>Ya existían</dt>
              <dd>{backup.importResult.reporte.eventos_ya_existentes}</dd>
            </div>
            <div>
              <dt>Rechazados</dt>
              <dd>
                {backup.importResult.reporte.eventos_rechazados.length}
              </dd>
            </div>
          </dl>
          {backup.importResult.reporte.eventos_rechazados.length > 0 && (
            <div>
              <h4>Eventos rechazados y motivo</h4>
              <ul className="backup-rejected">
                {backup.importResult.reporte.eventos_rechazados.map((event) => (
                  <li key={event.id_evento}>
                    <strong>{event.id_evento}</strong>
                    <span>{event.motivo}</span>
                  </li>
                ))}
              </ul>
            </div>
          )}
        </div>
      )}
    </section>
  );
}
