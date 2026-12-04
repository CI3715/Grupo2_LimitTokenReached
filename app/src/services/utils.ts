import { Decimal } from "decimal.js";
import { Currency } from "@/types/accounts";
import { MovimientoDTO } from "@/types/movements";
import { minorUnits } from "@/types/account-money";


export function amount(value: Decimal, currency?: Currency) {
  return `${currency?.simbolo ?? ""} ${value.toString()}`.trim();
}

export function movementEffect(movement: MovimientoDTO): Decimal {
  const value = minorUnits(movement.monto);
  return movement.tipo === "Gasto" ? value.neg() : value;
}

