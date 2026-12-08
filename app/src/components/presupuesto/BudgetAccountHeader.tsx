interface BudgetAccountHeaderProps {
  month: string;
  onMonthChange: (month: string) => void;
}

export function BudgetAccountHeader({ month, onMonthChange }: BudgetAccountHeaderProps) {
  return (
    <header className="accounts-header budgets-header">
      <div>
        <p className="breadcrumb">Inicio <span>/</span> Presupuestos</p>
        <h1>Presupuestos</h1>
        <p>Define límites mensuales y consulta el gasto por categoría. Los datos permanecen en este dispositivo.</p>
      </div>
      <label>
        Mes de presupuestos
        <input
          type="month"
          value={month}
          onChange={(event) => onMonthChange(event.target.value)}
        />
      </label>
    </header>
  );
}