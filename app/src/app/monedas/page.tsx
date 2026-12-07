"use client";
import { MoneyHeader } from "@/components/monedas/MoneyHeader";
import { CurrencyCreateSection } from "@/components/monedas/CurrencyCreateSection";
import { CurrencyCatalogSection } from "@/components/monedas/CurrencyCatalogSection";
import { AccountsSidebar } from "@/components/accounts/accounts-sidebar";
import { useCurrencies } from "@/features/currencies/useCurrencies";
import { useAuthSession } from "@/features/auth/useAuthSession";
import "./monedas.css";

export default function MonedasPage() {
  const { usuario } = useAuthSession();
  const { currencies, error, notice, loading, submit } = useCurrencies();

  return (
    <div className="accounts-page patrimonio-page monedas-page">
      <div className="accounts-shell">
        <AccountsSidebar active="monedas" sesionActiva={Boolean(usuario)} />
        <main className="accounts-workspace">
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
        </main>
      </div>
    </div>
  );
}
