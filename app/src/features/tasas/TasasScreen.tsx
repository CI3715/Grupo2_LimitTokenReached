"use client";

import { DashboardShell } from "@/components/accounts/DashboardShell";
import { RegistrarTasaForm } from "@/components/patrimonio/RegistrarTasaForm";
import { TasasHeader } from "@/components/tasas/TasasHeader";
import { TasasListar } from "@/components/tasas/TasasListar";
import { useTasas } from "@/features/tasas/useTasas";

export function TasasScreen() {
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
    <DashboardShell
      pageClassName="patrimonio-page tasas-page"
      active="tasas"
      sesionActiva={Boolean(usuario)}
    >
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
    </DashboardShell>
  );
}
