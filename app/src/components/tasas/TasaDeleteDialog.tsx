import type { TasaDTO } from "@/types/tasas";

type TasaDeleteDialogProps = {
  rate: TasaDTO;
  onCancel: () => void;
  onConfirm: () => void;
};

export function TasaDeleteDialog({
  rate,
  onCancel,
  onConfirm,
}: TasaDeleteDialogProps) {
  return (
    <div className="rate-delete-overlay" role="presentation">
      <section
        className="rate-delete-dialog"
        role="dialog"
        aria-modal="true"
        aria-labelledby="delete-rate-title"
      >
        <h2 id="delete-rate-title">Eliminar tasa</h2>
        <p>
          ¿Eliminar la tasa {rate.moneda_origen} → {rate.moneda_destino} del{" "}
          {rate.fecha}?
        </p>
        <div className="rate-delete-actions">
          <button
            className="rate-delete-cancel"
            type="button"
            onClick={onCancel}
          >
            Cancelar
          </button>
          <button
            className="rate-delete-confirm"
            type="button"
            onClick={onConfirm}
          >
            Eliminar tasa
          </button>
        </div>
      </section>
    </div>
  );
}
