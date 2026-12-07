import type { Currency } from "@/types/accounts";
import type { Patrimonio } from "@/types/patrimonio";

interface HeritageHeaderProps {
  date: string;
  todayDate: string;
  setDate: (date: string) => void;
  data: Patrimonio | null;
  changingBase: boolean;
  handleBaseCurrencyChange: (currencyCode: string) => void | Promise<void>;
  currencies: Currency[];
}

export function HeritageHeader({
  date,
  todayDate,
  setDate,
  data,
  changingBase,
  handleBaseCurrencyChange,
  currencies,
}: HeritageHeaderProps) {
  return (
    <header className="accounts-header patrimonio-header">
      <div>
        <p className="breadcrumb">
          Inicio <span>/</span> Patrimonio
        </p>
        <h1>Patrimonio</h1>
        <p>Consulta el valor de tus cuentas agrupado por moneda.</p>
      </div>
      <label className="patrimonio-date">
        Fecha de consulta
        <input
          type="date"
          value={date}
          max={todayDate}
          onChange={(event) => setDate(event.currentTarget.value)}
        />
      </label>
      <label className="patrimonio-date">
        Moneda base
        <select
          value={data?.moneda_base ?? ""}
          disabled={!data || changingBase}
          onChange={(event) =>
            void handleBaseCurrencyChange(event.currentTarget.value)
          }
        >
          {currencies.map((currency) => (
            <option key={currency.codigo} value={currency.codigo}>
              {currency.nombre} ({currency.codigo})
            </option>
          ))}
        </select>
      </label>
    </header>
  );
}