import {amount} from "@/types/account-money";
import { minorUnits } from "@/types/account-money";
import  {Account, Currency } from "@/types/accounts";


interface AccountBallanceProps {
  account: Account;
  currency: Currency;
}

function AccountBallance ({account, currency}: AccountBallanceProps) {
    const currentBalance = minorUnits(account.saldo);
    return (
           <section className="account-balance-hero" aria-labelledby="current-balance-title">
            <div>
              <p id="current-balance-title">Saldo actual</p>
              <strong>{amount(currentBalance, currency)}</strong>
            </div>
            <span className="currency-chip">{account.moneda_codigo}</span>
          </section>
    )
}

export default AccountBallance;