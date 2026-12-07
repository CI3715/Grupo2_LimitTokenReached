
interface HeritageSummaryProps {
  baseCurrency: string;
  date: string;
  formattedTotal: string;
}

export function HeritageSummary({
  baseCurrency,
  date,
  formattedTotal,
}: HeritageSummaryProps) {
  return (
    <>
      <div className="patrimonio-summary">
        <span>
          Moneda base: <strong>{baseCurrency}</strong>
        </span>
        <span>
          Fecha: <strong>{date}</strong>
        </span>
      </div>
      <div className="patrimonio-total">
        <strong>Total consolidado en {baseCurrency}</strong>
        <strong>{formattedTotal}</strong>
      </div>
    </>
  );
}