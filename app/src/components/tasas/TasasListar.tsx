import { useMemo, useState } from "react";
import Decimal from "decimal.js";
import type { Currency } from "@/types/accounts";
import type { TasaDTO } from "@/types/tasas";

type TasasListarProps = {
  currencies: Currency[];
  rates: TasaDTO[];
  loading: boolean;
  deletingId: string | null;
  error: string;
  onDelete: (rate: TasaDTO) => void;
};

function formatAmount(value: string, currency?: Currency) {
  const decimals = Math.min(currency?.decimales ?? 8, 8);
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

export function TasasListar({
  currencies,
  rates,
  loading,
  deletingId,
  error,
  onDelete,
}: TasasListarProps) {
  const [pendingDelete, setPendingDelete] = useState<TasaDTO | null>(null);

  const groupedRates = useMemo(() => {
    const groups = new Map<string, TasaDTO[]>();
    for (const rate of rates) {
      const key = `${rate.moneda_origen}:${rate.moneda_destino}`;
      groups.set(key, [...(groups.get(key) ?? []), rate]);
    }
    return [...groups.entries()];
  }, [rates]);

  return (
    <>
      {error && (
        <p className="accounts-feedback tasas-error" role="alert">
          {error}
        </p>
      )}
      {loading ? (
        <p className="accounts-feedback">Cargando historial de tasas…</p>
      ) : groupedRates.length === 0 ? (
        <section className="tasas-empty">
          <h2>Sin tasas registradas</h2>
          <p>
            Registra una tasa para ver aquí el historial del par de monedas.
          </p>
        </section>
      ) : (
        <div className="tasas-history">
          {groupedRates.map(([pair, pairRates]) => {
            const [origin, destination] = pair.split(":");
            const originCurrency = currencies.find(
              (currency) => currency.codigo === origin,
            );
            const destinationCurrency = currencies.find(
              (currency) => currency.codigo === destination,
            );

            return (
              <section className="tasas-pair currency-list" key={pair}>
                <header>
                  <div>
                    <h2>
                      {origin} ➜ {destination}
                    </h2>
                    <p>
                      {originCurrency?.nombre ?? origin} a{" "}
                      {destinationCurrency?.nombre ?? destination}
                    </p>
                  </div>
                  <span>{pairRates.length} registros</span>
                </header>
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
                      {pairRates.map((rate) => (
                        <tr key={rate.id}>
                          <td>{rate.fecha}</td>
                          <td>
                            {formatAmount(rate.valor, destinationCurrency)}{" "}
                            {destination}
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
                              disabled={
                                rate.eliminada || deletingId === rate.id
                              }
                              onClick={() => setPendingDelete(rate)}
                            >
                              {deletingId === rate.id
                                ? "Eliminando…"
                                : "Eliminar"}
                            </button>
                          </td>
                        </tr>
                      ))}
                    </tbody>
                  </table>
                </div>
              </section>
            );
          })}
        </div>
      )}
      {pendingDelete && (
        <div className="rate-delete-overlay" role="presentation">
          <section
            className="rate-delete-dialog"
            role="dialog"
            aria-modal="true"
            aria-labelledby="delete-rate-title"
          >
            <h2 id="delete-rate-title">Eliminar tasa</h2>
            <p>
              ¿Eliminar la tasa {pendingDelete.moneda_origen} →{" "}
              {pendingDelete.moneda_destino} del {pendingDelete.fecha}?
            </p>
            <div className="rate-delete-actions">
              <button
                className="rate-delete-cancel"
                type="button"
                onClick={() => setPendingDelete(null)}
              >
                Cancelar
              </button>
              <button
                className="rate-delete-confirm"
                type="button"
                onClick={() => {
                  onDelete(pendingDelete);
                  setPendingDelete(null);
                }}
              >
                Eliminar tasa
              </button>
            </div>
          </section>
        </div>
      )}
    </>
  );
}
