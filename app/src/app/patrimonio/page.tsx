"use client";

import { AccountsSidebar } from "@/components/accounts/accounts-sidebar";
import { HeritageSummary } from "@/components/patrimonio/HeritageSummary";
import { PatrimonioTableScroll } from "@/components/patrimonio/PatrimonioTableScroll";
import { usePatrimonio } from "@/features/patrimonio/usePatrimonio";
import { HeritageWarning } from "@/components/patrimonio/HeritageWarning";
import { HeritageRateAction } from "@/components/patrimonio/HeritageRateAction";
import { HeritageHeader } from "@/components/patrimonio/HeritageHeader";
import { PatrimonyReportCharts } from "@/components/patrimonio/PatrimonyReportCharts";
import { ReportFilters } from "@/components/informes/ReportFilters";
import "../informes/informes.css";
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
    accounts,
    chartFrom,
    setChartFrom,
    chartTo,
    setChartTo,
    chartAccountId,
    setChartAccountId,
    chartReport,
    chartLoading,
    chartError,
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
          <section className="patrimonio-report-section">
            <header>
              <h2>Informe de patrimonio</h2>
              <p>Composición por cuenta y evolución al cierre de cada mes.</p>
            </header>
            <ReportFilters
              from={chartFrom}
              setFrom={setChartFrom}
              to={chartTo}
              setTo={setChartTo}
              accountId={chartAccountId}
              setAccountId={setChartAccountId}
              accounts={accounts}
            />
            {chartLoading && <p className="accounts-feedback">Consultando informe de patrimonio…</p>}
            {!chartLoading && chartError && (
              <p className="accounts-feedback" role="alert">{chartError}</p>
            )}
            {!chartLoading && !chartError && chartReport && (
              chartReport.hay_datos ? (
                <PatrimonyReportCharts report={chartReport} currencies={currencies} />
              ) : (
                <p className="report-empty-state">No hay patrimonio para mostrar en este rango.</p>
              )
            )}
          </section>
        </main>
      </div>
    </div>
  );
}
