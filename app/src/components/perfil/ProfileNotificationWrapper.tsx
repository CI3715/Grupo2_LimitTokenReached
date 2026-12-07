import { InvitacionAmistadDTO, ListaAmistadesDTO } from "@/types/social";
import { RefObject, SetStateAction } from "react"

interface ProfileNotificationWrapperProps{
    notificationRef: RefObject<HTMLDivElement | null>;
    mostrarNotificaciones: boolean; 
    setMostrarNotificaciones:(value: SetStateAction<boolean>) => void
    amistades: ListaAmistadesDTO;
    responder: (invitacion: InvitacionAmistadDTO, aceptar: boolean) => void | Promise<void>;

}


export function ProfileNotificationWrapper({
    notificationRef, 
    mostrarNotificaciones, 
    setMostrarNotificaciones,
    amistades,
    responder,
}: ProfileNotificationWrapperProps
){
    return (
        <div className="notifications-wrapper" ref={notificationRef}>
          <button
            className="account-secondary notification-action"
            type="button"
            aria-label="Abrir notificaciones"
            aria-expanded={mostrarNotificaciones}
            onClick={() =>
              setMostrarNotificaciones((visible) => !visible)
            }
          >
            <span aria-hidden="true">🔔</span>
          </button>
          {mostrarNotificaciones && (
            <div className="notifications-menu" role="status">
              {amistades.recibidas.length === 0 ? (
                "No tienes invitaciones pendientes."
              ) : (
                <div className="notification-list">
                  {amistades.recibidas.map((invitacion) => (
                    <div className="notification-item" key={invitacion.id}>
                      <span>
                        {invitacion.nombre_visible} (
                        {invitacion.nombre_usuario}) te invitó a ser su amigo.
                      </span>
                      <div>
                        <button
                          className="account-primary"
                          type="button"
                          onClick={() => void responder(invitacion, true)}
                        >
                          Aceptar
                        </button>
                        <button
                          className="account-secondary"
                          type="button"
                          onClick={() => void responder(invitacion, false)}
                        >
                          Rechazar
                        </button>
                      </div>
                    </div>
                  ))}
                </div>
              )}
            </div>
          )}
        </div>
    )
}