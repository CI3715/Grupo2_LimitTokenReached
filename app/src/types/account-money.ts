import Decimal from "decimal.js";
import type {Currency} from "@/types/accounts"
export function minorUnits(amount: string): Decimal {
  return new Decimal(amount);
}

export function clearAmountInput(value: string): string {
  const normalized = value.replace(",", ".").replace(/[^\d.]/g, "");
  const separatorIndex = normalized.indexOf(".");
  if (separatorIndex < 0) return normalized;

  const whole = normalized.slice(0, separatorIndex);
  const fraction = normalized.slice(separatorIndex + 1).replace(/\./g, "");
  return `${whole}.${fraction}`;
}

export function amount(value:Decimal, currency:Currency) {
  return `${currency?.simbolo ?? ""} ${value.toString()}`.trim();
}