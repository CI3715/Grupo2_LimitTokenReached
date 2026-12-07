export type EstadoPresupuesto =
  | "EnOrden"
  | "CercaDelLimite"
  | "Excedido";

export type ViewMode = "budgets" | "report";


export type DefinirPresupuestoRequest = {
  categoria_id: string;
  limite: number;
  umbral_porcentaje: number;
  mes: string;
};

export type PresupuestoDTO = {
  id: string;
  categoria_id: string;
  categoria_nombre: string;
  limite: number;
  moneda_base: string;
  umbral_porcentaje: number;
  mes: string;
  creado_en: string;
};

export type TasaFaltantePresupuesto = {
  moneda_origen: string;
  moneda_destino: string;
  fecha_movimiento: string;
};

export type ReporteAvance = {
  categoria_id: string;
  categoria_nombre: string;
  limite: number;
  moneda_base: string;
  gastado: number | null;
  umbral_porcentaje: number;
  porcentaje_gastado: number | null;
  estado: EstadoPresupuesto | null;
  mes: string;
  tasas_faltantes: TasaFaltantePresupuesto[];
  monto_excedido: number | null;
};

export type GastoSubcategoria = {
  categoria_id: string;
  categoria_nombre: string;
  archivada: boolean;
  gastado: number | null;
  tasas_faltantes: TasaFaltantePresupuesto[];
  presupuesto: ReporteAvance | null;
};

export type GastoCategoria = {
  categoria_id: string;
  categoria_nombre: string;
  archivada: boolean;
  gastado: number | null;
  tasas_faltantes: TasaFaltantePresupuesto[];
  presupuesto: ReporteAvance | null;
  subcategorias: GastoSubcategoria[];
};

export type ReporteGastoCategorias = {
  fecha_desde: string;
  fecha_hasta: string;
  moneda_base: string;
  cuenta_id: string | null;
  categorias: GastoCategoria[];
};
