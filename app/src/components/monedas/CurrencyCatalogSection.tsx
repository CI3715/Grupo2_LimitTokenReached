import { Currency } from "@/types/accounts";

interface CurrencyCatalogSectionProps{
    loading: boolean; 
    currencies: Currency[];
}


export function CurrencyCatalogSection({loading, currencies}: CurrencyCatalogSectionProps){
    return(
        <section
            className="currency-catalog currency-list"
            aria-labelledby="currency-catalog-title"
          >
            <h2 id="currency-catalog-title">Catálogo disponible</h2>
            {loading ? (
              <p className="accounts-feedback">Cargando monedas…</p>
            ) : (
              <div className="currency-catalog-table-wrap">
                <table className="currency-catalog-table">
                  <thead>
                    <tr>
                      <th>Código</th>
                      <th>Nombre</th>
                      <th>Símbolo</th>
                      <th>Decimales</th>
                      <th>Tipo</th>
                    </tr>
                  </thead>
                  <tbody>
                    {currencies.map((currency) => (
                      <tr key={currency.codigo}>
                        <td>{currency.codigo}</td>
                        <td>{currency.nombre}</td>
                        <td>{currency.simbolo}</td>
                        <td>{currency.decimales}</td>
                        <td>
                          {currency.es_del_catalogo ? "De fábrica" : "Propia"}
                        </td>
                      </tr>
                    ))}
                  </tbody>
                </table>
              </div>
            )}
            <p className="currency-catalog-hint">
              Las monedas del catálogo se pueden elegir al crear una cuenta.
            </p>
          </section>
    )
}