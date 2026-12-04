import { Account } from "@/types/accounts"
import Link from "next/link";
interface AccountHeaderProps {
    account: Account;
    onOpenMovementForm: () => void;
}

function AccountHeader({account, onOpenMovementForm}: AccountHeaderProps) {
    return (
        <header className="accounts-header">
            <div>
              <p className="breadcrumb"><Link href="/">Mis cuentas</Link> <span>/</span> {account.nombre}</p>
              <h1>{account.nombre}</h1>
              <p>{account.tipo.replace("_", " ")} · {account.moneda_codigo}</p>
            </div>
            <div className="account-detail-actions">
              <button type="button" className="account-primary" onClick={onOpenMovementForm}>
                Registrar movimiento
              </button>
              <Link href="/" className="account-secondary"> Volver a cuentas</Link>
            </div>
          </header>
    )
}

export default AccountHeader;