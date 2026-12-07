import { CreateGroupForm } from "@/components/social/GroupForms";
import type {
  CrearGrupoRequestDTO,
  GrupoDTO,
} from "@/types/social";
import { GroupPanelInvitations } from "@/components/social/GroupPanelInvitations";
import { GroupPanelTitleSection } from "@/components/social/GroupPanelTitleSection";
interface GroupsNavigationAsideProps {
  guardando: boolean;
  invitaciones: GrupoDTO[];
  gruposActivos: GrupoDTO[];
  grupoSeleccionado: string;
  onCrear: (datos: CrearGrupoRequestDTO) => Promise<boolean>;
  onResponderInvitacion: (
    grupoId: string,
    aceptar: boolean,
  ) => Promise<void>;
  onSeleccionarGrupo: (grupoId: string) => void | Promise<void>;
}

export function GroupsNavigationAside({
  guardando,
  invitaciones,
  gruposActivos,
  grupoSeleccionado,
  onCrear,
  onResponderInvitacion,
  onSeleccionarGrupo,
}: GroupsNavigationAsideProps) {
  return (
    <aside className="groups-navigation">
      <CreateGroupForm pending={guardando} onCreate={onCrear} />
      <GroupPanelInvitations
        guardando={guardando}
        onResponderInvitacion={
            onResponderInvitacion
        }
        invitaciones={invitaciones}
      />
      
      <GroupPanelTitleSection
        grupoSeleccionado={grupoSeleccionado}
        gruposActivos={gruposActivos}
        onSeleccionarGrupo={onSeleccionarGrupo}
      />
    </aside>
  );
}
