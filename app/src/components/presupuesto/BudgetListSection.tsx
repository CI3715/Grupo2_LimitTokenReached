import { PresupuestoDTO } from "@/types/budgets";
import { ReporteAvance } from "@/types/budgets";
import { CategoriaDTO } from "@/types/movements";
import type  { Currency } from "@/types/accounts";
import { EstadoPresupuesto } from "@/types/budgets";

interface BudgetListSectionProps{
    budgets: PresupuestoDTO[];
    month: string;
    progressByCategory: Map<string, ReporteAvance>;
    categoryDisplayName: (categoryId: string, fallback: string, categories: CategoriaDTO[]) => string; 
    categories: CategoriaDTO[];
    currencies: Currency[];
    statusLabel: (status: EstadoPresupuesto | null) => 
        "Presupuesto excedido" | "Cerca del límite" | 
        "Dentro del presupuesto" | "Avance no disponible";
    amountFromScaled: (value: number | null, currency: string, currencies: Currency[]) => string; 
    busy: boolean;
    handleDeleteBudget: (budget: PresupuestoDTO) =>  Promise<void>
}

export function BudgetListSection({
    budgets, 
    month, 
    progressByCategory, 
    categoryDisplayName, 
    categories,
    currencies, 
    statusLabel, 
    amountFromScaled,
    busy,
    handleDeleteBudget, 
}: BudgetListSectionProps){
    return (
              <section className="budget-list" aria-label="Presupuestos del mes">
                {budgets.length === 0 ? (
                  <div className="budget-empty-state" role="status">
                    <span aria-hidden="true">▤</span>
                    <div>
                      <h3>Aún no hay presupuestos</h3>
                      <p>
                        No hay presupuestos definidos para {month}. Crea uno
                        desde el formulario para empezar a controlar tus gastos.
                      </p>
                    </div>
                  </div>
                ) : budgets.map((budget) => {
                  const advance = progressByCategory.get(budget.categoria_id);
                  const percentage = advance?.porcentaje_gastado;
                  return (
                    <article className="budget-card" key={budget.id}>
                      <header>
                        <div>
                          <h2>{categoryDisplayName(budget.categoria_id, budget.categoria_nombre, categories)}</h2>
                          <p>{amountFromScaled(advance?.gastado ?? null, budget.moneda_base, currencies)} de {amountFromScaled(budget.limite, budget.moneda_base, currencies)}</p>
                        </div>
                        <button type="button" className="account-secondary" disabled={busy} onClick={() => void handleDeleteBudget(budget)}>Eliminar</button>
                      </header>
                      {percentage === null || percentage === undefined ? (
                        <p className="budget-missing" role="status">
                          No se puede calcular el avance. {advance?.tasas_faltantes.map((rate) => `${rate.moneda_origen} → ${rate.moneda_destino} (${rate.fecha_movimiento})`).join(", ") || "No hay datos de avance disponibles."}
                        </p>
                      ) : (
                        <>
                          <div className={`budget-progress ${advance?.estado === "Excedido" ? "is-exceeded" : advance?.estado === "CercaDelLimite" ? "is-near" : ""}`} role="progressbar" aria-valuenow={Math.min(percentage, 100)} aria-valuemin={0} aria-valuemax={100} aria-label={`Avance de ${categoryDisplayName(budget.categoria_id, budget.categoria_nombre, categories)}`}>
                            <span style={{ width: `${Math.min(percentage, 100)}%` }} />
                          </div>
                          <div className="budget-card-footer">
                            <span>{percentage.toFixed(1)}% · aviso al {budget.umbral_porcentaje}%</span>
                            <strong>{statusLabel(advance?.estado ?? null)}</strong>
                          </div>
                          {advance?.monto_excedido !== null && advance?.monto_excedido !== undefined && (
                            <p className="budget-missing">Exceso: {amountFromScaled(advance.monto_excedido, budget.moneda_base, currencies)}</p>
                          )}
                        </>
                      )}
                    </article>
                  );
                })}
              </section>
    )
}