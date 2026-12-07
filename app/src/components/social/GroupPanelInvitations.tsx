
import type {
  GrupoDTO,
} from "@/types/social";
import { Button } from "@/components/global/buttons/Button";


interface GroupPanelProps{
  guardando: boolean;
  invitaciones: GrupoDTO[];
  onResponderInvitacion: (
    grupoId: string,
    aceptar: boolean,
  ) => Promise<void>;
}


export function GroupPanelInvitations({invitaciones, onResponderInvitacion, guardando}:GroupPanelProps){
    return (
        <section
                className="group-panel"
                aria-labelledby="group-invitations-title"
              >
                <div className="group-section-heading">
                  <h2 id="group-invitations-title">Invitaciones</h2>
                </div>
                {invitaciones.length === 0 ? (
                  <p className="group-muted">
                    No tienes invitaciones de grupo pendientes.
                  </p>
                ) : (
                  <div className="group-invitation-list">
                    {invitaciones.map((invitacion) => (
                      <article
                        className="group-invitation-card"
                        key={invitacion.id}
                      >
                        <strong>{invitacion.nombre}</strong>
                        <small>
                          {invitacion.actividad ?? "Grupo compartido"} ·{" "}
                          {invitacion.moneda}
                        </small>
                        <div>
                          <Button
                            className="account-primary"
                            type="button"
                            disabled={guardando}
                            onClick={() =>
                              void onResponderInvitacion(invitacion.id, true)
                            }
                          >
                            Aceptar
                          </Button>  
                          <Button
                            className="account-secondary"
                            type="button"
                            disabled={guardando}
                            onClick={() =>
                              void onResponderInvitacion(invitacion.id, false)
                            }
                          >
                             Rechazar
                          </Button>
                        </div>
                      </article>
                    ))}
                  </div>
                )}
        </section>
    )
}