"use client";

import { useCallback, useEffect, useRef, useState } from "react";
import { AccountsSidebar } from "@/components/accounts/accounts-sidebar";
import { ReportChartCard, type ReportTableRow } from "@/components/informes/ReportChartCard";
import { MonthlyIncomeExpenseBars } from "@/components/informes/ReportCharts";
import { ReportFilters } from "@/components/informes/ReportFilters";
import { useAuthSession } from "@/features/auth/useAuthSession";
import { formatReportMonth, twelveCompleteMonths } from "@/utils/reportDates";
import { getMonthlyEvolutionReport } from "@/services/informes";
import { listAccounts } from "@/services/listAccounts";
import { listCurrencies } from "@/services/listCurrencies";
import type { Account, Currency } from "@/types/accounts";
import type { ReporteEvolucionMensual } from "@/types/informes";
import { formatReportAmount, rateMissingLabel } from "@/utils/formatReportAmount";
import "../informes.css";

export default function EvolucionMensualPage() {
  const { usuario, perfilLocalId, cargando: authLoading } = useAuthSession();
  const [initialRange] = useState(twelveCompleteMonths);
  const [from, setFrom] = useState(initialRange.from);
  const [to, setTo] = useState(initialRange.to);
  const [accountId, setAccountId] = useState("");
  const [accounts, setAccounts] = useState<Account[]>([]);
  const [currencies, setCurrencies] = useState<Currency[]>([]);
  const [report, setReport] = useState<ReporteEvolucionMensual | null>(null);
  const [reportProfileId, setReportProfileId] = useState<string | null>(null);
  const [loading, setLoading] = useState(true);
  const [error, setError] = useState("");
  const requestId = useRef(0);

  const loadReport = useCallback(async () => {
    if (!perfilLocalId) return;
    const currentRequest = ++requestId.current;
    setLoading(true);
    setError("");
    setReport(null);
    setReportProfileId(null);
    if (!from || !to || from > to) {
      setError("Indica un rango de fechas válido.");
      setLoading(false);
      return;
    }

    try {
      const result = await getMonthlyEvolutionReport({
        fecha_desde: from,
        fecha_hasta: to,
        cuenta_id: accountId || null,
      });
      if (currentRequest === requestId.current) {
        setReport(result);
        setReportProfileId(perfilLocalId);
      }
    } catch (caught: unknown) {
      if (currentRequest !== requestId.current) return;
      console.error("No se pudo consultar la evolución mensual.", caught);
      setError("No se pudo consultar el informe. Intenta nuevamente.");
    } finally {
      if (currentRequest === requestId.current) setLoading(false);
    }
  }, [accountId, from, perfilLocalId, to]);

  useEffect(() => {
    if (authLoading || !perfilLocalId) return;
    const request = window.setTimeout(() => void loadReport(), 0);
    return () => window.clearTimeout(request);
  }, [authLoading, loadReport, perfilLocalId]);

  useEffect(() => {
    if (!perfilLocalId) return;
    let active = true;
    void Promise.all([listAccounts(), listCurrencies()])
      .then(([nextAccounts, nextCurrencies]) => {
        if (!active) return;
        setAccounts(nextAccounts);
        setCurrencies(nextCurrencies);
      })
      .catch((caught: unknown) => {
        if (!active) return;
        console.error("No se pudieron cargar los datos auxiliares del informe.", caught);
        setError("No se pudieron cargar las cuentas o monedas.");
      });
    return () => {
      active = false;
    };
  }, [perfilLocalId]);

  const currentReport =
    !authLoading && perfilLocalId && reportProfileId === perfilLocalId
      ? report
      : null;
  const currencyDecimals = currencies.find(
    (currency) => currency.codigo === currentReport?.moneda_base,
  )?.decimales ?? 2;
  const rows: ReportTableRow[] = (currentReport?.meses ?? []).map((month) => ({
    key: month.mes,
    label: formatReportMonth(month.mes),
    values: [
      month.ingresos === null
        ? "No dibujado"
        : formatReportAmount(month.ingresos, currentReport?.moneda_base ?? "", currencyDecimals),
      month.gastos === null
        ? "No dibujado"
        : formatReportAmount(month.gastos, currentReport?.moneda_base ?? "", currencyDecimals),
      month.resultado_neto === null
        ? "No dibujado"
        : formatReportAmount(month.resultado_neto, currentReport?.moneda_base ?? "", currencyDecimals),
    ],
    note: month.tasas_faltantes.length > 0
      ? rateMissingLabel(month.tasas_faltantes)
      : undefined,
  }));

  return (
    <div className="accounts-page reports-page">
      <div className="accounts-shell">
        <AccountsSidebar
          active="informes"
          sesionActiva={Boolean(usuario)}
          modoLocal={!usuario && Boolean(perfilLocalId)}
        />
        <main className="accounts-workspace">
          <header className="accounts-header">
            <div>
              <p className="breadcrumb">Informes / Evolución mensual</p>
              <h1>Evolución mensual</h1>
              <p>Ingresos, gastos y resultado neto en moneda base.</p>
            </div>
          </header>
          <ReportFilters
            from={from}
            setFrom={setFrom}
            to={to}
            setTo={setTo}
            accountId={accountId}
            setAccountId={setAccountId}
            accounts={accounts}
          />
          {loading && <p className="accounts-feedback">Consultando evolución mensual…</p>}
          {!loading && error && <p className="accounts-feedback" role="alert">{error}</p>}
          {!loading && !error && currentReport && (
            !currentReport.hay_datos ? (
              <p className="report-empty-state">No hay movimientos en el rango seleccionado.</p>
            ) : (
              <>
                <p className="report-currency">Montos en {currentReport.moneda_base}</p>
                <ReportChartCard
                  title="Ingresos y gastos por mes"
                  description="Las barras comparan ingresos y gastos; el resultado neto se consulta en la tabla."
                  chart={
                    <MonthlyIncomeExpenseBars
                      labels={currentReport.meses.map((month) =>
                        month.tasas_faltantes.length > 0
                          ? `${formatReportMonth(month.mes)} ⚠`
                          : formatReportMonth(month.mes),
                      )}
                      income={currentReport.meses.map((month) => month.ingresos)}
                      expenses={currentReport.meses.map((month) => month.gastos)}
                      currency={currentReport.moneda_base}
                    />
                  }
                  columns={["Ingresos", "Gastos", "Resultado neto"]}
                  rows={rows}
                />
                {currentReport.meses.some((month) => month.tasas_faltantes.length > 0) && (
                  <p className="report-missing-rate" role="status">
                    Los meses con una tasa faltante no se dibujan; consulta el detalle en la tabla.
                  </p>
                )}
              </>
            )
          )}
        </main>
      </div>
    </div>
  );
}
