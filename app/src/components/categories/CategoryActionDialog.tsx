import {CategoriesFooter} from "@/components/categories/CategoriesFooter";
import {CategoryActionDialogProps} from "@/interfaces/categories/categories";
import { useEffect, useRef} from "react";

export function CategoryActionDialog({
  category,
  action,
  busy,
  onCancel,
  onConfirm,
}: CategoryActionDialogProps) {
  const dialog = useRef<HTMLDialogElement>(null);
  const isArchive = action === "archive";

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
        {isArchive ? "Archivar categoría" : "Eliminar categoría"}
      </h2>
      <p id="category-action-description">
        {isArchive
          ? `¿Archivar «${category.nombre}»? Dejará de estar disponible para nuevos movimientos, pero conservará su historial.`
          : `¿Eliminar físicamente «${category.nombre}»? Solo se permite si no tiene movimientos ni historial asociado.`}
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

