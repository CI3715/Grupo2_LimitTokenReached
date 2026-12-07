import type { RateCellPresentation } from "@/types/patrimonio";

export function RateCell({ rate }: { rate: RateCellPresentation }) {
  if (rate.kind === "base") {
    return (
      <span className="patrimonio-rate-content patrimonio-rate-muted">
        Moneda base
      </span>
    );
  }

  if (rate.kind === "missing") {
    return (
      <span className="patrimonio-rate-content patrimonio-rate-missing">
        {rate.message}
      </span>
    );
  }

  return (
    <span className="patrimonio-rate-content">
      {rate.value}
      <small>{rate.details}</small>
    </span>
  );
}