import { ConnectionDetails } from "@/components/conexion/ConnectionDetails"
import { ConnectionFooter } from "@/components/conexion/ConnectionFooter"
import type { ConnectionState, PingResponse } from "@/types/ping";

interface ConnectionSectionProps{
    state: ConnectionState; 
    response: PingResponse | null;
    checkConnection: () => Promise<void>;
    checkedAt: string;
}

const statusCopy: Record<ConnectionState["status"], string> = {
  idle: "Sin comprobar",
  loading: "Comprobando…",
  success: "Conectado",
  error: "Sin conexión",
};
export function ConnectionSection({state, response, checkConnection, checkedAt}:ConnectionSectionProps){

    return(
        <section
            className="connection-panel"
            aria-labelledby="connection-title"
        >
            <div className="connection-panel-heading">
                <div className="connection-server-icon" aria-hidden="true">
                        ⌁
                </div>
                <div>
                    <h2 id="connection-title">Estado de conexión</h2>
                    <p>Conexión de la aplicación</p>
                </div>
                <span
                    className={`connection-status connection-status-${state.status}`}
                    role="status"
                    >
                        {statusCopy[state.status]}
                </span>
            </div>
            <div className="connection-panel-body">
                <p>
                    Comprueba la conexión para conocer su estado actual.
                </p>
                    {state.status === "error" && (
                        <p className="connection-error" role="alert">
                          {state.message}
                        </p>
                      )}
                      {response && (
                        <ConnectionDetails
                          response={response}
                          responseTime="Tiempo de Respuesta"
                          serverMessage="Mensaje del Servidor"
                          serverState="Estado del Servidor"
                          serverVersion="Version del Servidor"
                        />
                      )}
                    </div>
                    <ConnectionFooter
                      checkConnection={checkConnection}
                      checkedAt={checkedAt}
                      state={state}
                    />
        </section>
    )
}