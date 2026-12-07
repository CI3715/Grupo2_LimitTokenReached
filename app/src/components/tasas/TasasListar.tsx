import { useMemo, useState } from "react";
import { TasaDeleteDialog } from "@/components/tasas/TasaDeleteDialog";
import { TasasPar } from "@/components/tasas/TasasPar";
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

  function confirmDelete() {
    if (!pendingDelete) return;
    onDelete(pendingDelete);
    setPendingDelete(null);
  }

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
            return (
              <TasasPar
                key={pair}
                origin={origin}
                destination={destination}
                rates={pairRates}
                currencies={currencies}
                deletingId={deletingId}
                onDelete={setPendingDelete}
              />
            );
          })}
        </div>
      )}
      {pendingDelete && (
        <TasaDeleteDialog
          rate={pendingDelete}
          onCancel={() => setPendingDelete(null)}
          onConfirm={confirmDelete}
        />
      )}
    </>
  );
}
