import { LoginForm } from "@/components/auth/LoginForm";
import type { ComponentProps } from "react";

interface GroupLoginSectionProps {
  mensajeLogin: string;
  persistirSesion: boolean;
  cargandoPreferencia: boolean;
  guardandoPreferencia: boolean;
  onSubmit: ComponentProps<typeof LoginForm>["onSubmit"];
  cambiarPersistirSesion: (valor: boolean) => void;
  errorPreferencia: string;
}

export function GroupLoginSection({
    mensajeLogin, 
    persistirSesion,
    cargandoPreferencia,
    guardandoPreferencia, 
  onSubmit,
    cambiarPersistirSesion,
  errorPreferencia,
}: GroupLoginSectionProps) {
  return (
     <section className="group-login">
        <header className="accounts-header tasas-header">
            <div>
                <p className="breadcrumb">
                    Inicio <span>/</span> Grupos
                </p>
                <h1>Grupos de amigos</h1>
                <p>Inicia sesión para dividir gastos compartidos.</p>
            </div>
        </header>
        <LoginForm
            mensaje={mensajeLogin}
            persistirSesion={persistirSesion}
        cargandoPreferencia={cargandoPreferencia || guardandoPreferencia}
            errorPreferencia={errorPreferencia}
            onPersistirSesionChange={(valor) =>
                      void cambiarPersistirSesion(valor)
                    }
        onSubmit={onSubmit}
                  />
    </section>
  );
}