import type { Dispatch, SetStateAction } from "react";
import type { Account, Currency } from "@/types/accounts";
import type {
  EstadoPresupuesto,
  ReporteGastoCategorias,
} from "@/types/budgets";

interface BudgetReportSectionProps {
  reportFrom: string;
  setReportFrom: Dispatch<SetStateAction<string>>;
  reportTo: string;
  setReportTo: Dispatch<SetStateAction<string>>;
  accountId: string;
  setAccountId: Dispatch<SetStateAction<string>>;
  accounts: Account[];
  report: ReporteGastoCategorias | null;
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
  accounts,
  report,
  reportProfileId,
  perfilLocalId,
  currencies,
  amountFromScaled,
  statusLabel,
}: BudgetReportSectionProps) {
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