import type {
  CorregirMovimientoRequest,
  MovimientoDTO,
} from "@/types/movements";
import type { Currency } from "@/types/accounts";
import { CorrectionMovementForm } from "@/components/movements/CorrectionMovementForm";

interface AccountCorrectionFormProps {
  movement: MovimientoDTO;
  currency: Currency;
  onCorrect: (request: CorregirMovimientoRequest) => Promise<MovimientoDTO>;
  onMovementRegistered: (movement: MovimientoDTO) => void | Promise<void>;
  onClose: () => void;
}

function AccountCorrectionForm({
  movement,
  currency,
  onCorrect,
  onMovementRegistered,
  onClose,
}: AccountCorrectionFormProps) {
  return (
    <div
      className="movement-form-overlay"
      role="dialog"
      aria-modal="true"
      aria-labelledby="correction-dialog-title"
    >
      <div className="movement-form-dialog correction-dialog">
        <CorrectionMovementForm
          movement={movement}
          currency={currency}
          onCorrect={onCorrect}
          onRegistered={onMovementRegistered}
          onClose={onClose}
        />
      </div>
    </div>
  );
}

export default AccountCorrectionForm;
