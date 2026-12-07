"use client";

import { useEffect, useState } from "react";
import { useAuthSession } from "@/features/auth/useAuthSession";
import {
  TASAS_MESSAGES,
  TASAS_NOTICE_DURATION_MS,
} from "@/features/tasas/tasas.constants";
import { useTasasList } from "@/features/tasas/useTasasList";
import { listCurrencies } from "@/services/listCurrencies";
import { registrarTasa } from "@/services/registrarTasa";
import type { Currency } from "@/types/accounts";
import type { RegistrarTasaRequest } from "@/types/tasas";

function getTodayDate() {
  const date = new Date();
  return `${date.getFullYear()}-${String(date.getMonth() + 1).padStart(2, "0")}-${String(date.getDate()).padStart(2, "0")}`;
}

export function useTasas() {
  const { usuario } = useAuthSession();
  const [todayDate] = useState(getTodayDate);
  const [date, setDate] = useState(todayDate);
  const [currencies, setCurrencies] = useState<Currency[]>([]);
  const [saving, setSaving] = useState(false);
  const [error, setError] = useState("");
  const [notice, setNotice] = useState("");
  const [ratesRefreshTrigger, setRatesRefreshTrigger] = useState(0);

  const tasasList = useTasasList({
    date,
    refreshTrigger: ratesRefreshTrigger,
    onNotice: setNotice,
  });

  useEffect(() => {
    if (!notice) return;
    const timeout = window.setTimeout(
      () => setNotice(""),
      TASAS_NOTICE_DURATION_MS,
    );
    return () => window.clearTimeout(timeout);
  }, [notice]);

  useEffect(() => {
    void listCurrencies()
      .then(setCurrencies)
      .catch((loadError: unknown) => {
        console.error(TASAS_MESSAGES.currenciesLoadError, loadError);
        setError(TASAS_MESSAGES.currenciesLoadError);
      });
  }, []);

  async function handleRegister(request: RegistrarTasaRequest) {
    setSaving(true);
    setError("");
    setNotice("");
    try {
      await registrarTasa(request);
      setRatesRefreshTrigger((current) => current + 1);
      setNotice(TASAS_MESSAGES.rateRegistered);
    } catch (registerError) {
      console.error("No se pudo registrar la tasa.", registerError);
      throw registerError;
    } finally {
      setSaving(false);
    }
  }

  return {
    usuario,
    date,
    setDate,
    todayDate,
    currencies,
    saving,
    error,
    notice,
    tasasList,
    handleRegister,
  };
}
