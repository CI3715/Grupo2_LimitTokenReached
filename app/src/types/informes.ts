export type ConsultarInformeRequest = {
  fecha_desde: string;
  fecha_hasta: string;
  cuenta_id: string | null;
};

export type TasaFaltanteInforme = {
  moneda_origen: string;
  moneda_destino: string;
  fecha: string;
};

export type PuntoEvolucionMensual = {
  mes: string;
  ingresos: string | null;
  gastos: string | null;
  resultado_neto: string | null;
  tasas_faltantes: TasaFaltanteInforme[];
};

export type ReporteEvolucionMensual = {
  fecha_desde: string;
  fecha_hasta: string;
  moneda_base: string;
  cuenta_id: string | null;
  hay_datos: boolean;
  meses: PuntoEvolucionMensual[];
};

export type ComposicionPatrimonioCuenta = {
  cuenta_id: string;
  nombre_cuenta: string;
  moneda: string;
  saldo_moneda: string;
  valor_base: string | null;
  tasa_faltante: TasaFaltanteInforme | null;
};

export type PuntoPatrimonioMensual = {
  mes: string;
  fecha_cierre: string;
  total_consolidado: string | null;
  tasas_faltantes: TasaFaltanteInforme[];
};

export type ReportePatrimonio = {
  fecha_desde: string;
  fecha_hasta: string;
  moneda_base: string;
  cuenta_id: string | null;
  hay_datos: boolean;
  composicion: ComposicionPatrimonioCuenta[];
  evolucion_mensual: PuntoPatrimonioMensual[];
};
