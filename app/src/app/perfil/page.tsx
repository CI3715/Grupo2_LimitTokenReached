"use client";

import { ProfileSettingSection } from "@/components/perfil/ProfileSettingSection";
import { ProfileHeader } from "@/components/perfil/ProfileHeader";
import { ProfileFloatingActions } from "@/components/perfil/ProfileFloatingActions";
import { AccountsSidebar } from "@/components/accounts/accounts-sidebar";
import { LoginForm } from "@/components/auth/LoginForm";
import { useProfile } from "@/features/profile/useProfile";
import "./perfil.css";

export default function PerfilPage() {
  const {
    usuario,
    cargando,
    salir,
    amistades,
    usuarioEncontrado,
    cargandoAmistades,
    errorSocial,
    requiereSesionOnline,
    recargarAmistades,
    buscar,
    invitar,
    responder,
    eliminar,
    persistirSesion,
    cargandoPreferencia,
    guardandoPreferencia,
    errorPreferencia,
    cambiarPersistirSesion,
    mensajeLogin,
    enviarLogin,
    reautenticarOnline,
  } = useProfile();

  return (
    <div className="accounts-page profile-page">
      <div className="accounts-shell">
        <AccountsSidebar
          active={usuario ? "profile" : "auth"}
          sesionActiva={Boolean(usuario)}
        />
        <main className="accounts-workspace">
          {!usuario ? (
            <LoginForm
              mensaje={mensajeLogin}
              persistirSesion={persistirSesion}
              cargandoPreferencia={
                cargandoPreferencia || guardandoPreferencia
              }
              errorPreferencia={errorPreferencia}
              onPersistirSesionChange={(valor) =>
                void cambiarPersistirSesion(valor)
              }
              onSubmit={enviarLogin}
            />
          ) : (
            <>
              <ProfileHeader
                salir={salir}
                usuario={usuario}
              />
              <ProfileSettingSection
                cambiarPersistirSesion={cambiarPersistirSesion}
                cargandoPreferencia={cargandoPreferencia}
                errorPreferencia={errorPreferencia}
                guardandoPreferencia={guardandoPreferencia}
                persistirSesion={persistirSesion}
              />
              {cargando ? (
                <p className="profile-loading" role="status">
                  Consultando tu perfil…
                </p>
              ) : (
                <>
                  <ProfileFloatingActions
                    amistades={amistades}
                    usuarioEncontrado={usuarioEncontrado}
                    cargandoAmistades={cargandoAmistades}
                    errorSocial={errorSocial}
                    requiereSesionOnline={requiereSesionOnline}
                    buscar={buscar}
                    invitar={invitar}
                    responder={responder}
                    eliminar={eliminar}
                    recargarAmistades={recargarAmistades}
                    reautenticarOnline={reautenticarOnline}
                  />
                </>
              )}
            </>
          )}
        </main>
      </div>
    </div>
  );
}
