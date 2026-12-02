import { listBudgetProgress } from "@/services/budgets";
import { movementError, registerMovement } from "@/services/registerMovement";
import type {
  CategoriaDTO,
  MovimientoDTO,
  MovementCategorySuggestion,
} from "@/types/movements";
import type { RegisterMovementFormValues } from "@/types/schemas";

export async function registerMovementFromForm(
  request: RegisterMovementFormValues,
): Promise<MovimientoDTO> {
  try {
    return await registerMovement(request);
  } catch (error: unknown) {
    throw movementError(error);
  }
}

export function suggestCategoryFromHistory(
  note: string,
  history: MovimientoDTO[],
  categories: CategoriaDTO[],
): MovementCategorySuggestion | null {
  const normalize = (value: string) =>
    value.toLocaleLowerCase().normalize("NFD").replace(/[\u0300-\u036f]/g, "");
  const words = (value: string) =>
    new Set(normalize(value).split(/[^\p{L}\p{N}]+/u).filter((word) => word.length >= 3));
  const noteWords = words(note);
  if (!noteWords.size) return null;

  let best: { category: CategoriaDTO; overlap: number } | null = null;
  for (const movement of history) {
    if (movement.tipo !== "Gasto" || movement.es_correccion || !movement.nota || !movement.categoria_id) continue;
    const overlap = [...noteWords].filter((word) => words(movement.nota ?? "").has(word)).length;
    if (overlap > (best?.overlap ?? 0)) {
      const category = categories.find((item) => item.id === movement.categoria_id && item.tipo === "Gasto");
      if (category) best = { category, overlap };
    }
  }
  return best && best.overlap > 0
    ? {
        categoriaId: best.category.id,
        categoriaNombre: best.category.nombre,
        nota: note,
        motivo: "Coincide con una descripción de gasto guardada en este dispositivo.",
      }
    : null;
}

export async function checkBudgetWarning(
  date: string,
  categoryId: string,
): Promise<string | null> {
  const progress = await listBudgetProgress(date.slice(0, 7));
  const budget = progress.find((item) => item.categoria_id === categoryId);
  if (budget?.estado === "CercaDelLimite") {
    return `Gasto guardado. Esta categoría alcanzó el umbral de aviso (${budget.umbral_porcentaje}%).`;
  }
  if (budget?.estado === "Excedido") {
    return `Gasto guardado. El presupuesto de esta categoría fue excedido${budget.porcentaje_gastado === null ? "" : ` (${budget.porcentaje_gastado.toFixed(1)}%)`}.`;
  }
  if (budget && budget.gastado === null) {
    return "Gasto guardado. No se pudo calcular el avance porque falta una tasa histórica.";
  }
  return null;
}
