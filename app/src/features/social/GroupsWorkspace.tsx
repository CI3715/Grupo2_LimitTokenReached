"use client";
import { GroupAccountHeader } from "@/components/social/GroupAccountHeader";
import { GroupContentSection } from "@/components/social/GroupContentSection";
import { GroupLoginSection } from "@/components/social/GroupLoginSection";
import { GroupPageError } from "@/components/social/GroupPageError";
import { GroupsNavigationAside } from "@/components/social/GroupsNavigationAside";
import { GroupAccessMessageSection } from "@/components/social/GroupsAccessMessageSection";
import { useEffect, useState } from "react";
import { useRouter } from "next/navigation";
import { AccountsSidebar } from "@/components/accounts/accounts-sidebar";
import { usePersistirSesion } from "@/features/auth/usePersistirSesion";
import { useAuthSession } from "@/features/auth/useAuthSession";
import { useGroupSync } from "@/features/social/useGroupSync";
import { useGroups } from "@/features/social/useGroups";
import { useSocial } from "@/features/social/useSocial";

export function GroupsWorkspace() {
  const {
    usuario,
    cargando: cargandoPerfil,
    esAplicacionTauri,
  } = useAuthSession();
  const amistades = useSocial(Boolean(usuario));
  const router = useRouter();
  const [mensajeLogin, setMensajeLogin] = useState("");
  const {
    persistirSesion,
    cargandoPreferencia,
    guardandoPreferencia,
    errorPreferencia,
    cambiarPersistirSesion,
  } = usePersistirSesion();
  const grupos = useGroups(Boolean(usuario), {
    persistirSesion,
    correoUsuario: usuario?.correo ?? null,
    mostrarMensajeLogin: setMensajeLogin,
    alIniciarSesion: () => {
      window.dispatchEvent(new Event("auth-session-changed"));
      router.push("/grupos/");
    },
    alReautenticar: amistades.recargar,
  });
  const sync = useGroupSync(
    grupos.detalle?.id ?? null,
    grupos.detalle?.moneda ?? "",
  );
  const gruposActivos = grupos.grupos.miembros;
  const grupoSeleccionado = grupos.grupoSeleccionado;
  const cargarDetalle = grupos.cargarDetalle;

  useEffect(() => {
    if (!grupoSeleccionado && gruposActivos.length > 0) {
      void cargarDetalle(gruposActivos[0].id);
    }
  }, [cargarDetalle, grupoSeleccionado, gruposActivos]);

  const invitaciones = grupos.grupos.invitaciones;

  return (
    <div className="accounts-page groups-page">
      <div className="accounts-shell">
        <AccountsSidebar
          active="groups"
          sesionActiva={Boolean(usuario)}
        />
        <main className="accounts-workspace">
          {!esAplicacionTauri ? (
            <GroupAccessMessageSection />
          ) : cargandoPerfil ? (
            <p className="profile-loading" role="status">
              Consultando tu sesión…
            </p>
          ) : !usuario ? (
            <GroupLoginSection
              cambiarPersistirSesion={cambiarPersistirSesion}
              cargandoPreferencia={cargandoPreferencia}
              errorPreferencia={errorPreferencia}
              guardandoPreferencia={guardandoPreferencia}
              mensajeLogin={mensajeLogin}
              onSubmit={grupos.enviarLogin}
              persistirSesion={persistirSesion}
            />
          ) : (
            <>
              <GroupAccountHeader
                usuario={usuario}
                cargarGrupos={grupos.cargarGrupos}
                cargando={grupos.cargando}
              />

              {grupos.error && (
                <p className="group-page-error" role="alert">
                  {grupos.error}
                </p>
              )}
              {amistades.error && (
                <GroupPageError
                  mensaje={amistades.error}
                  requiereSesionOnline={amistades.requiereSesionOnline}
                  sesionActiva={Boolean(usuario)}
                  cargando={amistades.cargando}
                  onReautenticar={grupos.reautenticarOnline}
                  onReintentar={amistades.recargar}
                />
              )}

              <div className="groups-layout">
                <GroupsNavigationAside
                  guardando={grupos.guardando}
                  invitaciones={invitaciones}
                  gruposActivos={gruposActivos}
                  grupoSeleccionado={grupoSeleccionado}
                  onCrear={grupos.crear}
                  onResponderInvitacion={grupos.responderInvitacion}
                  onSeleccionarGrupo={cargarDetalle}
                />
                <GroupContentSection
                  cargandoDetalle={grupos.cargandoDetalle}
                  detalle={grupos.detalle}
                  usuarioActual={usuario.nombre_usuario}
                  amigos={amistades.amistades.amigos}
                  pending={grupos.guardando}
                  gastoFeedback={grupos.gastoFeedback}
                  sync={sync}
                  onPreview={grupos.previsualizar}
                  onInvite={(nombreUsuario) =>
                    grupos.invitar(grupos.grupoSeleccionado, nombreUsuario)
                  }
                  onRegisterExpense={(datos) =>
                    grupos.registrarGasto(datos, sync)
                  }
                />
              </div>
            </>
          )}
        </main>
      </div>
    </div>
  );
}
