"use client";

import { ReportChartCard, type ReportTableRow } from "@/components/informes/ReportChartCard";
import {
  PatrimonyCompositionBars,
  PatrimonyEvolutionLine,
} from "@/components/informes/ReportCharts";
import type { Currency } from "@/types/accounts";
import type { ReportePatrimonio } from "@/types/informes";
import { formatReportMonth } from "@/utils/reportDates";
import { formatReportAmount, rateMissingLabel } from "@/utils/formatReportAmount";

export function PatrimonyReportCharts({
  report,
  currencies,
}: {
  report: ReportePatrimonio;
  currencies: Currency[];
}) {
  const decimals = currencies.find(
    (currency) => currency.codigo === report.moneda_base,
  )?.decimales ?? 2;
  const compositionRows: ReportTableRow[] = report.composicion.map((account) => ({
    key: account.cuenta_id,
    label: account.nombre_cuenta,
    values: [
      account.valor_base === null
        ? "No dibujado"
        : formatReportAmount(account.valor_base, report.moneda_base, decimals),
      formatReportAmount(
        account.saldo_moneda,
        account.moneda,
        currencies.find((currency) => currency.codigo === account.moneda)?.decimales ?? 2,
      ),
    ],
    note: account.tasa_faltante
      ? rateMissingLabel([account.tasa_faltante])
      : account.valor_base === null
        ? "Sin datos"
        : undefined,
  }));
  const evolutionRows: ReportTableRow[] = report.evolucion_mensual.map((month) => ({
    key: month.mes,
    label: formatReportMonth(month.mes),
    values: [
      month.total_consolidado === null
        ? "No dibujado"
        : formatReportAmount(month.total_consolidado, report.moneda_base, decimals),
    ],
    note: month.tasas_faltantes.length > 0
      ? rateMissingLabel(month.tasas_faltantes)
      : month.total_consolidado === null
        ? "Sin datos"
        : undefined,
  }));

  return (
    <div className="report-chart-grid">
      {report.composicion.length > 0 ? (
        <ReportChartCard
          title="Composición del patrimonio"
          description={`Saldos por cuenta valorados al ${report.fecha_hasta} en ${report.moneda_base}.`}
          chart={
            <PatrimonyCompositionBars
              labels={report.composicion.map((account) =>
                account.valor_base === null ? `${account.nombre_cuenta} ⚠` : account.nombre_cuenta,
              )}
              values={report.composicion.map((account) => account.valor_base)}
              currency={report.moneda_base}
            />
          }
          columns={["Valor en moneda base", "Saldo en moneda de cuenta"]}
          rows={compositionRows}
        />
      ) : (
        <p className="report-empty-state">No hay cuentas con patrimonio en el rango seleccionado.</p>
      )}
      {report.evolucion_mensual.length > 0 ? (
        <ReportChartCard
          title="Evolución mensual del patrimonio"
          description="Patrimonio consolidado al cierre de cada mes; los meses sin tasa quedan sin valor."
          chart={
            <PatrimonyEvolutionLine
              labels={report.evolucion_mensual.map((month) =>
                month.total_consolidado === null
                  ? `${formatReportMonth(month.mes)} ⚠`
                  : formatReportMonth(month.mes),
              )}
              values={report.evolucion_mensual.map((month) => month.total_consolidado)}
              currency={report.moneda_base}
            />
          }
          columns={["Patrimonio al cierre"]}
          rows={evolutionRows}
        />
      ) : (
        <p className="report-empty-state">No hay cierres mensuales completos en este rango.</p>
      )}
    </div>
  );
}
