import type { ComponentProps } from "react";

import { GroupDetail } from "@/components/social/GroupDetail";

type GroupDetailProps = ComponentProps<typeof GroupDetail>;

type GroupContentSectionProps = Pick<
  GroupDetailProps,
  | "usuarioActual"
  | "amigos"
  | "pending"
  | "gastoFeedback"
  | "sync"
  | "onInvite"
  | "onRegisterExpense"
  | "onPreview"
> & {
  cargandoDetalle: boolean;
  detalle: GroupDetailProps["detalle"] | null;
};

export function GroupContentSection({
  cargandoDetalle,
  detalle,
  ...groupDetailProps
}: GroupContentSectionProps) {
  return (
    <section className="groups-content">
      {cargandoDetalle ? (
        <p className="group-empty" role="status">
          Cargando grupo…
        </p>
      ) : detalle ? (
        <GroupDetail detalle={detalle} {...groupDetailProps} />
      ) : (
        <div className="group-empty">
          <span aria-hidden="true">◎</span>
          <h2>Selecciona un grupo</h2>
          <p>Elige un grupo para ver sus miembros, gastos y balances.</p>
        </div>
      )}
    </section>
  );
}
