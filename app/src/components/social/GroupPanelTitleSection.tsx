import { GrupoDTO } from "@/types/social"
import { GroupCard } from "./GroupCard";
interface GroupPanelTitleSectionProps{
    gruposActivos: GrupoDTO[];
    onSeleccionarGrupo: (grupoId: string) => void | Promise<void>;
    grupoSeleccionado: string;
}

export function GroupPanelTitleSection({gruposActivos, onSeleccionarGrupo, grupoSeleccionado}:GroupPanelTitleSectionProps){
    return (
      <section className="group-panel" aria-labelledby="my-groups-title">
        <div className="group-section-heading">
          <h2 id="my-groups-title">Mis grupos</h2>
          <p>{gruposActivos.length}</p>
        </div>
        {gruposActivos.length === 0 ? (
          <p className="group-muted">Aún no perteneces a ningún grupo.</p>
        ) : (
          <div className="group-list">
            {gruposActivos.map((grupo) => (
              <GroupCard
                key={grupo.id}
                grupo={grupo}
                seleccionado={grupo.id === grupoSeleccionado}
                onSelect={() => void onSeleccionarGrupo(grupo.id)}
              />
            ))}
          </div>
        )}
      </section>        
    )
}