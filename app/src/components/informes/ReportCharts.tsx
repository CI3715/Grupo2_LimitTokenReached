"use client";

import {
  BarElement,
  CategoryScale,
  Chart as ChartJS,
  Legend,
  LinearScale,
  LineElement,
  PointElement,
  Tooltip,
  type ChartData,
  type ChartOptions,
} from "chart.js";
import { Bar, Line } from "react-chartjs-2";
import { amountForChart } from "@/utils/formatReportAmount";

ChartJS.register(
  BarElement,
  CategoryScale,
  Legend,
  LinearScale,
  LineElement,
  PointElement,
  Tooltip,
);

function barOptions(currency: string): ChartOptions<"bar"> {
  return {
    responsive: true,
    maintainAspectRatio: false,
    interaction: { mode: "index", intersect: false },
    plugins: {
      legend: { position: "bottom" },
      tooltip: { enabled: true },
    },
    scales: {
      x: {
        grid: { display: false },
        ticks: { autoSkip: true, maxRotation: 0 },
      },
      y: {
        beginAtZero: true,
        ticks: {
          callback: (value) =>
            `${new Intl.NumberFormat("es-VE", { maximumFractionDigits: 0 }).format(Number(value))} ${currency}`,
        },
      },
    },
  };
}

function lineOptions(currency: string): ChartOptions<"line"> {
  return {
    responsive: true,
    maintainAspectRatio: false,
    interaction: { mode: "index", intersect: false },
    spanGaps: false,
    plugins: {
      legend: { position: "bottom" },
      tooltip: { enabled: true },
    },
    scales: {
      x: {
        grid: { display: false },
        ticks: { autoSkip: true, maxRotation: 0 },
      },
      y: {
        ticks: {
          callback: (value) =>
            `${new Intl.NumberFormat("es-VE", { maximumFractionDigits: 0 }).format(Number(value))} ${currency}`,
        },
      },
    },
  };
}

export function ExpenseBars({
  labels,
  spent,
  limits,
  currency,
}: {
  labels: string[];
  spent: Array<number | null>;
  limits: Array<number | null>;
  currency: string;
}) {
  const hasLimits = limits.some((limit) => limit !== null);
  const data: ChartData<"bar", Array<number | null>, string> = {
    labels,
    datasets: [
      {
        label: "Gasto",
        data: spent,
        backgroundColor: "#3b7165",
        borderRadius: 5,
      },
      ...(hasLimits
        ? [{
            label: "Límite del presupuesto",
            data: limits,
            backgroundColor: "#d9a441",
            borderRadius: 5,
          }]
        : []),
    ],
  };
  return <Bar data={data} options={barOptions(currency)} />;
}

export function PatrimonyCompositionBars({
  labels,
  values,
  currency,
}: {
  labels: string[];
  values: Array<string | null>;
  currency: string;
}) {
  const data: ChartData<"bar", Array<number | null>, string> = {
    labels,
    datasets: [{
      label: `Composición (${currency})`,
      data: values.map((value) => amountForChart(value)),
      backgroundColor: "#3b7165",
      borderRadius: 5,
    }],
  };
  return <Bar data={data} options={barOptions(currency)} />;
}

export function PatrimonyEvolutionLine({
  labels,
  values,
  currency,
}: {
  labels: string[];
  values: Array<string | null>;
  currency: string;
}) {
  const data: ChartData<"line", Array<number | null>, string> = {
    labels,
    datasets: [{
      label: `Patrimonio al cierre (${currency})`,
      data: values.map((value) => amountForChart(value)),
      borderColor: "#3b7165",
      backgroundColor: "#3b7165",
      pointBackgroundColor: values.map((value) => value === null ? "#a95046" : "#3b7165"),
      pointRadius: 5,
      spanGaps: false,
      tension: 0.25,
    }],
  };
  return <Line data={data} options={lineOptions(currency)} />;
}

export function MonthlyIncomeExpenseBars({
  labels,
  income,
  expenses,
  currency,
}: {
  labels: string[];
  income: Array<string | null>;
  expenses: Array<string | null>;
  currency: string;
}) {
  const data: ChartData<"bar", Array<number | null>, string> = {
    labels,
    datasets: [
      {
        label: "Ingresos",
        data: income.map((value) => amountForChart(value)),
        backgroundColor: "#3b7165",
        borderRadius: 5,
      },
      {
        label: "Gastos",
        data: expenses.map((value) => amountForChart(value)),
        backgroundColor: "#c46b58",
        borderRadius: 5,
      },
    ],
  };
  return <Bar data={data} options={barOptions(currency)} />;
}
