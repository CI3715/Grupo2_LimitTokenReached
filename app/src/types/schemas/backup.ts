import { z } from "zod";

export const exportBackupSchema = z
  .object({
    ruta_destino: z.string().trim().min(1, "Indica la ruta de destino."),
    cifrar: z.boolean(),
    frase_de_paso: z.string(),
    confirmar_frase: z.string(),
  })
  .superRefine((values, context) => {
    if (!values.cifrar) return;

    if (!values.frase_de_paso.trim()) {
      context.addIssue({
        code: "custom",
        path: ["frase_de_paso"],
        message: "La frase de paso es obligatoria.",
      });
    }

    if (values.frase_de_paso !== values.confirmar_frase) {
      context.addIssue({
        code: "custom",
        path: ["confirmar_frase"],
        message: "Las frases de paso no coinciden.",
      });
    }
  });

export const importBackupSchema = z.object({
  ruta_archivo: z.string().trim().min(1, "Selecciona o indica el archivo."),
  frase_de_paso: z.string(),
});

const REPOSITORIO_SSH_EJEMPLO =
  "usuario@servidor:ruta/repositorio.git o ssh://…";

/**
 * Acepta el formato scp (`usuario@servidor:ruta`) y `ssh://`, igual que el
 * backend. Rechaza `https://`, rutas locales y URLs sin usuario.
 */
function esUrlSsh(valor: string) {
  const ruta = valor.trim();
  if (ruta.startsWith("ssh://")) {
    const resto = ruta.slice("ssh://".length);
    return resto.length > 0 && resto.includes("/");
  }
  if (ruta.includes("://")) return false;

  const arroba = ruta.indexOf("@");
  if (arroba <= 0) return false;
  const usuario = ruta.slice(0, arroba);
  if (usuario.includes("/") || usuario.includes("\\")) return false;

  const resto = ruta.slice(arroba + 1);
  const dosPuntos = resto.indexOf(":");
  if (dosPuntos <= 0) return false;
  const servidor = resto.slice(0, dosPuntos);
  return (
    !servidor.includes("/") &&
    !servidor.includes("\\") &&
    resto.slice(dosPuntos + 1).length > 0
  );
}

export const deviceSyncSchema = z
  .object({
    tipo: z.enum(["carpeta", "git"]),
    ruta_o_url: z.string().trim().min(1, "Indica la ruta o URL de destino."),
    ruta_llave_ssh: z.string(),
    frase_llave_ssh: z.string(),
    frase_de_paso: z.string().min(1, "Escribe la frase de paso."),
  })
  .superRefine((values, context) => {
    if (values.tipo !== "git") return;

    if (!esUrlSsh(values.ruta_o_url)) {
      context.addIssue({
        code: "custom",
        path: ["ruta_o_url"],
        message: `Usa una URL SSH del repositorio (${REPOSITORIO_SSH_EJEMPLO}).`,
      });
    }

    if (!values.ruta_llave_ssh.trim()) {
      context.addIssue({
        code: "custom",
        path: ["ruta_llave_ssh"],
        message: "Selecciona la llave SSH privada de este perfil.",
      });
    }
  });

export type ExportBackupFormValues = z.infer<typeof exportBackupSchema>;
export type ImportBackupFormValues = z.infer<typeof importBackupSchema>;
export type DeviceSyncFormValues = z.infer<typeof deviceSyncSchema>;
