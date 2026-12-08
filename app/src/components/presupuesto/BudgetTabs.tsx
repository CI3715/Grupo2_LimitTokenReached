import { SetStateAction } from "react";
import type { ViewMode } from "@/types/budgets";

interface BudgetTabsProps{
    setView: (value: SetStateAction<ViewMode>) => void
    view: ViewMode;
}

export function BudgetTabs({view, setView}: BudgetTabsProps){
    return (
          <div className="budgets-tabs" role="tablist" aria-label="Vistas de presupuestos">
            <button type="button" role="tab" aria-selected={view === "budgets"} onClick={() => setView("budgets")}>Límites y avance</button>
            <button type="button" role="tab" aria-selected={view === "report"} onClick={() => setView("report")}>Gastos por categoría</button>
          </div>

    )
}