import { UsuarioResumenDTO } from "@/types/social";
import { SetStateAction } from "react";

interface ProfileFriendSearchResultProps{
    usuarioEncontrado: UsuarioResumenDTO;
    setBusquedaAmigo: (value: SetStateAction<string>) => void
    invitar: (nombreUsuario: string) => Promise<boolean>
} 

export function ProfileFriendSearchResult(
    {usuarioEncontrado, setBusquedaAmigo, invitar}: ProfileFriendSearchResultProps
){
    return (
        <div className="friend-search-result">
            <div>
              <strong>{usuarioEncontrado.nombre_visible}</strong>
              <span>{usuarioEncontrado.nombre_usuario}</span>
            </div>
            <button
              className="account-primary"
              type="button"
              onClick={async () => {
                const enviada = await invitar(
                  usuarioEncontrado.nombre_usuario,
                );
                if (enviada) setBusquedaAmigo("");
              }}
            >
              Agregar
            </button>
        </div>
    )
}