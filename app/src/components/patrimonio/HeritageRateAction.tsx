import type { ComponentProps } from "react";
import { Button } from "../global/buttons/Button";
import { RegistrarTasaForm } from "@/components/patrimonio/RegistrarTasaForm";
import type { Currency } from "@/types/accounts";
import type { TasaFaltante } from "@/types/patrimonio";

interface HeritageRateActionProps {
  rateFormOpen: boolean;
  toggleRateForm: () => void;
  date: string;
  currencies: Currency[];
  missingRates: TasaFaltante[];
  onRegister: ComponentProps<typeof RegistrarTasaForm>["onRegister"];
}

export function HeritageRateAction({
  rateFormOpen,
  toggleRateForm,
  date,
  currencies,
  missingRates,
  onRegister,
}: HeritageRateActionProps) {
  return (
    <div className="patrimonio-rate-actions">
      <Button
        className="patrimonio-register-rate-button"
        type="button"
        aria-expanded={rateFormOpen}
        aria-controls="registrar-tasa-form"
        onClick={toggleRateForm}
      >
        {rateFormOpen ? "Cerrar formulario" : "Registrar tasa"}
      </Button>
      {rateFormOpen && (
        <RegistrarTasaForm
          key={`${date}-${currencies.map((currency) => currency.codigo).join(",")}`}
          currencies={currencies}
          initialOrigin={missingRates[0]?.moneda_origen}
          initialDestination={missingRates[0]?.moneda_destino}
          initialDate={date}
          onRegister={onRegister}
        />
      )}
    </div>
  );
}