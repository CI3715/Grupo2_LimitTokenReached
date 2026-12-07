import { GrupoDTO } from "@/types/social";
import { Button } from "../global/buttons/Button";

interface GroupCardProps{
  grupo: GrupoDTO;
  seleccionado: boolean;
  onSelect: () => void;
}

export function GroupCard({
  grupo,
  seleccionado,
  onSelect,
}: GroupCardProps) {
  return (
    <Button
    className={`group-list-card${seleccionado ? " is-selected" : ""}`}
      type="button"
      aria-pressed={seleccionado}
      onClick={onSelect}
      >
        <span className="group-list-icon" aria-hidden="true">
        ◎
      </span>
      <span>
        <strong>{grupo.nombre}</strong>
        <small>
          {grupo.actividad ?? "Grupo compartido"} · {grupo.moneda}
        </small>
      </span>
      <span aria-hidden="true">›</span>
    </Button>
    
  );
}
