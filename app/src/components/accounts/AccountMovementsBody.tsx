import { MovimientoDTO } from "@/types/movements";
import { minorUnits } from "@/types/account-money";
import { Currency } from "@/types/accounts";
import { useState } from "react";
import { Decimal } from "decimal.js";
import {amount, movementEffect} from "@/services/utils";
interface AccountMovementsBodyProps {
    movements: MovimientoDTO[];
    currency?: Currency;
    movementsError?: string | null; 

}


function AccountMovementsBody({movements, currency, movementsError}: AccountMovementsBodyProps) {

    //constantes usadas por el componente 
    const correctionByOriginal = new Map<string, MovimientoDTO[]>();


    //estados usados por el componente
    const [correctionMovement, setCorrectionMovement] = useState<MovimientoDTO | null>(null);
    return (
        <section className="movements-list" aria-labelledby="movements-title">
                <div className="section-heading">
                  <div>
                    <h2 id="movements-title">Movimientos</h2>
                    <p>{movements.length} {movements.length === 1 ? "movimiento" : "movimientos"}</p>
                  </div>
                </div>
                {movementsError && <p className="account-error" role="alert">{movementsError}</p>}
                {movements.length ? (
                  <ul>
                    {movements.map((movement) => {
                      if (movement.es_correccion) return null;
                      const isExpense = movement.tipo === "Gasto";
                      const value = minorUnits(movement.monto);
                      const signedValue = isExpense ? value.neg() : value;
                      const corrections = correctionByOriginal.get(movement.id) ?? [];
                      const isCorrected = corrections.length > 0;
                      return (
                          <li key={movement.id}>
                          <div className={`movement-row ${isCorrected ? "corrected" : ""}`}>
                            <span className={`movement-icon ${isExpense ? "expense" : movement.es_correccion ? "adjustment" : "income"}`} aria-hidden="true">
                              {isExpense ? "−" : movement.es_correccion ? "↕" : "+"}
                            </span>
                            <div className="movement-description">
                              <strong>{movement.es_correccion ? "Corrección" : (movement.categoria_nombre ?? movement.tipo)}</strong>
                              <span>{movement.nota || "Sin nota"}</span>
                              <span className="movement-date">{movement.fecha}</span>
                              {!movement.es_correccion && isCorrected && <small className="movement-corrected-label">Corregido</small>}
                            </div>
                            <strong className={`movement-amount ${isExpense ? "expense" : "income"}`}>
                              {amount(signedValue, currency)}
                            </strong>
                            {!movement.es_correccion && !movement.gasto_grupo && (
                                <button
                                type="button"
                                className="account-secondary movement-correct-button"
                                onClick={() => {
                                  setCorrectionMovement(movement);
                                }}
                              >
                                {isCorrected ? "Corregir nuevamente" : "Corregir"}
                              </button>
                            )}
                          </div>
                          {corrections.map((correction) => (
                              <div className="movement-row movement-adjustment-row" key={correction.id}>
                              <span className="movement-icon adjustment" aria-hidden="true">↕</span>
                              <div className="movement-description">
                                <strong>Corrección</strong>
                                <span className="movement-adjustment-amount">
                                  Nuevo monto: {amount(minorUnits(correction.monto_resultante), currency)}
                                </span>
                                <span className="movement-date">{correction.fecha}</span>
                              </div>
                              <strong className={`movement-amount ${isExpense ? "expense" : "income"}`}>
                                {amount(movementEffect(correction), currency)}
                              </strong>
                            </div>
                          ))}
                        </li>
                      );
                    })}
                  </ul>
                ) : (
                    <p className="empty-movements">Esta cuenta todavía no tiene movimientos.</p>
                )}
              </section>
)}

export default AccountMovementsBody;