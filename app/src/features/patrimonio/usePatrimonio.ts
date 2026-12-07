"use client";

import Decimal from "decimal.js";
import { useCallback, useEffect, useMemo, useRef, useState } from "react";

import { useAuthSession } from "@/features/auth/useAuthSession";
import { changeBaseCurrency } from "@/services/changeBaseCurrency";
import { consultarPatrimonio } from "@/services/consultarPatrimonio";
import { listCurrencies } from "@/services/listCurrencies";
import { registrarTasa } from "@/services/registrarTasa";
import type { Currency } from "@/types/accounts";
import type {
  Patrimonio,
  PatrimonioTableView,
  RateCellPresentation,
  SaldoCuenta,
  TasaFaltante,
  TasaUsada,
} from "@/types/patrimonio";
import type { RegistrarTasaRequest } from "@/types/tasas";

function today() {
  const date = new Date();
  return `${date.getFullYear()}-${String(date.getMonth() + 1).padStart(2, "0")}-${String(date.getDate()).padStart(2, "0")}`;
}

function formatAmount(value: string | Decimal, currency?: Currency) {
  const decimals = currency?.decimales ?? 2;
  const [integerPart, fractionPart] = new Decimal(value)
    .toFixed(decimals)
    .split(".");
  const integer = new Intl.NumberFormat("es-VE", {
    maximumFractionDigits: 0,
  }).format(BigInt(integerPart));

  if (decimals === 0) return integer;

  const decimalSeparator =
    new Intl.NumberFormat("es-VE")
      .formatToParts(1.1)
      .find((part) => part.type === "decimal")?.value ?? ",";

  return `${integer}${decimalSeparator}${fractionPart}`;
}

function currencyName(code: string, currencies: Currency[]) {
  const currency = currencies.find((item) => item.codigo === code);
  return currency ? `${currency.nombre} (${code})` : code;
}

function rateFor(
  accountCurrency: string,
  baseCurrency: string,
  rates: TasaUsada[],
) {
  return rates.find(
    (rate) =>
      (rate.moneda_origen === accountCurrency &&
        rate.moneda_destino === baseCurrency &&
        !rate.es_inversa) ||
      (rate.moneda_origen === baseCurrency &&
        rate.moneda_destino === accountCurrency &&
        rate.es_inversa),
  );
}

function effectiveRate(rate: TasaUsada) {
  return rate.es_inversa
    ? new Decimal(1).div(rate.valor)
    : new Decimal(rate.valor);
}

function convertedBalance(
  account: SaldoCuenta,
  baseCurrency: string,
  rates: TasaUsada[],
) {
  if (account.moneda === baseCurrency) return new Decimal(account.saldo);
  const rate = rateFor(account.moneda, baseCurrency, rates);
  return rate ? new Decimal(account.saldo).mul(effectiveRate(rate)) : null;
}

function ratePresentation(
  accountCurrency: string,
  baseCurrency: string,
  rates: TasaUsada[],
  date: string,
): RateCellPresentation {
  if (accountCurrency === baseCurrency) return { kind: "base" };

  const rate = rateFor(accountCurrency, baseCurrency, rates);
  if (!rate) {
    return {
      kind: "missing",
      message: `Falta tasa ${accountCurrency} ➜ ${baseCurrency} al ${date}`,
    };
  }

  return {
    kind: "rate",
    value: `1 ${accountCurrency} = ${formatAmount(effectiveRate(rate))} ${baseCurrency}`,
    details: `${rate.fecha} · ${rate.fuente}${rate.es_inversa ? " · inversa" : ""}`,
  };
}

