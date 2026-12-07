import { Button } from "@/components/global/buttons/Button"
import { UsuarioDTO } from "@/types/autenticacion";

interface ProfileHeaderProps{
    salir: () => Promise<void>; 
    usuario: UsuarioDTO;
}

export function ProfileHeader({salir, usuario}: ProfileHeaderProps){
    return (
        <header className="accounts-header tasas-header">
            <div>
              <p className="breadcrumb">
                Inicio <span>/</span> Mi perfil
              </p>
              <h1>{usuario.nombre_visible}</h1>
              <p className="profile-heading-subtitle">
                {usuario.nombre_usuario}
              </p>
            </div>
            <Button
              className="account-primary"
              type="button"
              onClick={() => void salir()}                
            >
                Cerrar sesión
            </Button> 
        </header>

    )
}