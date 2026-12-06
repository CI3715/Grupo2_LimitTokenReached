import { ComponentProps } from "react";
import { ReautenticacionOnlineForm } from "../auth/ReautenticacionOnlineForm";
import { Button } from "@/components/global/buttons/Button";

interface GroupPageErrorProps {
  mensaje: string;
  requiereSesionOnline: boolean;
  sesionActiva: boolean;
  cargando: boolean;
  onReautenticar: ComponentProps<
    typeof ReautenticacionOnlineForm
  >["onSubmit"];
  onReintentar: () => void | Promise<void>;
}

export function GroupPageError({
  mensaje,
  requiereSesionOnline,
  sesionActiva,
  cargando,
  onReautenticar,
  onReintentar,
}: GroupPageErrorProps) {
  return (
        <div className="group-page-error" role="alert">
        <p>{mensaje}</p>
      {requiereSesionOnline && sesionActiva && (
        <ReautenticacionOnlineForm onSubmit={onReautenticar} />
                  )}
                <Button
                    className="account-secondary"
                    type="button"
                    onClick={() => void onReintentar()}
                    disabled={cargando}
                >
                    {cargando ? "Revisando conexión…" : "Reintentar carga"}
                </Button>
        </div>
  );
}