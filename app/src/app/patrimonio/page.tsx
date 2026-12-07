"use client";

import { AccountsSidebar } from "@/components/accounts/accounts-sidebar";
import { HeritageSummary } from "@/components/patrimonio/HeritageSummary";
import { PatrimonioTableScroll } from "@/components/patrimonio/PatrimonioTableScroll";
import { usePatrimonio } from "@/features/patrimonio/usePatrimonio";
import { HeritageWarning } from "@/components/patrimonio/HeritageWarning";
import { HeritageRateAction } from "@/components/patrimonio/HeritageRateAction";
import { HeritageHeader } from "@/components/patrimonio/HeritageHeader";
import "./patrimonio.css";

export default function PatrimonioPage() {
  const {
    usuario,
    perfilLocalId,
    date,
    setDate,
    todayDate,
    data,
    currencies,
    error,
    changingBase,
    rateNotice,
    cargandoDatos,
    rateFormOpen,
    hasMissingRates,
    missingRateLabels,
    formattedTotal,
    missingRates,
    tables,
    handleBaseCurrencyChange,
    handleRegisterRate,
    toggleRateForm,
  } = usePatrimonio();

  return (
    <div className="accounts-page patrimonio-page">
      <div className="accounts-shell">
        <AccountsSidebar
          active="patrimonio"
          sesionActiva={Boolean(usuario)}
          modoLocal={!usuario && Boolean(perfilLocalId)}
        />
        <main className="accounts-workspace">
          {rateNotice && (
            <p className="floating-notice" role="status">
              {rateNotice}
            </p>
          )}
          <HeritageHeader
            date={date}
            changingBase={changingBase}
            currencies={currencies}
            data={data}
            handleBaseCurrencyChange={handleBaseCurrencyChange}
            setDate={setDate}
            todayDate={todayDate}
          />
          {cargandoDatos && (
            <p className="accounts-feedback">Consultando patrimonio...</p>
          )}
          {!cargandoDatos && error && (
            <p className="accounts-feedback" role="alert">
              {error}
            </p>
          )}
          {!cargandoDatos && !error && data && (
            <>
              <HeritageSummary
                baseCurrency={data.moneda_base}
                date={date}
                formattedTotal={formattedTotal}
              />

              {hasMissingRates && (
                <HeritageWarning missingRateLabels={missingRateLabels}/>
              )}

              {currencies.length > 1 && (
                <HeritageRateAction
                  currencies={currencies}
                  date={date}
                  missingRates={missingRates}
                  onRegister={handleRegisterRate}
                  rateFormOpen={rateFormOpen}
                  toggleRateForm={toggleRateForm}
                />
              )}
              <PatrimonioTableScroll
                data={data}
                tables={tables}
              />
            </>
          )}
        </main>
      </div>
    </div>
  );
}
