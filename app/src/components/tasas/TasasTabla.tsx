import Decimal from "decimal.js";
import type { Currency } from "@/types/accounts";
import type { TasaDTO } from "@/types/tasas";

type TasasTablaProps = {
  rates: TasaDTO[];
  origin: string;
  destination: string;
  destinationCurrency?: Currency;
  deletingId: string | null;
  onDelete: (rate: TasaDTO) => void;
};

const MAX_DISPLAY_DECIMALS = 8;

function formatAmount(value: string, currency?: Currency) {
  const decimals = Math.min(
    currency?.decimales ?? MAX_DISPLAY_DECIMALS,
    MAX_DISPLAY_DECIMALS,
  );
  const [integerPart, fractionPart] = new Decimal(value)
    .toFixed(decimals)
    .split(".");
  const integer = new Intl.NumberFormat("es-VE", {
    maximumFractionDigits: 0,
  }).format(BigInt(integerPart));

  if (decimals === 0) return integer;

  const decimalSeparator =
    new Intl.NumberFormat("es-VE")
      .formatToParts(1.1)
      .find((part) => part.type === "decimal")?.value ?? ",";

  return `${integer}${decimalSeparator}${fractionPart}`;
}

export function TasasTabla({
  rates,
  origin,
  destination,
  destinationCurrency,
  deletingId,
  onDelete,
}: TasasTablaProps) {
  return (
    <div className="patrimonio-table-wrap">
      <table className="tasas-table">
        <thead>
          <tr>
            <th>Fecha</th>
            <th>Valor (1 {origin})</th>
            <th>Fuente</th>
            <th>Estado</th>
            <th>Acción</th>
          </tr>
        </thead>
        <tbody>
          {rates.map((rate) => (
            <tr key={rate.id}>
              <td>{rate.fecha}</td>
              <td>
                {formatAmount(rate.valor, destinationCurrency)} {destination}
              </td>
              <td>{rate.fuente}</td>
              <td>
                <span
                  className={
                    rate.eliminada
                      ? "tasas-status tasas-status-deleted"
                      : "tasas-status"
                  }
                >
                  {rate.eliminada ? "Eliminada" : "Activa"}
                </span>
              </td>
              <td>
                <button
                  className="tasas-delete-button"
                  type="button"
                  disabled={rate.eliminada || deletingId === rate.id}
                  onClick={() => onDelete(rate)}
                >
                  {deletingId === rate.id ? "Eliminando…" : "Eliminar"}
                </button>
              </td>
            </tr>
          ))}
        </tbody>
      </table>
    </div>
  );
}
