"use client";

import { useEffect, useState } from "react";
import { AccountsSidebar } from "@/components/accounts/accounts-sidebar";
import { RegistrarTasaForm } from "@/components/patrimonio/RegistrarTasaForm";
import { TasasHeader } from "@/components/tasas/TasasHeader";
import { TasasListar } from "@/components/tasas/TasasListar";
import { useAuthSession } from "@/features/auth/useAuthSession";
import { useTasasList } from "@/features/tasas/useTasasList";
import { listCurrencies } from "@/services/listCurrencies";
import { registrarTasa } from "@/services/registrarTasa";
import type { Currency } from "@/types/accounts";
import type { RegistrarTasaRequest } from "@/types/tasas";
import "./tasas.css";

function today() {
  const date = new Date();
  return `${date.getFullYear()}-${String(date.getMonth() + 1).padStart(2, "0")}-${String(date.getDate()).padStart(2, "0")}`;
}

export default function TasasPage() {
  const { usuario } = useAuthSession();

  const [date, setDate] = useState(today);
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
    const timeout = window.setTimeout(() => setNotice(""), 10000);
    return () => window.clearTimeout(timeout);
  }, [notice]);

  useEffect(() => {
    void listCurrencies()
      .then(setCurrencies)
      .catch((loadError: unknown) => {
        console.error("No se pudo cargar el catálogo de monedas.", loadError);
        setError("No se pudo cargar el catálogo de monedas.");
      });
  }, []);

  async function handleRegister(request: RegistrarTasaRequest) {
    setSaving(true);
    setError("");
    setNotice("");
    try {
      await registrarTasa(request);
      setRatesRefreshTrigger((current) => current + 1);
      setNotice("Tasa registrada y agregada al historial");
    } catch (registerError) {
      console.error("No se pudo registrar la tasa.", registerError);
      throw registerError;
    } finally {
      setSaving(false);
    }
  }

  return (
    <div className="accounts-page patrimonio-page tasas-page">
      <div className="accounts-shell">
        <AccountsSidebar active="tasas" sesionActiva={Boolean(usuario)} />
        <main className="accounts-workspace">
          <TasasHeader date={date} onDateChange={setDate} />

          {error && (
            <p className="accounts-feedback tasas-error" role="alert">
              {error}
            </p>
          )}
          {notice && (
            <p className="floating-notice" role="status">
              {notice}
            </p>
          )}

          <RegistrarTasaForm
            key={date}
            currencies={currencies}
            initialDate={date}
            onRegister={handleRegister}
          />

          {saving && <p role="status">Registrando tasa…</p>}

          <TasasListar
            currencies={currencies}
            rates={tasasList.rates}
            loading={tasasList.loading}
            deletingId={tasasList.deletingId}
            error={tasasList.error}
            onDelete={tasasList.removeRate}
          />
        </main>
      </div>
    </div>
  );
}
