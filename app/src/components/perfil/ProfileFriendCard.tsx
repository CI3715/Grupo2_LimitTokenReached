import { Button } from "@/components/global/buttons/Button"
import { UsuarioResumenDTO } from "@/types/social"

interface ProfileFriendCardProps{
    amigo: UsuarioResumenDTO; 
    eliminar: (nombreUsuario: string) => void | Promise<void>; 
}

export function ProfileFriendCard({amigo, eliminar}: ProfileFriendCardProps){
    return(
        <article className="friend-card">
                <div>
                  <strong>{amigo.nombre_visible}</strong>
                  <span>{amigo.nombre_usuario}</span>
                </div>
                <Button
                  className="account-secondary"
                  type="button"
                  onClick={() => void eliminar(amigo.nombre_usuario)}
                >
                  Eliminar
                </Button>
        </article>        
    )
}