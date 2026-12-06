"use client";
import { AccountsSidebar } from "@/components/accounts/accounts-sidebar";
import { usePing } from "@/features/ping/usePing";
import { useAuthSession } from "@/features/auth/useAuthSession";
import "./conexion.css";
import { ConnectionSection } from "@/components/conexion/ConnectionSection";
import { ConnectionHeader } from "@/components/conexion/ConnectionHeader";

export default function ConnectionPage() {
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
    <div className="accounts-page connection-page">
      <div className="accounts-shell">
        <AccountsSidebar active="connection" sesionActiva={Boolean(usuario)} />
        <main className="accounts-workspace">
          <ConnectionHeader/>
          <ConnectionSection
            checkConnection={checkConnection}
            checkedAt={checkedAt}
            response={response}
            state={state}
          />
        </main>
      </div>
    </div>
  );
}
