"use client";

import { DashboardShell } from "@/components/accounts/DashboardShell";
import { LoginForm } from "@/components/auth/LoginForm";
import { useLogin } from "@/features/auth/useLogin";
import { usePersistirSesion } from "@/features/auth/usePersistirSesion";
import { useAuthSession } from "@/features/auth/useAuthSession";

export default function LoginPage() {
  const { usuario } = useAuthSession();
  const {
    persistirSesion,
    cargandoPreferencia,
    guardandoPreferencia,
    errorPreferencia,
    cambiarPersistirSesion,
  } = usePersistirSesion();
  const { mensaje, enviar } = useLogin(persistirSesion);

  return (
    <DashboardShell active="auth" sesionActiva={Boolean(usuario)}>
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
    </DashboardShell>
  );
}
