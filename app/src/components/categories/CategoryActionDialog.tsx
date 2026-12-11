import {CategoriesFooter} from "@/components/categories/CategoriesFooter";
import {CategoryActionDialogProps} from "@/interfaces/categories/categories";
import { useEffect, useRef} from "react";

export function CategoryActionDialog({
  category,
  action,
  isUsed,
  busy,
  onCancel,
  onConfirm,
}: CategoryActionDialogProps) {
  const dialog = useRef<HTMLDialogElement>(null);
  const isArchive = action === "archive";
  const isUsageWarning = isArchive && isUsed;

  useEffect(() => {
    const node = dialog.current;
    const previousFocus =
      document.activeElement instanceof HTMLElement
        ? document.activeElement
        : null;
    node?.showModal();

    return () => {
      node?.close();
      previousFocus?.focus();
    };
  }, []);

  return (
    <dialog
      ref={dialog}
      className="category-action-dialog"
      aria-labelledby="category-action-title"
      aria-describedby="category-action-description"
      onCancel={(event) => {
        event.preventDefault();
        if (!busy) onCancel();
      }}
      onClick={(event) => {
        if (event.target !== event.currentTarget || busy) return;
        const bounds = event.currentTarget.getBoundingClientRect();
        if (
          event.clientX < bounds.left ||
          event.clientX > bounds.right ||
          event.clientY < bounds.top ||
          event.clientY > bounds.bottom
        ) {
          onCancel();
        }
      }}
    >
      <h2 id="category-action-title">
        {isUsageWarning
          ? "Categoría utilizada"
          : isArchive
            ? "Archivar categoría"
            : "Eliminar categoría"}
      </h2>
      <p id="category-action-description">
        {isUsageWarning
          ? `No se puede eliminar «${category.nombre}» porque es una categoría padre o fue utilizada en al menos un evento. Puedes archivarla para conservar su historial. ¿Deseas archivarla?`
          : isArchive
          ? `¿Archivar «${category.nombre}»? Dejará de estar disponible para nuevos movimientos, pero conservará su historial.`
          : `¿Estás seguro de que deseas eliminar «${category.nombre}»?`}
      </p>
      <CategoriesFooter
        busy={busy}
        isArchive={isArchive}
        onCancel={onCancel}
        onConfirm={onConfirm}
      />
    </dialog>
  );
}

