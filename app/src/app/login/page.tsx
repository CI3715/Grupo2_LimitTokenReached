"use client";

import { AccountsSidebar } from "@/components/accounts/accounts-sidebar";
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
