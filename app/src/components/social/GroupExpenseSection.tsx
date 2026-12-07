import { DetalleGrupoDTO } from "@/types/social"

interface GroupExpenseSectionProps{
    detalle:DetalleGrupoDTO; 
}

export function GroupExpenseSection({detalle}:GroupExpenseSectionProps){
    return (
        <section className="group-expenses" aria-labelledby="group-expenses-title">
        <div className="group-section-heading">
          <h3 id="group-expenses-title">Gastos compartidos</h3>
          <p>{detalle.gastos.length} gastos</p>
        </div>
        {detalle.gastos.length === 0 ? (
          <p className="group-empty">Todavía no hay gastos en este grupo.</p>
        ) : (
          <div className="group-expense-list">
            {[...detalle.gastos].reverse().map((gasto) => (
              <article className="group-expense-card" key={gasto.id}>
                <header>
                  <div>
                    <h4>{gasto.concepto}</h4>
                    <p>
                      {gasto.fecha} · Pagó @{gasto.pagador} ·{" "}
                      {gasto.regla === "iguales"
                        ? "Partes iguales"
                        : gasto.regla === "porcentajes"
                          ? "Porcentajes"
                          : "Montos fijos"}
                    </p>
                  </div>
                  <strong>
                    {gasto.monto} {detalle.moneda}
                  </strong>
                </header>
                <ul>
                  {gasto.partes.map((parte) => (
                    <li key={parte.usuario}>
                      <span>@{parte.usuario}</span>
                      <span>
                        {parte.monto} {detalle.moneda}
                        {parte.residuo && (
                          <small className="group-rounding">
                            Incluye 0,01 de redondeo
                          </small>
                        )}
                      </span>
                    </li>
                  ))}
                </ul>
              </article>
            ))}
          </div>
        )}
      </section>
    )
}