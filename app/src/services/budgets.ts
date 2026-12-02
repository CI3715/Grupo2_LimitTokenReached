import { invoke } from "@tauri-apps/api/core";
import type {
  DefinirPresupuestoRequest,
  PresupuestoDTO,
  ReporteAvance,
  ReporteGastoCategorias,
} from "@/types/budgets";

export function defineBudget(
  request: DefinirPresupuestoRequest,
): Promise<PresupuestoDTO> {
  return invoke<PresupuestoDTO>("definir_presupuesto", { datos: request });
}

export function deleteBudget(
  presupuestoId: string,
  mes: string,
): Promise<void> {
  return invoke<void>("eliminar_presupuesto", {
    datos: { presupuesto_id: presupuestoId },
    mes,
  });
}

export function listBudgets(mes: string): Promise<PresupuestoDTO[]> {
  return invoke<PresupuestoDTO[]>("listar_presupuestos", { mes });
}

export function getBaseCurrency(): Promise<string> {
  return invoke<string>("consultar_moneda_base");
}

export function listBudgetProgress(mes: string): Promise<ReporteAvance[]> {
  return invoke<ReporteAvance[]>("consultar_avances_presupuestos", { mes });
}

export function getCategoryExpenseReport(request: {
  fecha_desde: string;
  fecha_hasta: string;
  cuenta_id: string | null;
}): Promise<ReporteGastoCategorias> {
  return invoke<ReporteGastoCategorias>("consultar_reporte_gasto_categorias", {
    datos: request,
  });
}
