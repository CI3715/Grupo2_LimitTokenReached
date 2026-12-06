"use client";

import { useCallback, useEffect, useState } from "react";
import type { UseFormReturn } from "react-hook-form";

import { crearMonedaDesdeFormulario } from "@/features/currencies/create-currency";
import { listCurrencies } from "@/services/listCurrencies";
import type { Currency } from "@/types/accounts";
import type { CreateCurrencyFormValues } from "@/types/schemas";

export function useCurrencies() {
  const [currencies, setCurrencies] = useState<Currency[]>([]);
  const [error, setError] = useState("");
  const [notice, setNotice] = useState("");
  const [loading, setLoading] = useState(true);

  useEffect(() => {
    if (!notice) return;
    const timeout = window.setTimeout(() => setNotice(""), 10000);
    return () => window.clearTimeout(timeout);
  }, [notice]);

  useEffect(() => {
    void listCurrencies()
      .then(setCurrencies)
      .catch((cause: unknown) => {
        console.error("No se pudo cargar el catálogo de monedas.", cause);
        setError("No se pudo cargar el catálogo de monedas.");
      })
      .finally(() => setLoading(false));
  }, []);

  const submit = useCallback(
    (
      values: CreateCurrencyFormValues,
      form: UseFormReturn<CreateCurrencyFormValues>,
    ) => {
      setError("");
      setNotice("");
      return crearMonedaDesdeFormulario(
        values,
        form,
        setError,
        (currency) => {
          setCurrencies((current) => [...current, currency]);
          setNotice(`Moneda ${currency.codigo} creada correctamente.`);
        },
      );
    },
    [],
  );

  return { currencies, error, notice, loading, submit };
}
