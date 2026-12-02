import type { UseFormReturn } from "react-hook-form";

import { iniciarSesionOnline } from "@/services/autenticacion";
import type { ReautenticacionFormValues } from "@/types/schemas";
import { applyBackendValidationError } from "@/types/validation";

export async function reautenticarOnlineDesdeFormulario(
  correo: string,
  contrasena: string,
  form: UseFormReturn<ReautenticacionFormValues>,
  alAutenticar: () => void | Promise<void>,
) {
  try {
    await iniciarSesionOnline({ correo, contrasena });
    await alAutenticar();
  } catch (error: unknown) {
    const validacion = applyBackendValidationError(error, form.setError);
    if (validacion?.campo === "credenciales") {
      form.setError("root.server", {
        type: "server",
        message: "Contraseña incorrecta.",
      });
    } else if (!validacion || validacion.campo !== "contrasena") {
      form.setError("root.server", {
        type: "server",
        message:
          validacion?.mensaje ??
          (typeof error === "string"
            ? error
            : "No se pudo iniciar sesión con el servidor."),
      });
    }
  }
}
