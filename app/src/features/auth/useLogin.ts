"use client";

import { useCallback, useState } from "react";
import { useRouter } from "next/navigation";
import type { UseFormReturn } from "react-hook-form";

import { iniciarSesionDesdeFormulario } from "@/features/auth/login";
import type { IniciarSesionRequest } from "@/types/autenticacion";
import type { LoginFormValues } from "@/types/schemas";

export function useLogin(persistirSesion: boolean) {
  const router = useRouter();
  const [mensaje, setMensaje] = useState("");

  const enviar = useCallback(
    (datos: LoginFormValues, form: UseFormReturn<LoginFormValues>) => {
      setMensaje("");
      const request: IniciarSesionRequest = {
        ...datos,
        persistir_sesion: persistirSesion,
      };
      return iniciarSesionDesdeFormulario(
        request,
        form,
        setMensaje,
        () => {
          window.dispatchEvent(new Event("auth-session-changed"));
          router.push("/");
        },
      );
    },
    [persistirSesion, router],
  );

  return { mensaje, enviar };
}
