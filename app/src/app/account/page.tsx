"use client";

import { Suspense, useState } from "react";
import { useSearchParams } from "next/navigation";
import { useAccounts } from "@/features/accounts/useAccounts";
import { useAccountMovements } from "@/features/movements/useAccountMovements";
import { useAllAccountMovements } from "@/features/movements/useAllAccountMovements";
import { useMovementCategories } from "@/features/movements/useMovementCategories";
import { useAuthSession } from "@/features/auth/useAuthSession";
import { AccountDetail } from "@/components/accounts/account-detail";
import {
  budgetCrossingWarning,
  getBudgetProgressForCategory,
  registerMovementFromForm,
  suggestCategoryFromHistory,
} from "@/features/movements/register-movement";
import { correctMovementFromForm } from "@/features/movements/correct-movement";
import { createCategory } from "@/services/createCategory";
import "./account.css";

function AccountDetailContent() {
  const searchParams = useSearchParams();
  const { accounts, currencies, refresh: refreshAccounts } = useAccounts();
  const { usuario, perfilLocalId } = useAuthSession();
  const {
    history: allMovementHistory,
    error: historyError,
    refresh: refreshAllMovementHistory,
  } =
    useAllAccountMovements(accounts);
  const accountId = searchParams.get("id");
  const { movements, error: movementsError, refresh: refreshMovements } =
    useAccountMovements(accountId);
  const {
    categories,
    loading: categoriesLoading,
    error: categoriesError,
    refresh: refreshCategories,
  } = useMovementCategories();
  const [formOpen, setFormOpen] = useState(false);

  const account = accounts.find((item) => item.id === accountId);
  if (!account) {
    return <main className="account-detail-loading">Cargando cuenta...</main>;
  }

  const currency = currencies.find(
    (item) => item.codigo === account.moneda_codigo,
  );
  if (!currency) {
    return <main className="account-detail-loading">Cargando moneda...</main>;
  }

  return (
    <AccountDetail
      key={account.id}
      account={account}
      currency={currency}
      movements={movements}
      movementsError={movementsError}
      formOpen={formOpen}
      onOpenMovementForm={() => setFormOpen(true)}
      onCloseMovementForm={() => setFormOpen(false)}
      onMovementRegistered={async () => {
        await Promise.all([refreshMovements(), refreshAccounts()]);
        refreshAllMovementHistory();
      }}
      onRegister={registerMovementFromForm}
      onSuggestCategory={async (note) => {
        if (historyError) throw new Error(historyError);
        return suggestCategoryFromHistory(note, allMovementHistory, categories);
      }}
      onCheckBudget={getBudgetProgressForCategory}
      onBudgetCrossed={budgetCrossingWarning}
      onCorrect={correctMovementFromForm}
      categories={categories}
      categoriesLoading={categoriesLoading}
      categoriesError={categoriesError}
      onRetryCategories={() => void refreshCategories()}
      onCreateCategory={async (request) => {
        const category = await createCategory(request);
        await refreshCategories();
        return category;
      }}
      sesionActiva={Boolean(usuario)}
      modoLocal={!usuario && Boolean(perfilLocalId)}
    />
  );
}

export default function AccountDetailPage() {
  return (
    <Suspense fallback={<main className="account-detail-loading">Cargando cuenta...</main>}>
      <AccountDetailContent />
    </Suspense>
  );
}
