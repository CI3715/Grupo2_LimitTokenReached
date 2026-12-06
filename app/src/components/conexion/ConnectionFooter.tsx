import { Button } from "../global/buttons/Button"
import { ConnectionState } from "@/types/ping"

interface ConnectionFooterProps{
    state: ConnectionState;
    checkConnection: () => Promise<void>;
    checkedAt: string; 
}

export function ConnectionFooter({state, checkedAt, checkConnection}:ConnectionFooterProps) {
      return(
      <footer className="connection-panel-footer">
            <span>Última comprobación: {checkedAt}</span>
                <Button
                    className="account-primary"
                    type="button"
                    disabled={state.status === "loading"}
                    onClick={checkConnection}
                >
                    {state.status === "loading"
                      ? "Comprobando…"
                      : "Verificar Conexión con el Servidor"}
                </Button>
     </footer>
     )
}

