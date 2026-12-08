function formatLocalDate(date: Date) {
  return `${date.getFullYear()}-${String(date.getMonth() + 1).padStart(2, "0")}-${String(date.getDate()).padStart(2, "0")}`;
}

export function twelveCompleteMonths() {
  const today = new Date();
  const lastDayOfPreviousMonth = new Date(today.getFullYear(), today.getMonth(), 0);
  const firstDay = new Date(
    lastDayOfPreviousMonth.getFullYear(),
    lastDayOfPreviousMonth.getMonth() - 11,
    1,
  );
  return {
    from: formatLocalDate(firstDay),
    to: formatLocalDate(lastDayOfPreviousMonth),
  };
}

export function formatReportMonth(month: string) {
  const [year, value] = month.split("-").map(Number);
  return new Intl.DateTimeFormat("es-VE", {
    month: "short",
    year: "numeric",
  }).format(new Date(year, value - 1, 1));
}
