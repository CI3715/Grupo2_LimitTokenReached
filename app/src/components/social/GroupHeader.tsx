import { DetalleGrupoDTO } from "@/types/social"

interface GroupHeaderProps{
    detalle: DetalleGrupoDTO;
}

export function GroupHeader({detalle}:GroupHeaderProps){
    return (
        <header className="group-detail-header">
        <div>
          <p className="group-eyebrow">{detalle.actividad ?? "Grupo compartido"}</p>
          <h2>{detalle.nombre}</h2>
          {detalle.descripcion && <p>{detalle.descripcion}</p>}
        </div>
        <span className="group-currency">{detalle.moneda}</span>
        </header>
    )
}