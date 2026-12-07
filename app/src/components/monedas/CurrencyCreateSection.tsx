import type { ComponentProps } from "react";

import { CurrencyForm } from "@/components/currencies/CurrencyForm";

interface CurrencyCreateSectionProps {
  error: string;
  notice: string;
  onSubmit: ComponentProps<typeof CurrencyForm>["onSubmit"];
}

export function CurrencyCreateSection({
  error,
  notice,
  onSubmit,
}: CurrencyCreateSectionProps) {
  return (
    <section
      className="currency-create-panel"
      aria-labelledby="create-currency-title"
    >
      <h2 id="create-currency-title">Agregar moneda propia</h2>
      {error && (
        <p className="accounts-feedback tasas-error" role="alert">
          {error}
        </p>
      )}
      {notice && (
        <p className="floating-notice" role="status">
          {notice}
        </p>
      )}
      <CurrencyForm onSubmit={onSubmit} />
    </section>
  );
}
