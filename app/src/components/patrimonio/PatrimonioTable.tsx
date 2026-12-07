import { RateCell } from "@/components/patrimonio/RateCell";
import type { PatrimonioTableView } from "@/types/patrimonio";

export function PatrimonioTable({
  table,
  baseCurrency,
}: {
  table: PatrimonioTableView;
  baseCurrency: string;
}) {
  return (
    <section
      className="patrimonio-currency currency-list"
      aria-labelledby={`currency-${table.currencyCode}`}
    >
      <div className="patrimonio-currency-heading">
        <div>
          <h2 id={`currency-${table.currencyCode}`}>{table.currencyTitle}</h2>
          <p>
            {table.accountCount}{" "}
            {table.accountCount === 1 ? "cuenta" : "cuentas"}
          </p>
        </div>
        <div className="patrimonio-currency-subtotal">
          <span>Subtotal en {table.currencyCode}</span>
          <strong>{table.subtotal}</strong>
        </div>
      </div>
      <div className="patrimonio-table-wrap">
        <table className="patrimonio-table">
          <thead>
            <tr>
              <th>Cuenta</th>
              <th>Saldo</th>
              <th>Tasa usada</th>
              <th>En {baseCurrency}</th>
            </tr>
          </thead>
          <tbody>
            {table.rows.map((row) => (
              <tr key={row.id}>
                <td>{row.accountName}</td>
                <td>{row.balance}</td>
                <td>
                  <RateCell rate={row.rate} />
                </td>
                <td>{row.convertedBalance ?? "—"}</td>
              </tr>
            ))}
            <tr>
              <th colSpan={3}>Subtotal convertido en {baseCurrency}</th>
              <th>{table.convertedSubtotal ?? "—"}</th>
            </tr>
          </tbody>
        </table>
      </div>
    </section>
  );
}
