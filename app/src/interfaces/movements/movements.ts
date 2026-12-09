//Interface de AccountDetails

import { CategoriaDTO, CorregirMovimientoRequest, MovementCategorySuggestion, 
    MovimientoDTO as MovementResponse, MovimientoDTO, RegistrarMovimientoRequest } from "@/types/movements";
import { CrearCategoriaRequest } from "@/types/categories";
import { Account, Currency } from "@/types/accounts";
    
import { ReporteAvance } from "@/types/budgets";


interface AccountDetailProps {
  account: Account;
  initialBalance: string | null;
  openingBalanceError: string | null;
  currency: Currency;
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
}

export default AccountDetailProps