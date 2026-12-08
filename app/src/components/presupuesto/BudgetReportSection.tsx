import type { Dispatch, SetStateAction } from "react";
import type { Account, Currency } from "@/types/accounts";
import type {
  EstadoPresupuesto,
  ReporteGastoCategorias,
} from "@/types/budgets";
import { ExpenseBars } from "@/components/informes/ReportCharts";
import { ReportChartCard, type ReportTableRow } from "@/components/informes/ReportChartCard";
import { amountForChart, rateMissingLabel } from "@/utils/formatReportAmount";

interface BudgetReportSectionProps {
  reportFrom: string;
  setReportFrom: Dispatch<SetStateAction<string>>;
  reportTo: string;
  setReportTo: Dispatch<SetStateAction<string>>;
  accountId: string;
  setAccountId: Dispatch<SetStateAction<string>>;
  accounts: Account[];
  report: ReporteGastoCategorias | null;
  reportCategoryId: string;
  setReportCategoryId: Dispatch<SetStateAction<string>>;
  reportProfileId: string | null;
  perfilLocalId: string | null;
  currencies: Currency[];
  amountFromScaled: (value: number | null, currency: string, currencies: Currency[]) => string;
  statusLabel: (status: EstadoPresupuesto | null) => string;
}

export function BudgetReportSection({
  reportFrom,
  setReportFrom,
  reportTo,
  setReportTo,
  accountId,
  setAccountId,
  setReportCategoryId,
  accounts,
  report,
  reportCategoryId,
  reportProfileId,
  perfilLocalId,
  currencies,
  amountFromScaled,
  statusLabel,
}: BudgetReportSectionProps) {
  const selectedCategory = report?.categorias.find(
    (category) => category.categoria_id === reportCategoryId,
  );
  const chartCategories = report?.categorias ?? [];
  const categoryRows: ReportTableRow[] = chartCategories.map((category) => ({
    key: category.categoria_id,
    label: category.categoria_nombre,
    values: [
      category.gastado === null
        ? "No dibujado"
        : amountFromScaled(category.gastado, report?.moneda_base ?? "", currencies),
      category.presupuesto
        ? amountFromScaled(category.presupuesto.limite, report?.moneda_base ?? "", currencies)
        : "—",
    ],
    note: category.tasas_faltantes.length > 0
      ? rateMissingLabel(category.tasas_faltantes)
      : category.gastado === null
        ? "Sin datos"
        : undefined,
  }));
  const subcategoryRows: ReportTableRow[] = (selectedCategory?.subcategorias ?? []).map((sub) => ({
    key: sub.categoria_id,
    label: sub.categoria_nombre,
    values: [
      sub.gastado === null
        ? "No dibujado"
        : amountFromScaled(sub.gastado, report?.moneda_base ?? "", currencies),
      sub.presupuesto
        ? amountFromScaled(sub.presupuesto.limite, report?.moneda_base ?? "", currencies)
        : "—",
    ],
    note: sub.tasas_faltantes.length > 0
      ? rateMissingLabel(sub.tasas_faltantes)
      : sub.gastado === null
        ? "Sin datos"
        : undefined,
  }));

  return (
    <section className="category-report">
      <div className="report-controls">
        <p>Gastos del rango seleccionado, convertidos con las tasas disponibles en la fecha de cada movimiento.</p>
        <label>
          Desde
          <input type="date" value={reportFrom} max={reportTo || undefined} onChange={(event) => setReportFrom(event.target.value)} />
        </label>
        <label>
          Hasta
          <input type="date" value={reportTo} min={reportFrom || undefined} onChange={(event) => setReportTo(event.target.value)} />
        </label>
        <label>
          Cuenta
          <select value={accountId} onChange={(event) => setAccountId(event.target.value)}>
            <option value="">Todas las cuentas</option>
            {accounts.map((account) => <option key={account.id} value={account.id}>{account.nombre}</option>)}
          </select>
        </label>
      </div>
      {!report || reportProfileId !== perfilLocalId ? <p className="accounts-feedback">Consultando reporte…</p> : (
        <>
          <p className="report-currency">Montos en {report.moneda_base || "moneda base"}</p>
          {report.categorias.length === 0 ? (
            <p>No hay categorías de gasto para mostrar en este rango.</p>
          ) : (
            <>
              <label className="report-category-select">
                Desglosar categoría
                <select
                  value={selectedCategory?.categoria_id ?? ""}
                  onChange={(event) => setReportCategoryId(event.target.value)}
                >
                  <option value="">Todas las categorías</option>
                  {report.categorias.map((category) => (
                    <option key={category.categoria_id} value={category.categoria_id}>
                      {category.categoria_nombre}
                    </option>
                  ))}
                </select>
              </label>
              <ReportChartCard
                title="Gastos por categoría"
                description="Los montos y límites se reciben calculados en la moneda base."
                chart={
                  <ExpenseBars
                    labels={chartCategories.map((category) =>
                      category.gastado === null
                        ? `${category.categoria_nombre} ⚠`
                        : category.categoria_nombre,
                    )}
                    spent={chartCategories.map((category) => amountForChart(category.gastado, true))}
                    limits={chartCategories.map((category) => amountForChart(category.presupuesto?.limite ?? null, true))}
                    currency={report.moneda_base}
                  />
                }
                columns={["Gastado", "Límite"]}
                rows={categoryRows}
              />
              {selectedCategory && selectedCategory.subcategorias.length > 0 && (
                <ReportChartCard
                  title={`Desglose de ${selectedCategory.categoria_nombre}`}
                  description="Gasto registrado en las subcategorías de la categoría seleccionada."
                  chart={
                    <ExpenseBars
                      labels={selectedCategory.subcategorias.map((sub) =>
                        sub.gastado === null
                          ? `${sub.categoria_nombre} ⚠`
                          : sub.categoria_nombre,
                      )}
                      spent={selectedCategory.subcategorias.map((sub) => amountForChart(sub.gastado, true))}
                      limits={selectedCategory.subcategorias.map((sub) => amountForChart(sub.presupuesto?.limite ?? null, true))}
                      currency={report.moneda_base}
                    />
                  }
                  columns={["Gastado", "Límite"]}
                  rows={subcategoryRows}
                />
              )}
            </>
          )}
          {report.categorias.map((category) => (
            <article className="report-category report-card" key={category.categoria_id}>
              <header>
                <h2>{category.categoria_nombre}{category.archivada ? " · archivada" : ""}</h2>
                <strong>{amountFromScaled(category.gastado, report.moneda_base, currencies)}</strong>
              </header>
              {category.tasas_faltantes.length > 0 && (
                <p className="budget-missing" role="status">
                  Tasa faltante: {category.tasas_faltantes.map((rate) => `${rate.moneda_origen} → ${rate.moneda_destino}, ${rate.fecha_movimiento}`).join("; ")}.
                </p>
              )}
              {category.presupuesto && <p>{statusLabel(category.presupuesto.estado)} · {category.presupuesto.porcentaje_gastado?.toFixed(1) ?? "—"}% del límite</p>}
              {category.subcategorias.map((sub) => (
                <div className="report-subcategory" key={sub.categoria_id}>
                  <span>{sub.categoria_nombre}{sub.archivada ? " · archivada" : ""}</span>
                  <strong>{amountFromScaled(sub.gastado, report.moneda_base, currencies)}</strong>
                </div>
              ))}
            </article>
          ))}
          {report.categorias.length === 0 && <p>No hay categorías de gasto para mostrar.</p>}
        </>
      )}
    </section>
  );
}