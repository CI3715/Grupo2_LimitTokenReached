import Decimal from "decimal.js";

export function formatReportAmount(
  value: string | number | null,
  currency: string,
  decimals = 2,
  scaled = false,
) {
  if (value === null) return "Sin dato";
  const amount = new Decimal(value);
  const exactAmount = scaled ? amount.div(100_000_000) : amount;
  const [integerPart, fractionPart] = exactAmount.toFixed(decimals).split(".");
  const integer = new Intl.NumberFormat("es-VE", {
    maximumFractionDigits: 0,
  }).format(BigInt(integerPart));
  const separator =
    new Intl.NumberFormat("es-VE")
      .formatToParts(1.1)
      .find((part) => part.type === "decimal")?.value ?? ",";

  return decimals === 0
    ? `${integer} ${currency}`
    : `${integer}${separator}${fractionPart} ${currency}`;
}

export function amountForChart(value: string | number | null, scaled = false) {
  if (value === null) return null;
  const amount = Number(value);
  return scaled ? amount / 100_000_000 : amount;
}

export function rateMissingLabel(
  rates: Array<{
    moneda_origen: string;
    moneda_destino: string;
    fecha?: string;
    fecha_movimiento?: string;
  }>,
) {
  return rates
    .map(
      (rate) =>
        `Falta tasa ${rate.moneda_origen} → ${rate.moneda_destino} al ${rate.fecha ?? rate.fecha_movimiento ?? "fecha desconocida"}`,
    )
    .join("; ");
}
