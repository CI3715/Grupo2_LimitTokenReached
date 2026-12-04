"use client";

import Link from "next/link";
import { useState } from "react";
import Decimal from "decimal.js";
import { minorUnits } from "@/types/account-money";
import type { Account, Currency } from "@/types/accounts";
import type { MovimientoDTO, MovementCategorySuggestion } from "@/types/movements";
import { MovementForm } from "@/components/movements/movement-form";
import { CorrectionMovementForm } from "@/components/movements/CorrectionMovementForm";
import { AccountsSidebar } from "@/components/accounts/accounts-sidebar";
import type { CategoriaDTO } from "@/types/movements";
import type { CrearCategoriaRequest } from "@/types/categories";
import type { ReporteAvance } from "@/types/budgets";
import type {
  CorregirMovimientoRequest,
  RegistrarMovimientoRequest,
  MovimientoDTO as MovementResponse,
} from "@/types/movements";

function amount(value: Decimal, currency?: Currency) {
  return `${currency?.simbolo ?? ""} ${value.toString()}`.trim();
}

function movementEffect(movement: MovimientoDTO): Decimal {
  const value = minorUnits(movement.monto);
  return movement.tipo === "Gasto" ? value.neg() : value;
}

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
}: {
  account: Account;
  currency?: Currency;
  movements: MovimientoDTO[];
  movementsError: string | null;
  formOpen: boolean;
  onOpenMovementForm: () => void;
  onCloseMovementForm: () => void;
  onMovementRegistered: (movement: MovimientoDTO) => void | Promise<void>;
  onRegister: (request: RegistrarMovimientoRequest) => Promise<MovementResponse>;
  onSuggestCategory: (note: string) => Promise<MovementCategorySuggestion | null>;
  onCheckBudget: (date: string, categoryId: string) => Promise<ReporteAvance | null>;
  onBudgetCrossed: (
    before: ReporteAvance | null,
    after: ReporteAvance | null,
  ) => string | null;
  onCorrect: (request: CorregirMovimientoRequest) => Promise<MovementResponse>;
  categories: CategoriaDTO[];
  categoriesLoading: boolean;
  categoriesError: string | null;
  onRetryCategories: () => void;
  onCreateCategory: (request: CrearCategoriaRequest) => Promise<CategoriaDTO>;
  sesionActiva: boolean;
  modoLocal: boolean;
}) {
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
          <header className="accounts-header">
            <div>
              <p className="breadcrumb"><Link href="/">Mis cuentas</Link> <span>/</span> {account.nombre}</p>
              <h1>{account.nombre}</h1>
              <p>{account.tipo.replace("_", " ")} · {account.moneda_codigo}</p>
            </div>
            <div className="account-detail-actions">
              <button type="button" className="account-primary" onClick={onOpenMovementForm}>
                <span aria-hidden="true">＋</span> Registrar movimiento
              </button>
              <Link href="/" className="account-secondary">← Volver a cuentas</Link>
            </div>
          </header>

          {formOpen && currency && (
            <div className="movement-form-overlay" role="dialog" aria-modal="true" aria-label="Registrar movimiento">
              <div className="movement-form-dialog">
                <MovementForm
                  account={account}
                  currency={currency}
                  categories={categories}
                  categoriesLoading={categoriesLoading}
                  categoriesError={categoriesError ?? undefined}
                  onRetryCategories={onRetryCategories}
                  onCreateCategory={onCreateCategory}
                  onRegister={onRegister}
                  onSuggestCategory={onSuggestCategory}
                  onCheckBudget={onCheckBudget}
                  onBudgetCrossed={onBudgetCrossed}
                  onCancel={onCloseMovementForm}
                  onRegistered={onMovementRegistered}
                />
              </div>
            </div>
          )}
          {correctionMovement && currency && (
            <div className="movement-form-overlay" role="dialog" aria-modal="true" aria-labelledby="correction-dialog-title">
              <div className="movement-form-dialog correction-dialog">
                <CorrectionMovementForm
                  movement={correctionMovement}
                  currency={currency}
                  onCorrect={onCorrect}
                  onRegistered={onMovementRegistered}
                  onClose={() => setCorrectionMovement(null)}
                />
              </div>
            </div>
          )}

          <section className="account-balance-hero" aria-labelledby="current-balance-title">
            <div>
              <p id="current-balance-title">Saldo actual</p>
              <strong>{amount(currentBalance, currency)}</strong>
            </div>
            <span className="currency-chip">{account.moneda_codigo}</span>
          </section>

          <section className="balance-composition" aria-labelledby="composition-title">
            <div className="section-heading">
              <div>
                <h2 id="composition-title">Composición del saldo</h2>
                <p>Cómo se forma el saldo actual de tu cuenta</p>
              </div>
            </div>
            <div className="composition-grid">
              <div><span className="composition-dot initial" /><span>Saldo inicial</span><strong className="composition-money">{amount(initial, currency)}</strong></div>
              <div><span className="composition-dot income" /><span>Ingresos</span><strong className="composition-money">{amount(income, currency)}</strong></div>
              <div><span className="composition-dot expense" /><span>Gastos</span><strong className="composition-money">{amount(expenses.neg(), currency)}</strong></div>
              <div><span className="composition-dot adjustment" /><span>Ajustes</span><strong className="composition-money">{amount(adjustments, currency)}</strong></div>
            </div>
          </section>

          <section className="movements-list" aria-labelledby="movements-title">
            <div className="section-heading">
              <div>
                <h2 id="movements-title">Movimientos</h2>
                <p>{movements.length} {movements.length === 1 ? "movimiento" : "movimientos"}</p>
              </div>
            </div>
            {movementsError && <p className="account-error" role="alert">{movementsError}</p>}
            {movements.length ? (
              <ul>
                {movements.map((movement) => {
                  if (movement.es_correccion) return null;
                  const isExpense = movement.tipo === "Gasto";
                  const value = minorUnits(movement.monto);
                  const signedValue = isExpense ? value.neg() : value;
                  const corrections = correctionByOriginal.get(movement.id) ?? [];
                  const isCorrected = corrections.length > 0;
                  return (
                    <li key={movement.id}>
                      <div className={`movement-row ${isCorrected ? "corrected" : ""}`}>
                        <span className={`movement-icon ${isExpense ? "expense" : movement.es_correccion ? "adjustment" : "income"}`} aria-hidden="true">
                          {isExpense ? "−" : movement.es_correccion ? "↕" : "+"}
                        </span>
                        <div className="movement-description">
                          <strong>{movement.es_correccion ? "Corrección" : (movement.categoria_nombre ?? movement.tipo)}</strong>
                          <span>{movement.nota || "Sin nota"}</span>
                          <span className="movement-date">{movement.fecha}</span>
                          {!movement.es_correccion && isCorrected && <small className="movement-corrected-label">Corregido</small>}
                        </div>
                        <strong className={`movement-amount ${isExpense ? "expense" : "income"}`}>
                          {amount(signedValue, currency)}
                        </strong>
                        {!movement.es_correccion && !movement.gasto_grupo && (
                          <button
                            type="button"
                            className="account-secondary movement-correct-button"
                            onClick={() => {
                              setCorrectionMovement(movement);
                            }}
                          >
                            {isCorrected ? "Corregir nuevamente" : "Corregir"}
                          </button>
                        )}
                      </div>
                      {corrections.map((correction) => (
                        <div className="movement-row movement-adjustment-row" key={correction.id}>
                          <span className="movement-icon adjustment" aria-hidden="true">↕</span>
                          <div className="movement-description">
                            <strong>Corrección</strong>
                            <span className="movement-adjustment-amount">
                              Nuevo monto: {amount(minorUnits(correction.monto_resultante), currency)}
                            </span>
                            <span className="movement-date">{correction.fecha}</span>
                          </div>
                          <strong className={`movement-amount ${isExpense ? "expense" : "income"}`}>
                            {amount(movementEffect(correction), currency)}
                          </strong>
                        </div>
                      ))}
                    </li>
                  );
                })}
              </ul>
            ) : (
              <p className="empty-movements">Esta cuenta todavía no tiene movimientos.</p>
            )}
          </section>
        </main>
      </div>
    </div>
  );
}