export function usePatrimonio() {
  const { usuario, perfilLocalId, cargando: authCargando } = useAuthSession();
  const [todayDate] = useState(today);
  const [date, setDate] = useState(todayDate);
  const [dataGuardado, setDataGuardado] = useState<Patrimonio | null>(null);
  const [dataProfileId, setDataProfileId] = useState<string | null>(null);
  const data =
    !authCargando && perfilLocalId && dataProfileId === perfilLocalId
      ? dataGuardado
      : null;
  const [currencies, setCurrencies] = useState<Currency[]>([]);
  const [loading, setLoading] = useState(true);
  const [error, setError] = useState("");
  const [changingBase, setChangingBase] = useState(false);
  const [rateFormOpen, setRateFormOpen] = useState(false);
  const [rateNotice, setRateNotice] = useState("");
  const requestId = useRef(0);

  useEffect(() => {
    if (!rateNotice) return;
    const timeout = window.setTimeout(() => setRateNotice(""), 10000);
    return () => window.clearTimeout(timeout);
  }, [rateNotice]);

  const load = useCallback(
    async (consultDate: string) => {
      const currentRequest = ++requestId.current;
      setLoading(true);
      setError("");

      try {
        const nextData = await consultarPatrimonio({
          fecha_consulta: consultDate,
        });
        if (currentRequest === requestId.current && perfilLocalId) {
          setDataGuardado(nextData);
          setDataProfileId(perfilLocalId);
        }
      } catch (loadError) {
        if (currentRequest !== requestId.current) return;
        console.error("No se pudo consultar el patrimonio.", loadError);
        if (perfilLocalId) {
          setDataGuardado(null);
          setDataProfileId(perfilLocalId);
        }
        setError("No se pudo consultar el patrimonio. Intenta nuevamente.");
      } finally {
        if (currentRequest === requestId.current) setLoading(false);
      }
    },
    [perfilLocalId],
  );

  useEffect(() => {
    if (authCargando || !perfilLocalId) return;

    const request = window.setTimeout(() => {
      void load(date);
    }, 0);
    return () => window.clearTimeout(request);
  }, [authCargando, date, load, perfilLocalId]);

  const cargandoDatos =
    authCargando ||
    Boolean(perfilLocalId && (loading || dataProfileId !== perfilLocalId));

  useEffect(() => {
    void listCurrencies()
      .then(setCurrencies)
      .catch((loadError: unknown) => {
        console.error("No se pudo cargar el catálogo de monedas.", loadError);
        setError("No se pudo cargar el catálogo de monedas.");
      });
  }, []);

  async function handleBaseCurrencyChange(code: string) {
    if (!code || code === data?.moneda_base) return;
    setChangingBase(true);
    setError("");

    try {
      await changeBaseCurrency(code);
      await load(date);
    } catch (changeError) {
      console.error("No se pudo cambiar la moneda base.", changeError);
      setError("No se pudo cambiar la moneda base. Intenta nuevamente.");
    } finally {
      setChangingBase(false);
    }
  }

  async function handleRegisterRate(request: RegistrarTasaRequest) {
    await registrarTasa(request);
    await load(date);
    setRateNotice("Tasa registrada y agregada al historial.");
  }

  const groupedAccounts = useMemo(() => {
    if (!data) return [];
    const groups = new Map<string, SaldoCuenta[]>();
    for (const account of data.saldos_por_cuenta) {
      groups.set(account.moneda, [
        ...(groups.get(account.moneda) ?? []),
        account,
      ]);
    }
    return [...groups.entries()];
  }, [data]);

  const missingRates = useMemo(() => {
    if (!data) return [];

    const missing = [...data.tasas_faltantes];
    const knownPairs = new Set(
      missing.map((rate) => `${rate.moneda_origen}:${rate.moneda_destino}`),
    );

    for (const [currency, accounts] of groupedAccounts) {
      if (currency === data.moneda_base) continue;

      const subtotal = accounts.reduce(
        (total, account) => total.add(account.saldo),
        new Decimal(0),
      );
      if (
        subtotal.isZero() ||
        rateFor(currency, data.moneda_base, data.tasas_usadas) ||
        knownPairs.has(`${currency}:${data.moneda_base}`)
      ) {
        continue;
      }

      missing.push({
        moneda_origen: currency,
        moneda_destino: data.moneda_base,
        fecha_limite: date,
      });
    }

    return missing;
  }, [data, date, groupedAccounts]);

  const tables = useMemo<PatrimonioTableView[]>(() => {
    if (!data) return [];
    const baseCurrency = currencies.find(
      (currency) => currency.codigo === data.moneda_base,
    );

    return groupedAccounts.map(([currencyCode, accounts]) => {
      const currency = currencies.find(
        (item) => item.codigo === currencyCode,
      );
      const subtotal =
        data.subtotales_por_moneda.find(
          (item) => item.moneda === currencyCode,
        )?.subtotal ?? "0";
      const convertedSubtotal = accounts.reduce<Decimal | null>(
        (total, account) => {
          const converted = convertedBalance(
            account,
            data.moneda_base,
            data.tasas_usadas,
          );
          if (converted === null) return null;
          return (total ?? new Decimal(0)).add(converted);
        },
        new Decimal(0),
      );

      return {
        currencyCode,
        currencyTitle: currencyName(currencyCode, currencies),
        accountCount: accounts.length,
        subtotal: `${currency?.simbolo ?? currencyCode} ${formatAmount(subtotal, currency)}`,
        convertedSubtotal:
          convertedSubtotal === null
            ? null
            : `${baseCurrency?.simbolo ?? data.moneda_base} ${formatAmount(convertedSubtotal, baseCurrency)}`,
        rows: accounts.map((account) => {
          const converted = convertedBalance(
            account,
            data.moneda_base,
            data.tasas_usadas,
          );
          return {
            id: account.cuenta_id,
            accountName: account.nombre_cuenta,
            balance: `${currency?.simbolo ?? account.moneda} ${formatAmount(account.saldo, currency)}`,
            rate: ratePresentation(
              account.moneda,
              data.moneda_base,
              data.tasas_usadas,
              date,
            ),
            convertedBalance:
              converted === null
                ? null
                : `${baseCurrency?.simbolo ?? data.moneda_base} ${formatAmount(converted, baseCurrency)}`,
          };
        }),
      };
    });
  }, [currencies, data, date, groupedAccounts]);

  const hasMissingRates = missingRates.length > 0;
  const baseCurrency = data
    ? currencies.find((currency) => currency.codigo === data.moneda_base)
    : undefined;
  const formattedTotal =
    !data || hasMissingRates || data.total_consolidado === null
      ? "—"
      : `${baseCurrency?.simbolo ?? data.moneda_base} ${formatAmount(data.total_consolidado, baseCurrency)}`;
  const missingRateLabels = missingRates.map(
    (rate: TasaFaltante) =>
      `${rate.moneda_origen} ➜ ${rate.moneda_destino} al ${rate.fecha_limite}`,
  );

  function toggleRateForm() {
    setRateFormOpen((isOpen) => !isOpen);
  }

  return {
    usuario,
    perfilLocalId,
    date,
    setDate,
    todayDate,
    data,
    currencies,
    loading,
    error,
    changingBase,
    rateFormOpen,
    rateNotice,
    cargandoDatos,
    hasMissingRates,
    missingRates,
    missingRateLabels,
    formattedTotal,
    tables,
    handleBaseCurrencyChange,
    handleRegisterRate,
    toggleRateForm,
  };
}
