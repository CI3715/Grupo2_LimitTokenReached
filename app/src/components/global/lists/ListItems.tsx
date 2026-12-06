//Imports necesarios
import Decimal from "decimal.js";
import type { Currency } from "../../types/accounts";

interface ListItemsProps{
    texto: string;
    initial: Decimal;
    currency?: Currency;
}

function amount(value: Decimal, currency?: Currency) {
  return `${currency?.simbolo ?? ""} ${value.toString()}`.trim();
}

function ListItems({texto , initial, currency}: ListItemsProps) {

    return(
        <div>
        <span className="composition-dot initial" />
        <span>{texto}</span>
        <strong className="composition-money">{amount(initial, currency)}</strong>
    </div> 
    )
   
}

export default ListItems;