// Espejo de crates/contrato/src/movimiento.rs. Los importes viajan como texto.
import Decimal from "decimal.js";
import {minorUnits} from "./account-money";
import type {
  CorrectMovementFormValues,
  RegisterMovementFormValues,
} from "./schemas";
export type TipoMovimientoDTO = "Ingreso" | "Gasto" | "Ajuste";
export type TipoRegistroMovimiento = Exclude<TipoMovimientoDTO, "Ajuste">;
export type TipoCategoriaDTO = "Ingreso" | "Gasto";

export interface CategoriaDTO {
  id: string;
  nombre: string;
  tipo: TipoCategoriaDTO;
  padre_id: string | null;
  archivada: boolean;
  creada_en: string;
}

export interface MovementCategorySuggestion {
  categoriaId: string;
  categoriaNombre: string;
  nota: string;
  motivo: string;
}

export type RegistrarMovimientoRequest = RegisterMovementFormValues;
export type CorregirMovimientoRequest = CorrectMovementFormValues;

export interface MovimientoDTO extends RegistrarMovimientoRequest {
  id: string;
  categoria_nombre?: string | null;
  es_correccion: boolean;
  movimiento_original_id: string | null;
  monto_resultante: string;
  gasto_grupo: boolean;
  grupo_id: string | null;
  grupo_gasto_id: string | null;

}

export interface MovementFormError {
  campo?: string;
  mensaje: string;
  // Una respuesta inesperada puede llegar después de que el comando haya guardado.
  verificarRegistro?: boolean;
}

// Comparación exacta exclusivamente para la advertencia de saldo negativo.
// No valida las reglas del dominio ni calcula el saldo persistido.
export function expenseExceedsBalance(amount: string, balance: string): boolean {
  const decimal = /^-?\d+(?:\.\d+)?$/;
  if (!decimal.test(amount) || !decimal.test(balance)) return false;
  const precision = Math.max(
    amount.split(".")[1]?.length ?? 0,
    balance.split(".")[1]?.length ?? 0,
  );
  function scaled(value: string): bigint {
    const negative = value.startsWith("-");
    const [whole, fraction = ""] = value.replace(/^-/, "").split(".");
    const units = BigInt(whole + fraction.padEnd(precision, "0"));
    return negative ? -units : units;
  }
  return scaled(amount) > scaled(balance);
}

export function movementEffect(movement:MovimientoDTO):Decimal{
  const value = minorUnits(movement.monto);
  return movement.tipo === "Gasto" ? value.neg() : value;
}