//Este componente contiene los detalles de la barra de las cuentas 
//ES decir, es la seccion que maneja los gastos, los ingresos, ajustes, etc
import ListItems from "@/components/global/lists/ListItems";
import initial from "decimal.js";
import type {Currency} from "../../types/accounts";

interface AccountSectionDetailsProps {
    initial: initial | null;
    openingBalanceError: string | null;
    income: initial;
    expenses: initial;
    adjustments: initial;
    currency?: Currency;
}

function AccountSectionDetails({ initial, openingBalanceError, income, expenses, adjustments, currency }: AccountSectionDetailsProps){
    return (

          <section className="balance-composition" aria-labelledby="composition-title">
            <div className="section-heading">
              <div>
                <h2 id="composition-title">Composición del saldo</h2>
                <p>Cómo se forma el saldo actual de tu cuenta</p>
              </div>
            </div>
            <div className="composition-grid">
              {initial === null ? (
                <div role="alert">
                  <strong>Saldo inicial no disponible</strong>
                  <p>{openingBalanceError}</p>
                </div>
              ) : (
                <ListItems texto="Saldo inicial" initial={initial} currency={currency} />
              )}
              <ListItems texto="Ingresos" initial={income} currency={currency} />
              <ListItems texto="Gastos" initial={expenses.neg()} currency={currency} />
              <ListItems texto = "Ajustes" initial={adjustments} currency={currency} />
            </div>
          </section>
    )
}

export default AccountSectionDetails;