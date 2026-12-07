import { DetalleGrupoDTO } from "@/types/social"

interface GroupBalanceSectionProps{
    detalle:DetalleGrupoDTO; 
}

export function GroupBalanceSection({detalle}:GroupBalanceSectionProps){
    return (

      <section className="group-balances" aria-labelledby="group-balances-title">
        <div className="group-section-heading">
          <h3 id="group-balances-title">Balances</h3>
          <p>Positivo: le deben · negativo: debe</p>
        </div>
        <div className="group-balance-list">
          {Object.entries(detalle.balances).map(([nombre, balance]) => (
            <article className="group-balance-card" key={nombre}>
              <span>@{nombre}</span>
              <strong className={balance.startsWith("-") ? "is-negative" : "is-positive"}>
                {balance} {detalle.moneda}
              </strong>
            </article>
          ))}
        </div>
      </section>
    )
}