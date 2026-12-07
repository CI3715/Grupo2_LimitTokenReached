import { UseFormReturn } from "react-hook-form";
import { ReautenticacionOnlineForm } from "@/components/auth/ReautenticacionOnlineForm";
import { ListaAmistadesDTO } from "@/types/social";
import { ProfileFriendCard } from "@/components/perfil/ProfileFriendCard";
import { Button } from "@/components/global/buttons/Button";
interface ProfileFriendSectionProps{
    errorSocial:string;
    requiereSesionOnline: boolean;
    reautenticarOnline: (contrasena: string, form: UseFormReturn<{
        contrasena: string;
    }>) => void | Promise<void>;
    recargarAmistades: () => void | Promise<void>; 
    cargandoAmistades: boolean; 
    amistades: ListaAmistadesDTO; 
    eliminar: (nombreUsuario: string) => void | Promise<void>; 
    

}

export function ProfileFriendSection({
    errorSocial, 
    requiereSesionOnline, 
    reautenticarOnline, 
    recargarAmistades,
    cargandoAmistades,
    amistades, 
    eliminar,
}: ProfileFriendSectionProps){
    return (
      <section className="friends-section" aria-labelledby="friends-title">
        <div className="section-heading">
          <h2 id="friends-title">Amigos</h2>
        </div>
        {errorSocial && (
          <>
            <p className="profile-social-error" role="alert">
              {errorSocial}
            </p>
            {requiereSesionOnline && (
              <ReautenticacionOnlineForm onSubmit={reautenticarOnline} />
            )}
            <Button
              className="account-secondary profile-retry"
              type="button"
              onClick={() => void recargarAmistades()}
              disabled={cargandoAmistades}
            >
              {cargandoAmistades
                ? "Revisando conexión…"
                : "Reintentar carga"}
            </Button>
          </>
        )}
        {cargandoAmistades ? (
          <p className="profile-loading" role="status">
            Cargando amistades…
          </p>
        ) : amistades.amigos.length > 0 ? (
          <div className="friends-list">
            {amistades.amigos.map((amigo) => (
              <ProfileFriendCard amigo={amigo} eliminar={eliminar} key={amigo.nombre_usuario}/>
            ))}
          </div>
        ) : errorSocial ? null : (
          <div className="friends-empty">
            <p>Aún no tienes amigos.</p>
            <span>Cuando agregues amigos, aparecerán aquí.</span>
          </div>
        )}
      </section>        
    )
}