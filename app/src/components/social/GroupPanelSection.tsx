import { InviteMemberForm } from "@/components/social/GroupForms"
import type { DetalleGrupoDTO, UsuarioResumenDTO } from "@/types/social"

interface GroupPanelSectionProps{
    detalle:DetalleGrupoDTO;
    esAdministrador:boolean; 
    amigos:UsuarioResumenDTO[];
    usuarioActual: string;
    nombresMiembros:string[];
    pending:boolean;
    onInvite: (nombreUsuario:string) => Promise<boolean>;


}

export function GroupPanelSection({
    detalle,
    esAdministrador, 
    amigos, 
    usuarioActual, 
    nombresMiembros, 
    pending, 
    onInvite,
}:GroupPanelSectionProps){
    return (
        <section className="group-panel" aria-labelledby="group-members-title">
            <div className="group-section-heading">
                <h3 id="group-members-title">Miembros</h3>
                <p>{detalle.miembros.length} miembros aceptados</p>
            </div>
            <div className="group-member-list">
                {detalle.miembros.map((miembro) => (
                <article
                    className="group-member-card"
                    key={miembro.nombre_usuario}
                >
                    <span className="group-avatar" aria-hidden="true">
                        {miembro.nombre_visible.slice(0, 1).toUpperCase()}
                    </span>
                    <span>
                        <strong>{miembro.nombre_visible}</strong>
                        <small>@{miembro.nombre_usuario}</small>
                    </span>
                      {miembro.rol === "administrador" && (
                        <span className="group-role">Admin</span>
                      )}
                    </article>
                  ))}
                </div>
                {esAdministrador && (
                  <div className="group-invite-member">
                    <InviteMemberForm
                      amigos={amigos}
                      excluidos={[usuarioActual, ...nombresMiembros]}
                      pending={pending}
                      onInvite={onInvite}
                    />
                  </div>
                )}
        </section>
    )
}