export function EmptyAccountsState({
  onCreateAccount,
  disabled = false,
}: {
  onCreateAccount: () => void;
  disabled?: boolean;
}) {
  return (
    <div className="empty-accounts">
      <span aria-hidden="true">＋</span>
      <h3>Todavía no tienes cuentas</h3>
      <p>
        Crea tu primera cuenta para comenzar a organizar tu dinero por moneda.
      </p>
      <button
        className="account-primary"
        onClick={onCreateAccount}
        disabled={disabled}
      >
        Crear mi primera cuenta
      </button>
    </div>
  );
}
