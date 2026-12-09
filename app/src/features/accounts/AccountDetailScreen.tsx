"use client";

import { Suspense, useEffect, useState } from "react";
import { useSearchParams } from "next/navigation";
import { useAccounts } from "@/features/accounts/useAccounts";
import { useAccountMovements } from "@/features/movements/useAccountMovements";
import { useMovementCategories } from "@/features/movements/useMovementCategories";
import { useAuthSession } from "@/features/auth/useAuthSession";
import { AccountDetail } from "@/components/accounts/account-detail";
import {
  budgetCrossingWarning,
  getBudgetProgressForCategory,
  registerMovementFromForm,
} from "@/features/movements/register-movement";
import { correctMovementFromForm } from "@/features/movements/correct-movement";
import { createCategory } from "@/services/createCategory";
import { suggestCategory } from "@/services/suggestCategory";
import { getAccountOpeningBalance } from "@/services/getAccountOpeningBalance";

function AccountDetailContent() {
  const searchParams = useSearchParams();
  const { accounts, currencies, refresh: refreshAccounts } = useAccounts();
  const { usuario, perfilLocalId } = useAuthSession();
  const accountId = searchParams.get("id");
  const [openingBalance, setOpeningBalance] = useState<{
    ownerKey: string;
    amount: string;
  } | null>(null);
  const [openingBalanceError, setOpeningBalanceError] = useState<{
    ownerKey: string;
    message: string;
  } | null>(null);
  const openingBalanceOwnerKey =
    perfilLocalId && accountId ? `${perfilLocalId}:${accountId}` : null;
  const { movements, error: movementsError, refresh: refreshMovements } =
    useAccountMovements(accountId);
  const {
    categories,
    loading: categoriesLoading,
    error: categoriesError,
    refresh: refreshCategories,
  } = useMovementCategories();
  const [formOpen, setFormOpen] = useState(false);

  useEffect(() => {
    if (!openingBalanceOwnerKey || !accountId) return;

    let active = true;
    void getAccountOpeningBalance(accountId)
      .then((result) => {
        if (active) {
          setOpeningBalance({
            ownerKey: openingBalanceOwnerKey,
            amount: result.saldo_inicial,
          });
          setOpeningBalanceError(null);
        }
      })
      .catch((error: unknown) => {
        console.error("No se pudo cargar el saldo inicial de la cuenta.", error);
        const message =
          typeof error === "string"
            ? error
            : error instanceof Error
              ? error.message
              : "Comprueba el saldo actual y el historial de movimientos de la cuenta.";
        if (active) {
          setOpeningBalanceError({
            ownerKey: openingBalanceOwnerKey,
            message,
          });
        }
      });

    return () => {
      active = false;
    };
  }, [accountId, openingBalanceOwnerKey]);

  const account = accounts.find((item) => item.id === accountId);
  const currentOpeningBalance =
    openingBalance?.ownerKey === openingBalanceOwnerKey
      ? openingBalance.amount
      : null;
  const currentOpeningBalanceError =
    openingBalanceError?.ownerKey === openingBalanceOwnerKey
      ? openingBalanceError.message
      : null;
  if (
    !openingBalanceOwnerKey ||
    (currentOpeningBalance === null && currentOpeningBalanceError === null)
  ) {
    return <main className="account-detail-loading">Cargando cuenta...</main>;
  }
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
      initialBalance={currentOpeningBalance}
      openingBalanceError={
        currentOpeningBalanceError ??
        "Comprueba el saldo actual y el historial de movimientos de la cuenta."
      }
      currency={currency}
      movements={movements}
      movementsError={movementsError}
      formOpen={formOpen}
      onOpenMovementForm={() => setFormOpen(true)}
      onCloseMovementForm={() => setFormOpen(false)}
      onMovementRegistered={async () => {
        await Promise.all([refreshMovements(), refreshAccounts()]);
      }}
      onRegister={registerMovementFromForm}
      onSuggestCategory={suggestCategory}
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

export function AccountDetailScreen() {
  return (
    <Suspense fallback={<main className="account-detail-loading">Cargando cuenta...</main>}>
      <AccountDetailContent />
    </Suspense>
  );
}
