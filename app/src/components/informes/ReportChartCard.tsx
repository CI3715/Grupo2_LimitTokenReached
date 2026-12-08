"use client";

import type { ReactNode } from "react";

export type ReportTableRow = {
  key?: string;
  label: string;
  values: string[];
  note?: string;
};

export function ReportChartCard({
  title,
  description,
  chart,
  columns,
  rows,
}: {
  title: string;
  description: string;
  chart: ReactNode;
  columns: string[];
  rows: ReportTableRow[];
}) {
  return (
    <section className="report-chart-card">
      <header>
        <div>
          <h2>{title}</h2>
          <p>{description}</p>
        </div>
      </header>
      <div className="report-chart-plot" role="img" aria-label={title}>
        {chart}
      </div>
      <div className="report-chart-table-wrap">
        <table className="report-chart-table" aria-label={`Valores exactos: ${title}`}>
          <thead>
            <tr>
              <th scope="col">Periodo o elemento</th>
              {columns.map((column) => (
                <th scope="col" key={column}>{column}</th>
              ))}
              <th scope="col">Observaciones</th>
            </tr>
          </thead>
          <tbody>
            {rows.map((row) => (
              <tr key={row.key ?? row.label}>
                <th scope="row">{row.label}</th>
                {row.values.map((value, index) => (
                  <td key={`${row.label}-${columns[index]}`}>{value}</td>
                ))}
                <td>{row.note ?? "—"}</td>
              </tr>
            ))}
          </tbody>
        </table>
      </div>
    </section>
  );
}
