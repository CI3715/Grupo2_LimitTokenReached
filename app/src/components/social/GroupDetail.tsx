"use client";
import { GroupHeader } from "@/components/social/GroupHeader";
import { GroupBalanceSection } from "./GroupBalanceSection";
import { GroupPanelSection } from "@/components/social/GroupPanelSection";
import { GroupExpenseForm } from "@/components/social/GroupForms";
import { GroupExpenseSection } from "./GroupExpenseSection";
import { Props } from "@/types/social";

import { LinkAccountSection } from "@/components/social/LinkAcountSection";

export function GroupDetail({
  detalle,
  usuarioActual,
  amigos,
  pending,
  gastoFeedback,
  sync,
  onInvite,
  onRegisterExpense,
  onPreview,
}: Props) {
  const miembroActual = detalle.miembros.find(
    (miembro) => miembro.nombre_usuario === usuarioActual,
  );
  const esAdministrador = miembroActual?.rol === "administrador";
  const nombresMiembros = detalle.miembros.map(
    (miembro) => miembro.nombre_usuario,
  );
  const cuentasElegibles = sync.cuentas.filter(
    (cuenta) => cuenta.activa && cuenta.moneda_codigo === detalle.moneda,
  );
  const cuentaVinculada = cuentasElegibles.find(
    (cuenta) => cuenta.id === sync.seleccion,
  );

  return (
    <div className="group-detail">
      <GroupHeader detalle={detalle}/>
      <LinkAccountSection
        cuentaVinculada={cuentaVinculada}
        cuentasElegibles={cuentasElegibles}
        sync={sync}
      />
      <GroupPanelSection
        amigos={amigos}
        detalle={detalle}
        esAdministrador={esAdministrador}
        nombresMiembros={nombresMiembros}
        onInvite={onInvite}
        pending={pending}
        usuarioActual={usuarioActual}
      />
      <GroupBalanceSection 
        detalle={detalle}
      />

      <GroupExpenseForm
        key={detalle.id}
        miembros={detalle.miembros}
        moneda={detalle.moneda}
        pending={pending}
        feedback={gastoFeedback}
        onSubmit={onRegisterExpense}
        onPreview={onPreview}
      />

      <GroupExpenseSection detalle={detalle}/>
    </div>
  );
}
