"use client";

import { useState } from "react";
import { useRouter } from "next/navigation";
import type { UseFormReturn } from "react-hook-form";

import { AccountsSidebar } from "@/components/accounts/accounts-sidebar";
import { LoginForm } from "@/components/auth/LoginForm";
import { iniciarSesionDesdeFormulario } from "@/features/auth/login";
import { useAuthSession } from "@/features/auth/useAuthSession";
import { obtenerPersistirSesion } from "@/services/autenticacion";
import type { IniciarSesionRequest } from "@/types/autenticacion";
import type { LoginFormValues } from "@/types/schemas";

export default function LoginPage() {
  const { usuario } = useAuthSession();
  const router = useRouter();
  const [mensaje, setMensaje] = useState("");
  const [persistirSesion, setPersistirSesion] = useState(false);
  const [cargandoPreferencia, setCargandoPreferencia] = useState(true);
  const [errorPreferencia, setErrorPreferencia] = useState("");

  useEffect(() => {
    let activo = true;
    void obtenerPersistirSesion()
      .then((valor) => {
        if (activo) setPersistirSesion(valor);
      })
      .catch((error: unknown) => {
        if (activo) {
          setErrorPreferencia(
            typeof error === "string"
              ? error
              : "No se pudo consultar la preferencia de sesión.",
          );
        }
      })
      .finally(() => {
        if (activo) setCargandoPreferencia(false);
      });

    return () => {
      activo = false;
    };
  }, []);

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
        router.push("/");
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
            cargandoPreferencia={cargandoPreferencia}
            errorPreferencia={errorPreferencia}
            onPersistirSesionChange={setPersistirSesion}
            onSubmit={enviar}
          />
        </main>
      </div>
    </div>
  );
}
