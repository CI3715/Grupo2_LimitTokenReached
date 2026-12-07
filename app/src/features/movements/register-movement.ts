import { listBudgetProgress } from "@/services/budgets";
import { movementError, registerMovement } from "@/services/registerMovement";
import type { MovimientoDTO } from "@/types/movements";
import type { ReporteAvance } from "@/types/budgets";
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

export async function getBudgetProgressForCategory(
  date: string,
  categoryId: string,
): Promise<ReporteAvance | null> {
  const progress = await listBudgetProgress(date.slice(0, 7));
  return progress.find((item) => item.categoria_id === categoryId) ?? null;
}

export function budgetCrossingWarning(
  before: ReporteAvance | null,
  after: ReporteAvance | null,
): string | null {
  if (!after) return null;
  if (after.gastado === null) {
    return "Gasto guardado. No se pudo calcular el avance porque falta una tasa histórica.";
  }
  const crossedThreshold =
    before?.estado === "EnOrden" && after.estado === "CercaDelLimite";
  const crossedLimit =
    before?.estado !== "Excedido" && after.estado === "Excedido";
  if (crossedLimit) {
    return `Gasto guardado. Se superó el límite del presupuesto${after.porcentaje_gastado === null ? "" : ` (${after.porcentaje_gastado.toFixed(1)}%)`}.`;
  }
  if (crossedThreshold) {
    return `Gasto guardado. Se alcanzó el umbral de aviso (${after.umbral_porcentaje}%).`;
  }
  return null;
}
