"use client";

import Decimal from "decimal.js";
import { useCallback, useEffect, useMemo, useRef, useState } from "react";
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
  EstadoPresupuesto,
  PresupuestoDTO,
  ReporteAvance,
  ReporteGastoCategorias,
  ViewMode,
} from "@/types/budgets";

function currentMonth() {
  const date = new Date();
  return `${date.getFullYear()}-${String(date.getMonth() + 1).padStart(2, "0")}`;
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

function statusLabel(status: EstadoPresupuesto | null) {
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

export function useBudgetWorkspace() {
  const { usuario, perfilLocalId, cargando: authCargando } = useAuthSession();
  const [month, setMonth] = useState(currentMonth);
  const [reportFrom, setReportFrom] = useState(() => monthRange(month).desde);
  const [reportTo, setReportTo] = useState(() => monthRange(month).hasta);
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
  const [reportCategoryId, setReportCategoryId] = useState("");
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

  const onMonthChange = useCallback((nextMonth: string) => {
    if (!nextMonth) return;
    setMonth(nextMonth);
    const range = monthRange(nextMonth);
    setReportFrom(range.desde);
    setReportTo(range.hasta);
  }, []);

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

  const handleDefineBudget = useCallback(async () => {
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
      await defineBudget({
        categoria_id: categoryId,
        limite: scaledDecimal.toNumber(),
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
  }, [busy, categoryId, limit, load, month, threshold]);

  const handleDeleteBudget = useCallback(async (budget: PresupuestoDTO) => {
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
  }, [busy, load, month]);

  const progressByCategory = new Map(
    progress.map((item) => [item.categoria_id, item]),
  );
  const dataIsCurrent = Boolean(
    !authCargando && perfilLocalId && dataProfileId === perfilLocalId,
  );

  return {
    usuario,
    perfilLocalId,
    authCargando,
    month,
    onMonthChange,
    reportFrom,
    setReportFrom,
    reportTo,
    setReportTo,
    view,
    setView,
    categories,
    accounts,
    currencies,
    baseCurrency,
    budgets,
    progressByCategory,
    report,
    reportProfileId,
    reportCategoryId,
    setReportCategoryId,
    categoryId,
    setCategoryId,
    limit,
    setLimit,
    threshold,
    setThreshold,
    accountId,
    setAccountId,
    busy,
    loading,
    error,
    notice,
    categoriesForExpense,
    handleDefineBudget,
    handleDeleteBudget,
    dataIsCurrent,
    amountFromScaled,
    statusLabel,
    categoryDisplayName,
  };
}
