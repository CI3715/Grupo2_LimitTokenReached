"use client";

import { AccountsSidebar } from "@/components/accounts/accounts-sidebar";
import { RegistrarTasaForm } from "@/components/patrimonio/RegistrarTasaForm";
import { TasasHeader } from "@/components/tasas/TasasHeader";
import { TasasListar } from "@/components/tasas/TasasListar";
import { useTasas } from "@/features/tasas/useTasas";
import "./tasas.css";

export default function TasasPage() {
  const {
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
  } = useTasas();

  return (
    <div className="accounts-page patrimonio-page tasas-page">
      <div className="accounts-shell">
        <AccountsSidebar active="tasas" sesionActiva={Boolean(usuario)} />
        <main className="accounts-workspace">
          <TasasHeader
            date={date}
            todayDate={todayDate}
            onDateChange={setDate}
          />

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
