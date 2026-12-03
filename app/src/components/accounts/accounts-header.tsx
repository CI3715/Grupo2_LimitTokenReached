export function AccountsHeader({
  onCreateAccount,
  onImportDefaultAccounts,
  mostrarImportacionDefault,
  disabled,
}: {
  onCreateAccount: () => void;
  onImportDefaultAccounts: () => void;
  mostrarImportacionDefault: boolean;
  disabled: boolean;
}) {
  return (
    <header className="accounts-header">
      <div>
        <p className="breadcrumb">
          Inicio <span>/</span> Mis cuentas
        </p>
        <h1>Mis cuentas</h1>
        <p>Todo lo que tienes, organizado por moneda.</p>
      </div>
      <div className="accounts-header-actions">
        {mostrarImportacionDefault && (
          <button
            type="button"
            className="account-secondary"
            onClick={onImportDefaultAccounts}
            disabled={disabled}
          >
            Traer cuentas locales
          </button>
        )}
        <button
          className="account-primary"
          onClick={onCreateAccount}
          disabled={disabled}
        >
          <span aria-hidden="true">＋</span> Nueva cuenta
        </button>
      </div>
    </header>
  );
}
