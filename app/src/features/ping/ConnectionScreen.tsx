"use client";

import { DashboardShell } from "@/components/accounts/DashboardShell";
import { usePing } from "@/features/ping/usePing";
import { useAuthSession } from "@/features/auth/useAuthSession";
import { ConnectionSection } from "@/components/conexion/ConnectionSection";
import { ConnectionHeader } from "@/components/conexion/ConnectionHeader";

export function ConnectionScreen() {
  const { state, checkConnection } = usePing();
  const { usuario } = useAuthSession();
  const response = state.status === "success" ? state.data : null;
  const checkedAt = response
    ? new Intl.DateTimeFormat("es-VE", {
        dateStyle: "short",
        timeStyle: "medium",
      }).format(new Date(response.timestamp))
    : "sin registros";

  return (
    <DashboardShell
      pageClassName="connection-page"
      active="connection"
      sesionActiva={Boolean(usuario)}
    >
      <ConnectionHeader/>
      <ConnectionSection
        checkConnection={checkConnection}
        checkedAt={checkedAt}
        response={response}
        state={state}
      />
    </DashboardShell>
  );
}
