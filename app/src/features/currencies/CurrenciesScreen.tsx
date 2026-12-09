"use client";

import { MoneyHeader } from "@/components/monedas/MoneyHeader";
import { CurrencyCreateSection } from "@/components/monedas/CurrencyCreateSection";
import { CurrencyCatalogSection } from "@/components/monedas/CurrencyCatalogSection";
import { DashboardShell } from "@/components/accounts/DashboardShell";
import { useCurrencies } from "@/features/currencies/useCurrencies";
import { useAuthSession } from "@/features/auth/useAuthSession";

export function CurrenciesScreen() {
  const { usuario } = useAuthSession();
  const { currencies, error, notice, loading, submit } = useCurrencies();

  return (
    <DashboardShell
      pageClassName="patrimonio-page monedas-page"
      active="monedas"
      sesionActiva={Boolean(usuario)}
    >
      <MoneyHeader/>

      <CurrencyCreateSection
        error={error}
        notice={notice}
        onSubmit={submit}
      />
      <CurrencyCatalogSection
        currencies={currencies}
        loading={loading}
      />
    </DashboardShell>
  );
}
