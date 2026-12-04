"use client";

import Decimal from "decimal.js";
import { useCallback, useEffect, useMemo, useRef, useState } from "react";
import { AccountsSidebar } from "@/components/accounts/accounts-sidebar";
import { useAuthSession } from "@/features/auth/useAuthSession";
import { listAccounts } from "@/services/listAccounts";
import { listCategories } from "@/services/listCategories";
import { listCurrencies } from "@/services/listCurrencies";
import {
  defineBudget,
  deleteBudget,
  getBaseCurrency,
  getCategoryExpenseReport,
  listBudgetProgress,
  listBudgets,
} from "@/services/budgets";
import type { Account, Currency } from "@/types/accounts";
import type { CategoriaDTO } from "@/types/movements";
import type {
  PresupuestoDTO,
  ReporteAvance,
  ReporteGastoCategorias,
} from "@/types/budgets";
import "./presupuestos.css";

type ViewMode = "budgets" | "report";

function currentMonth() {
  const date = new Date();
  return `${date.getFullYear()}-${String(date.getMonth() + 1).padStart(2, "0")}`;
}

function currentMonthRange() {
  return monthRange(currentMonth());
}

function monthRange(month: string) {
  const [year, value] = month.split("-").map(Number);
  const lastDay = new Date(year, value, 0).getDate();
  return {
    desde: `${month}-01`,
    hasta: `${month}-${String(lastDay).padStart(2, "0")}`,
  };
}

function amountFromScaled(value: number | null, currency: string, currencies: Currency[]) {
  if (value === null) return "Sin datos";
  const decimals = currencies.find((item) => item.codigo === currency)?.decimales ?? 2;
  return `${new Decimal(value).div(100_000_000).toFixed(decimals)} ${currency}`;
}

function statusLabel(status: ReporteAvance["estado"]) {
  if (status === "Excedido") return "Presupuesto excedido";
  if (status === "CercaDelLimite") return "Cerca del límite";
  if (status === "EnOrden") return "Dentro del presupuesto";
  return "Avance no disponible";
}

function categoryDisplayName(categoryId: string, fallback: string, categories: CategoriaDTO[]) {
  const category = categories.find((item) => item.id === categoryId);
  if (!category?.padre_id) return category?.nombre ?? fallback;
  const parent = categories.find((item) => item.id === category.padre_id);
  return parent ? `${parent.nombre} › ${category.nombre}` : category.nombre;
}

