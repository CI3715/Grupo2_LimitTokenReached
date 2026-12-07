
function today() {
  const date = new Date();
  return `${date.getFullYear()}-${String(date.getMonth() + 1).padStart(2, "0")}-${String(date.getDate()).padStart(2, "0")}`;
}

type TasasHeaderProps = {
  date: string;
  onDateChange: (date: string) => void;
};

export function TasasHeader({ date, onDateChange }: TasasHeaderProps) {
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
          max={today()}
          onChange={(event) => onDateChange(event.currentTarget.value)}
        />
      </label>
    </header>
  );
}