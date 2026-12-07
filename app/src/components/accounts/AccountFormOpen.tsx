import {MovementForm} from "@/components/movements/movement-form";
import { Account } from "@/types/accounts";
import { ReporteAvance } from "@/types/budgets";
import { CategoriaDTO, MovementCategorySuggestion, MovimientoDTO, RegistrarMovimientoRequest } from "@/types/movements";
import { CrearCategoriaRequest } from "@/types/categories";
import {Currency} from "@/types/accounts";

//interfaz del componente
interface AccountFormOpenProps {
    account: Account;
    currency: Currency;
    categories: CategoriaDTO[];
    categoriesLoading: boolean;
    categoriesError?: string | null;
    onRetryCategories: () => void;
    onCreateCategory: (request: CrearCategoriaRequest) => Promise<CategoriaDTO>;
    onRegister: (request: RegistrarMovimientoRequest) => Promise<MovimientoDTO>;
    onSuggestCategory: (note: string) => Promise<MovementCategorySuggestion | null>;
    onCheckBudget: (date: string, categoryId: string) => Promise<ReporteAvance | null>;
    onBudgetCrossed: (
      before: ReporteAvance | null,
      after: ReporteAvance | null,
    ) => string | null;
    onCloseMovementForm: () => void;
    onMovementRegistered: (movement: MovimientoDTO) => void | Promise<void>;    
}

function AccountFormOpen({
    account, currency, categories, 
    categoriesLoading, categoriesError, 
    onRetryCategories, onCreateCategory, 
    onRegister, onSuggestCategory, onCheckBudget, 
    onBudgetCrossed, onCloseMovementForm,
     onMovementRegistered}: AccountFormOpenProps) {
    return(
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
    )
}   

export default AccountFormOpen;