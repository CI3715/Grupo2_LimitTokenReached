import type { SetStateAction } from "react";
import type { CategoriaDTO } from "@/types/movements";

interface BudgetFormProps{
    handleDefineBudget:() => Promise<void>
    categoryId: string;
    setCategoryId: (value: SetStateAction<string>) => void;
    categoriesForExpense: CategoriaDTO[];
    categories: CategoriaDTO[];
    baseCurrency: string;
    limit: string;
    setLimit: (value: SetStateAction<string>) => void
    threshold: string;
    setThreshold:(value: SetStateAction<string>) => void
    busy: boolean;
}

export function BudgetForm(
    {handleDefineBudget, 
    categoryId, 
    setCategoryId, 
    categoriesForExpense, 
    categories,
    baseCurrency, 
    limit,
    setLimit,
    threshold,
    setThreshold,
    busy,
}: BudgetFormProps){
    return(
              <form className="budget-form" onSubmit={(event) => {
                event.preventDefault();
                void handleDefineBudget();
              }}>
                <h2>Crear o actualizar presupuesto</h2>
                <label>
                  Categoría de gasto
                  <select value={categoryId} onChange={(event) => setCategoryId(event.target.value)} required>
                    {categoriesForExpense.map((category) => (
                      <option key={category.id} value={category.id}>
                        {category.padre_id
                          ? `${categories.find((parent) => parent.id === category.padre_id)?.nombre ?? ""} › ${category.nombre}`
                          : category.nombre}
                      </option>
                    ))}
                  </select>
                </label>
                <label>
                  Límite ({baseCurrency || "moneda base"})
                  <input value={limit} onChange={(event) => setLimit(event.target.value)} inputMode="decimal" placeholder="Ej. 500.00" required />
                </label>
                <label>
                  Umbral de aviso
                  <input
                    type="number"
                    min={1}
                    max={99}
                    step={1}
                    value={threshold}
                    onChange={(event) => setThreshold(event.target.value)}
                    required
                  />
                </label>
                <button className="account-primary" type="submit" disabled={busy || categoriesForExpense.length === 0}>
                  {busy ? "Guardando…" : "Guardar presupuesto"}
                </button>
                {categoriesForExpense.length === 0 && <small>No hay categorías de gasto activas.</small>}
              </form>        
    )
}