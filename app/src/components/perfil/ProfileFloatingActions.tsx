"use client";

import {
  useEffect,
  useRef,
  useState,
  type ComponentProps,
  type FormEvent,
} from "react";
import { ProfileFriendSearchResult } from "./ProfileFriendSearchResult";
import { ReautenticacionOnlineForm } from "@/components/auth/ReautenticacionOnlineForm";
import { ProfileNotificationWrapper } from "@/components/perfil/ProfileNotificationWrapper";
import { ProfileFriendInvitationSection } from "@/components/perfil/ProfileFriendInvitationSection";
import { ProfileFriendSection } from "@/components/perfil/ProfileFriendSection";
import type {
  InvitacionAmistadDTO,
  ListaAmistadesDTO,
  UsuarioResumenDTO,
} from "@/types/social";

import { Button } from "@/components/global/buttons/Button";

interface ProfileFloatingActionsProps {
  amistades: ListaAmistadesDTO;
  usuarioEncontrado: UsuarioResumenDTO | null;
  cargandoAmistades: boolean;
  errorSocial: string;
  requiereSesionOnline: boolean;
  buscar: (nombreUsuario: string) => Promise<UsuarioResumenDTO | undefined>;
  invitar: (nombreUsuario: string) => Promise<boolean>;
  responder: (
    invitacion: InvitacionAmistadDTO,
    aceptar: boolean,
  ) => void | Promise<void>;
  eliminar: (nombreUsuario: string) => void | Promise<void>;
  recargarAmistades: () => void | Promise<void>;
  reautenticarOnline: ComponentProps<
    typeof ReautenticacionOnlineForm
  >["onSubmit"];
}

export function ProfileFloatingActions({
  amistades,
  usuarioEncontrado,
  cargandoAmistades,
  errorSocial,
  requiereSesionOnline,
  buscar,
  invitar,
  responder,
  eliminar,
  recargarAmistades,
  reautenticarOnline,
}: ProfileFloatingActionsProps) {
  const [mostrarNotificaciones, setMostrarNotificaciones] = useState(false);
  const [busquedaAmigo, setBusquedaAmigo] = useState("");
  const notificationsRef = useRef<HTMLDivElement>(null);

  useEffect(() => {
    function cerrarNotificaciones(event: MouseEvent) {
      if (
        notificationsRef.current &&
        event.target instanceof Node &&
        !notificationsRef.current.contains(event.target)
      ) {
        setMostrarNotificaciones(false);
      }
    }

    document.addEventListener("mousedown", cerrarNotificaciones);
    return () => document.removeEventListener("mousedown", cerrarNotificaciones);
  }, []);

  async function buscarAmigo(event: FormEvent<HTMLFormElement>) {
    event.preventDefault();
    if (!busquedaAmigo.trim()) return;
    await buscar(busquedaAmigo);
  }

  return (
    <>
      <div className="profile-floating-actions">
        <div className="friend-search-area">
          <form
            className="friend-search-bar"
            onSubmit={(event) => void buscarAmigo(event)}
          >
            <input
              id="search-friend-username"
              value={busquedaAmigo}
              onChange={(event) => setBusquedaAmigo(event.target.value)}
              placeholder="Nombre de usuario"
            />
            <Button
                className="account-primary"
                type="submit"
                disabled={cargandoAmistades}
            >
                Buscar
            </Button>
          </form>
          {usuarioEncontrado && (
            <ProfileFriendSearchResult
            invitar={invitar}
            setBusquedaAmigo={setBusquedaAmigo}
            usuarioEncontrado={usuarioEncontrado}
            />
          )}
        </div>
        <ProfileNotificationWrapper
            amistades={amistades}
            mostrarNotificaciones={mostrarNotificaciones}
            notificationRef={notificationsRef}
            responder={responder}
            setMostrarNotificaciones={setMostrarNotificaciones}
        /> 
      </div>

      {amistades.enviadas.length > 0 && (
        <ProfileFriendInvitationSection amistades={amistades}/>
      )}
      <ProfileFriendSection
        amistades={amistades}
        cargandoAmistades={cargandoAmistades}
        eliminar={eliminar}
        errorSocial={errorSocial}
        reautenticarOnline={reautenticarOnline}
        recargarAmistades={recargarAmistades}
        requiereSesionOnline={requiereSesionOnline}
      />
    </>
  );
}
