import { PatrimonioTableView, Patrimonio } from "@/types/patrimonio"
import { PatrimonioTable } from "./PatrimonioTable"

interface PatrimonioTableScrollProps{
    tables: PatrimonioTableView[];
    data: Patrimonio; 
}

export function PatrimonioTableScroll(
    {tables, data}: PatrimonioTableScrollProps
){
    return (
        <div className="patrimonio-tables-scroll">
            <div className="patrimonio-tables">
              {tables.map((table) => (
                <PatrimonioTable
                  key={table.currencyCode}
                  table={table}
                  baseCurrency={data.moneda_base}
                />
              ))}
            </div>
        </div>
    )
}