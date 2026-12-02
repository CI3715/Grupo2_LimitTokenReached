"use client";

import { useState } from "react";
import { useRouter } from "next/navigation";
import type { UseFormReturn } from "react-hook-form";

import { AccountsSidebar } from "@/components/accounts/accounts-sidebar";
import { LoginForm } from "@/components/auth/LoginForm";
import { iniciarSesionDesdeFormulario } from "@/features/auth/login";
import { usePersistirSesion } from "@/features/auth/usePersistirSesion";
import { useAuthSession } from "@/features/auth/useAuthSession";
import type { IniciarSesionRequest } from "@/types/autenticacion";
import type { LoginFormValues } from "@/types/schemas";

export default function LoginPage() {
  const { usuario } = useAuthSession();
  const router = useRouter();
  const [mensaje, setMensaje] = useState("");
  const {
    persistirSesion,
    cargandoPreferencia,
    guardandoPreferencia,
    errorPreferencia,
    cambiarPersistirSesion,
  } = usePersistirSesion();

  function enviar(
    datos: LoginFormValues,
    form: UseFormReturn<LoginFormValues>,
  ) {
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
        const returnTo = new URLSearchParams(window.location.search).get(
          "returnTo",
        );
        const destinosPermitidos = new Set([
          "/perfil",
          "/grupos",
          "/grupos/",
        ]);
        router.push(
          returnTo && destinosPermitidos.has(returnTo) ? returnTo : "/",
        );
      },
    );
  }

  return (
    <div className="accounts-page">
      <div className="accounts-shell">
        <AccountsSidebar active="auth" sesionActiva={Boolean(usuario)} />
        <main className="accounts-workspace">
          <LoginForm
            mensaje={mensaje}
            persistirSesion={persistirSesion}
            cargandoPreferencia={
              cargandoPreferencia || guardandoPreferencia
            }
            errorPreferencia={errorPreferencia}
            onPersistirSesionChange={(valor) =>
              void cambiarPersistirSesion(valor)
            }
            onSubmit={enviar}
          />
        </main>
      </div>
    </div>
  );
}
