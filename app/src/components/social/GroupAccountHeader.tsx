import type { UsuarioDTO } from "@/types/autenticacion";
import { Button } from "@/components/global/buttons/Button";
interface GroupAccountHeaderProps {
  usuario: UsuarioDTO;
  cargando: boolean;
  cargarGrupos: () => Promise<void>;
}

export function GroupAccountHeader({
  usuario,
  cargando,
  cargarGrupos,
}: GroupAccountHeaderProps) {
  return (
    <header className="accounts-header group-page-header">
      <div>
        <p className="breadcrumb">
          Inicio <span>/</span> Grupos
        </p>
        <h1>Grupos de amigos</h1>
        <p>
          Hola, {usuario.nombre_visible}. Organiza gastos compartidos y mantén
          los balances claros.
        </p>
      </div>
      <Button
        className="account-secondary"
        type="button"
        onClick={() => void cargarGrupos()}
        disabled={cargando}
      >
        {cargando ? "Actualizando…" : "Actualizar"}
      </Button>
    </header>
  );
}