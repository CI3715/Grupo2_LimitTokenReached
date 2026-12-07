import { TasasTabla } from "@/components/tasas/TasasTabla";
import type { Currency } from "@/types/accounts";
import type { TasaDTO } from "@/types/tasas";

type TasasParProps = {
  origin: string;
  destination: string;
  rates: TasaDTO[];
  currencies: Currency[];
  deletingId: string | null;
  onDelete: (rate: TasaDTO) => void;
};

export function TasasPar({
  origin,
  destination,
  rates,
  currencies,
  deletingId,
  onDelete,
}: TasasParProps) {
  const originCurrency = currencies.find(
    (currency) => currency.codigo === origin,
  );
  const destinationCurrency = currencies.find(
    (currency) => currency.codigo === destination,
  );

  return (
    <section className="tasas-pair currency-list">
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
        <span>{rates.length} registros</span>
      </header>
      <TasasTabla
        rates={rates}
        origin={origin}
        destination={destination}
        destinationCurrency={destinationCurrency}
        deletingId={deletingId}
        onDelete={onDelete}
      />
    </section>
  );
}
