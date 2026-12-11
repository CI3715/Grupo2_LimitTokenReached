"use client";

import { useEffect } from "react";
import { zodResolver } from "@hookform/resolvers/zod";
import { useForm, useWatch } from "react-hook-form";
import type { BackupSyncDestination } from "@/types/backup";
import {
  deviceSyncSchema,
  type DeviceSyncFormValues,
} from "@/types/schemas";

type UseBackupSyncFormOptions = {
  savedDestination: BackupSyncDestination | null;
  selectSshKey: () => Promise<string | null>;
  onSync: (values: DeviceSyncFormValues) => Promise<boolean>;
  onSyncNow: (
    destination: BackupSyncDestination,
    passphrase: string,
  ) => Promise<boolean>;
};

export function useBackupSyncForm({
  savedDestination,
  selectSshKey,
  onSync,
  onSyncNow,
}: UseBackupSyncFormOptions) {
  const form = useForm<DeviceSyncFormValues>({
    resolver: zodResolver(deviceSyncSchema),
    defaultValues: {
      tipo: "carpeta",
      ruta_o_url: "",
      ruta_llave_ssh: "",
      frase_llave_ssh: "",
      frase_de_paso: "",
    },
  });
  const selectedMode = useWatch({ control: form.control, name: "tipo" });
  const syncPassphrase = useWatch({
    control: form.control,
    name: "frase_de_paso",
  });

  useEffect(() => {
    if (!savedDestination) return;
    form.setValue("tipo", savedDestination.tipo);
    form.setValue("ruta_o_url", savedDestination.ruta_o_url);
    if (savedDestination.tipo === "git") {
      form.setValue("ruta_llave_ssh", savedDestination.ruta_llave_ssh ?? "");
    }
  }, [savedDestination, form]);

  async function chooseSshKey() {
    const path = await selectSshKey();
    if (path) {
      form.setValue("ruta_llave_ssh", path, { shouldValidate: true });
    }
  }

  function synchronizeNow() {
    if (!savedDestination) return;
    void onSyncNow(savedDestination, syncPassphrase);
  }

  const submit = form.handleSubmit(async (values) => {
    await onSync(values);
  });

  return {
    form,
    selectedMode,
    syncPassphrase,
    chooseSshKey,
    submit,
    synchronizeNow,
  };
}
