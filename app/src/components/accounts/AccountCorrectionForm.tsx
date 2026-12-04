import { useState } from "react";
import { CorregirMovimientoRequest, MovimientoDTO } from "@/types/movements";
import { Currency } from "@/types/accounts";
import { CorrectionMovementForm } from "@/components/movements/CorrectionMovementForm";

interface AccountCorrectionFormProps {
    movements: MovimientoDTO[];
    currency: Currency;
    onCorrect: (request: CorregirMovimientoRequest) => Promise<MovimientoDTO>;
    onMovementRegistered: (movement: MovimientoDTO) => void | Promise<void>;
}

function AccountCorrectionForm({ movements, currency, onCorrect, onMovementRegistered }: AccountCorrectionFormProps){
    const [correctionMovement, setCorrectionMovement] = useState<MovimientoDTO | null>(null);

    if (!correctionMovement) {
        return null;
    }
  
    return (
        <div className="movement-form-overlay" role="dialog" aria-modal="true" aria-labelledby="correction-dialog-title">
            <div className="movement-form-dialog correction-dialog">
                <CorrectionMovementForm
                    movement={correctionMovement}
                    currency={currency}
                    onCorrect={onCorrect}
                    onRegistered={onMovementRegistered}
                    onClose={() => setCorrectionMovement(null)}
                />
            </div>
        </div>
    )
}

export default AccountCorrectionForm;