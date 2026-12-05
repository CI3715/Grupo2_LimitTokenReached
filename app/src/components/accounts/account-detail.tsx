"use client";
import AccountFormOpen from "./AccountFormOpen";
import AccountDetailsProps from "@/interfaces/movements/movements";
import AccountBallance from "./AccountBalance";
import AccountCorrectionForm from "@/components/accounts/AccountCorrectionForm";
import AccountSectionDetails from "./AccountSectionDetails";
import AccountMovementsBody from "./AccountMovementsBody";
import { useState } from "react";
import { minorUnits } from "@/types/account-money";
import type { MovimientoDTO } from "@/types/movements";
import { AccountsSidebar } from "@/components/accounts/accounts-sidebar";
import AccountHeader from "./AccountHeader";
import {movementEffect} from "@/types/movements";



export function AccountDetail({
  account,
  currency,
  movements,
  movementsError,
  formOpen,
  onOpenMovementForm,
  onCloseMovementForm,
  onMovementRegistered,
  onRegister,
  onSuggestCategory,
  onCheckBudget,
  onBudgetCrossed,
  onCorrect,
  categories,
  categoriesLoading,
  categoriesError,
  onRetryCategories,
  onCreateCategory,
  sesionActiva,
  modoLocal,
}: AccountDetailsProps) 
// Estas constantes se usan dentro de AccountDetail, porfa no tocar :) 
{
  const [correctionMovement, setCorrectionMovement] = useState<MovimientoDTO | null>(null);
  const currentBalance = minorUnits(account.saldo);

  const income = movements
    .filter((movement) => movement.tipo === "Ingreso" && !movement.es_correccion)
    .reduce((total, movement) => total.plus(minorUnits(movement.monto)), minorUnits("0"));

  const expenses = movements
    .filter((movement) => movement.tipo === "Gasto" && !movement.es_correccion)
    .reduce((total, movement) => total.plus(minorUnits(movement.monto)), minorUnits("0"));

  const adjustments = movements
    .filter((movement) => movement.es_correccion)
    .reduce((total, movement) => total.plus(movementEffect(movement)), minorUnits("0"));

  const initial = currentBalance.minus(income).plus(expenses).minus(adjustments);
  const correctionByOriginal = new Map<string, MovimientoDTO[]>();
  
  for (const movement of movements) {
    if (!movement.es_correccion || !movement.movimiento_original_id) continue;
    const corrections = correctionByOriginal.get(movement.movimiento_original_id) ?? [];
    corrections.push(movement);
    correctionByOriginal.set(movement.movimiento_original_id, corrections);
  }

  return (
    <div className="accounts-page">
      <div className="accounts-shell">
        <AccountsSidebar
          sesionActiva={sesionActiva}
          modoLocal={modoLocal}
        />
        <main className="accounts-workspace account-detail-workspace">
          <AccountHeader 
            account={account}
            onOpenMovementForm={onOpenMovementForm}
          />

          {formOpen && currency && (
            <AccountFormOpen
              account={account}
              currency={currency}
              categories={categories}
              categoriesLoading={categoriesLoading}
              categoriesError={categoriesError}
              onRetryCategories={onRetryCategories}
              onCreateCategory={onCreateCategory}
              onRegister={onRegister}
              onSuggestCategory={onSuggestCategory}
              onCheckBudget={onCheckBudget}
              onBudgetCrossed={onBudgetCrossed}
              onCloseMovementForm={onCloseMovementForm}
              onMovementRegistered={onMovementRegistered}
            />
          )}
          {correctionMovement && currency && (
            <AccountCorrectionForm
              movement={correctionMovement}
              currency={currency}
              onCorrect={onCorrect}
              onMovementRegistered={onMovementRegistered}
              onClose={() => setCorrectionMovement(null)}
            />
          )}

          <AccountBallance
            account={account}
            currency={currency}
          />

          <AccountSectionDetails
            initial={initial}
            income={income}
            expenses={expenses}
            adjustments={adjustments}
            currency={currency}
          />

          <AccountMovementsBody
            movements={movements}
            currency={currency}
            movementsError={movementsError}
            onCorrectMovement={setCorrectionMovement}

          />
        </main>
      </div>
    </div>
  );
}
