
type TasasHeaderProps = {
  date: string;
  todayDate: string;
  onDateChange: (date: string) => void;
};

export function TasasHeader({
  date,
  todayDate,
  onDateChange,
}: TasasHeaderProps) {
  return (
    <header className="accounts-header tasas-header">
      <div>
        <p className="breadcrumb">
          Inicio <span>/</span> Tasas de cambio
        </p>
        <h1>Tasas de cambio</h1>
        <p>Registra tasas y consulta el historial de cada par de monedas.</p>
      </div>
      <label className="patrimonio-date">
        Historial hasta
        <input
          type="date"
          value={date}
          max={todayDate}
          onChange={(event) => onDateChange(event.currentTarget.value)}
        />
      </label>
    </header>
  );
}