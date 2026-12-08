import { invoke } from "@tauri-apps/api/core";
import type {
  ConsultarInformeRequest,
  ReporteEvolucionMensual,
  ReportePatrimonio,
} from "@/types/informes";

export function getMonthlyEvolutionReport(
  request: ConsultarInformeRequest,
): Promise<ReporteEvolucionMensual> {
  return invoke<ReporteEvolucionMensual>("consultar_evolucion_mensual", {
    datos: request,
  });
}

export function getPatrimonyReport(
  request: ConsultarInformeRequest,
): Promise<ReportePatrimonio> {
  return invoke<ReportePatrimonio>("consultar_reporte_patrimonio", {
    datos: request,
  });
}