export default function PresupuestosPage() {
  const { usuario, perfilLocalId, cargando: authCargando } = useAuthSession();
  const [month, setMonth] = useState(currentMonth);
  const [reportFrom, setReportFrom] = useState(() => currentMonthRange().desde);
  const [reportTo, setReportTo] = useState(() => currentMonthRange().hasta);
  const [view, setView] = useState<ViewMode>("budgets");
  const [categories, setCategories] = useState<CategoriaDTO[]>([]);
  const [accounts, setAccounts] = useState<Account[]>([]);
  const [currencies, setCurrencies] = useState<Currency[]>([]);
  const [baseCurrency, setBaseCurrency] = useState("");
  const [budgets, setBudgets] = useState<PresupuestoDTO[]>([]);
  const [dataProfileId, setDataProfileId] = useState<string | null>(null);
  const [progress, setProgress] = useState<ReporteAvance[]>([]);
  const [report, setReport] = useState<ReporteGastoCategorias | null>(null);
  const [reportProfileId, setReportProfileId] = useState<string | null>(null);
  const reportRequestId = useRef(0);
  const [categoryId, setCategoryId] = useState("");
  const [limit, setLimit] = useState("");
  const [threshold, setThreshold] = useState("80");
  const [accountId, setAccountId] = useState("");
  const [busy, setBusy] = useState(false);
  const [loading, setLoading] = useState(true);
  const [error, setError] = useState("");
  const [notice, setNotice] = useState("");
  const categoriesForExpense = useMemo(
    () => categories.filter((category) => category.tipo === "Gasto" && !category.archivada),
    [categories],
  );

  const load = useCallback(async () => {
    if (!perfilLocalId) return;
    setLoading(true);
    setError("");
    try {
      const [nextCategories, nextAccounts, nextCurrencies, nextBaseCurrency, nextBudgets, nextProgress] =
        await Promise.all([
          listCategories(),
          listAccounts(),
          listCurrencies(),
          getBaseCurrency(),
          listBudgets(month),
          listBudgetProgress(month),
        ]);
      setCategories(nextCategories);
      setAccounts(nextAccounts);
      setCurrencies(nextCurrencies);
      setBaseCurrency(nextBaseCurrency);
      setBudgets(nextBudgets);
      setProgress(nextProgress);
      setDataProfileId(perfilLocalId);
      setCategoryId((current) =>
        current && nextCategories.some((category) => category.id === current)
          ? current
          : nextCategories.find((category) => category.tipo === "Gasto" && !category.archivada)?.id ?? "",
      );
    } catch (caught: unknown) {
      console.error("No se pudieron cargar presupuestos y categorías.", caught);
      setCategories([]);
      setAccounts([]);
      setBudgets([]);
      setProgress([]);
      setDataProfileId(perfilLocalId);
      setError("No se pudieron cargar los datos. Intenta nuevamente.");
    } finally {
      setLoading(false);
    }
  }, [month, perfilLocalId]);

  useEffect(() => {
    if (authCargando || !perfilLocalId) return;
    const request = window.setTimeout(() => void load(), 0);
    return () => window.clearTimeout(request);
  }, [authCargando, load, perfilLocalId]);

  const loadReport = useCallback(async () => {
    if (!perfilLocalId) return;
    const requestId = ++reportRequestId.current;
    setReport(null);
    setReportProfileId(null);
    setError("");
    if (!reportFrom || !reportTo || reportFrom > reportTo) {
      setError("Indica un rango de fechas válido.");
      return;
    }
    try {
      const result = await getCategoryExpenseReport({
        fecha_desde: reportFrom,
        fecha_hasta: reportTo,
        cuenta_id: accountId || null,
      });
      if (requestId === reportRequestId.current) {
        setReport(result);
        setReportProfileId(perfilLocalId);
      }
    } catch (caught: unknown) {
      if (requestId !== reportRequestId.current) return;
      console.error("No se pudo consultar el reporte por categoría.", caught);
      setError("No se pudo consultar el reporte. Intenta nuevamente.");
    }
  }, [accountId, perfilLocalId, reportFrom, reportTo]);

  useEffect(() => {
    if (view !== "report" || authCargando || !perfilLocalId) return;
    const request = window.setTimeout(() => void loadReport(), 0);
    return () => window.clearTimeout(request);
  }, [authCargando, loadReport, perfilLocalId, view]);

  async function handleDefineBudget(event: React.FormEvent<HTMLFormElement>) {
    event.preventDefault();
    if (busy || !categoryId) return;
    setBusy(true);
    setError("");
    setNotice("");
    try {
      const enteredLimit = new Decimal(limit.replace(",", "."));
      if (!enteredLimit.isFinite() || enteredLimit.lte(0)) {
        throw new Error("El límite debe ser mayor que cero.");
      }
      const enteredThreshold = Number(threshold);
      if (!Number.isInteger(enteredThreshold) || enteredThreshold < 1 || enteredThreshold > 99) {
        throw new Error("El umbral debe ser un porcentaje entero entre 1 y 99.");
      }
      const scaledDecimal = enteredLimit
        .mul(100_000_000)
        .toDecimalPlaces(0, Decimal.ROUND_HALF_UP);
      if (!scaledDecimal.isInteger() || scaledDecimal.gt(Number.MAX_SAFE_INTEGER)) {
        throw new Error("El límite está fuera del rango permitido.");
      }
      const scaledLimit = scaledDecimal.toNumber();
      await defineBudget({
        categoria_id: categoryId,
        limite: scaledLimit,
        umbral_porcentaje: enteredThreshold,
        mes: month,
      });
      setLimit("");
      setNotice("Presupuesto guardado localmente.");
      await load();
    } catch (caught: unknown) {
      console.error("No se pudo guardar el presupuesto.", caught);
      setError("No se pudo guardar el presupuesto. Verifica los datos e intenta nuevamente.");
    } finally {
      setBusy(false);
    }
  }

  async function handleDeleteBudget(budget: PresupuestoDTO) {
    if (busy) return;
    setBusy(true);
    setError("");
    try {
      await deleteBudget(budget.id, month);
      setNotice("Presupuesto eliminado para este mes y los siguientes.");
      await load();
    } catch (caught: unknown) {
      console.error("No se pudo eliminar el presupuesto.", caught);
      setError("No se pudo eliminar el presupuesto.");
    } finally {
      setBusy(false);
    }
  }

  const progressByCategory = new Map(
    progress.map((item) => [item.categoria_id, item]),
  );
  const dataIsCurrent = Boolean(
    !authCargando && perfilLocalId && dataProfileId === perfilLocalId,
  );

  return (
    <div className="accounts-page budgets-page">
      <div className="accounts-shell">
        <AccountsSidebar
          active="presupuestos"
          sesionActiva={Boolean(usuario)}
          modoLocal={!usuario && Boolean(perfilLocalId)}
        />
        <main className="accounts-workspace">
          <header className="accounts-header budgets-header">
            <div>
              <p className="breadcrumb">Inicio <span>/</span> Presupuestos</p>
              <h1>Presupuestos</h1>
              <p>Define límites mensuales y consulta el gasto por categoría. Los datos permanecen en este dispositivo.</p>
            </div>
            <label>
              Mes de presupuestos
              <input
                type="month"
                value={month}
                onChange={(event) => {
                  const nextMonth = event.target.value;
                  if (!nextMonth) return;
                  setMonth(nextMonth);
                  const range = monthRange(nextMonth);
                  setReportFrom(range.desde);
                  setReportTo(range.hasta);
                }}
              />
            </label>
          </header>

          <div className="budgets-tabs" role="tablist" aria-label="Vistas de presupuestos">
            <button type="button" role="tab" aria-selected={view === "budgets"} onClick={() => setView("budgets")}>Límites y avance</button>
            <button type="button" role="tab" aria-selected={view === "report"} onClick={() => setView("report")}>Gastos por categoría</button>
          </div>

          {notice && <p className="budgets-notice" role="status">{notice}</p>}
          {error && <p className="budgets-error" role="alert">{error}</p>}
          {(authCargando || loading || (perfilLocalId && !dataIsCurrent)) && (
            <p className="accounts-feedback">Cargando datos locales…</p>
          )}
          {!authCargando && !perfilLocalId && (
            <p className="accounts-feedback" role="status">
              No hay un perfil local activo para consultar estos datos.
            </p>
          )}

          {!loading && dataIsCurrent && view === "budgets" && (
            <div className="budgets-layout">
              <form className="budget-form" onSubmit={(event) => void handleDefineBudget(event)}>
                <h2>Crear o actualizar presupuesto</h2>
                <label>
                  Categoría de gasto
                  <select value={categoryId} onChange={(event) => setCategoryId(event.target.value)} required>
                    {categoriesForExpense.map((category) => (
                      <option key={category.id} value={category.id}>
                        {category.padre_id
                          ? `${categories.find((parent) => parent.id === category.padre_id)?.nombre ?? ""} › ${category.nombre}`
                          : category.nombre}
                      </option>
                    ))}
                  </select>
                </label>
                <label>
                  Límite ({baseCurrency || "moneda base"})
                  <input value={limit} onChange={(event) => setLimit(event.target.value)} inputMode="decimal" placeholder="Ej. 500.00" required />
                </label>
                <label>
                  Umbral de aviso
                  <input
                    type="number"
                    min={1}
                    max={99}
                    step={1}
                    value={threshold}
                    onChange={(event) => setThreshold(event.target.value)}
                    required
                  />
                </label>
                <button className="account-primary" type="submit" disabled={busy || categoriesForExpense.length === 0}>
                  {busy ? "Guardando…" : "Guardar presupuesto"}
                </button>
                {categoriesForExpense.length === 0 && <small>No hay categorías de gasto activas.</small>}
              </form>

              <section className="budget-list" aria-label="Presupuestos del mes">
                {budgets.length === 0 ? (
                  <div className="budget-empty-state" role="status">
                    <span aria-hidden="true">▤</span>
                    <div>
                      <h3>Aún no hay presupuestos</h3>
                      <p>
                        No hay presupuestos definidos para {month}. Crea uno
                        desde el formulario para empezar a controlar tus gastos.
                      </p>
                    </div>
                  </div>
                ) : budgets.map((budget) => {
                  const advance = progressByCategory.get(budget.categoria_id);
                  const percentage = advance?.porcentaje_gastado;
                  return (
                    <article className="budget-card" key={budget.id}>
                      <header>
                        <div>
                          <h2>{categoryDisplayName(budget.categoria_id, budget.categoria_nombre, categories)}</h2>
                          <p>{amountFromScaled(advance?.gastado ?? null, budget.moneda_base, currencies)} de {amountFromScaled(budget.limite, budget.moneda_base, currencies)}</p>
                        </div>
                        <button type="button" className="account-secondary" disabled={busy} onClick={() => void handleDeleteBudget(budget)}>Eliminar</button>
                      </header>
                      {percentage === null || percentage === undefined ? (
                        <p className="budget-missing" role="status">
                          No se puede calcular el avance. {advance?.tasas_faltantes.map((rate) => `${rate.moneda_origen} → ${rate.moneda_destino} (${rate.fecha_movimiento})`).join(", ") || "No hay datos de avance disponibles."}
                        </p>
                      ) : (
                        <>
                          <div className={`budget-progress ${advance?.estado === "Excedido" ? "is-exceeded" : advance?.estado === "CercaDelLimite" ? "is-near" : ""}`} role="progressbar" aria-valuenow={Math.min(percentage, 100)} aria-valuemin={0} aria-valuemax={100} aria-label={`Avance de ${categoryDisplayName(budget.categoria_id, budget.categoria_nombre, categories)}`}>
                            <span style={{ width: `${Math.min(percentage, 100)}%` }} />
                          </div>
                          <div className="budget-card-footer">
                            <span>{percentage.toFixed(1)}% · aviso al {budget.umbral_porcentaje}%</span>
                            <strong>{statusLabel(advance?.estado ?? null)}</strong>
                          </div>
                          {advance?.monto_excedido !== null && advance?.monto_excedido !== undefined && (
                            <p className="budget-missing">Exceso: {amountFromScaled(advance.monto_excedido, budget.moneda_base, currencies)}</p>
                          )}
                        </>
                      )}
                    </article>
                  );
                })}
              </section>
            </div>
          )}

          {!loading && dataIsCurrent && view === "report" && (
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
          )}
        </main>
      </div>
    </div>
  );
}
