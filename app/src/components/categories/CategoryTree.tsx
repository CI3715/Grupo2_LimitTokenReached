"use client";

import { CategoryActionDialog } from "@/components/categories/CategoryActionDialog";
import {
  CategoryTreeItem,
  type CategoryTreeNode,
} from "@/components/categories/CategoryTreeItem";
import type { CategoriaDTO } from "@/types/movements";

interface CategoryTreeProps {
  busy: boolean;
  showArchived: boolean;
  visibleRoots: CategoryTreeNode[];
  duplicateIds: ReadonlySet<string>;
  categoryIdsWithChildren: ReadonlySet<string>;
  editingId: string | null;
  editingName: string;
  pendingAction: { category: CategoriaDTO; action: "archive" | "delete" } | null;
  onShowArchivedChange: (showArchived: boolean) => void;
  onChangeName: (name: string) => void;
  onStartRename: (category: CategoriaDTO) => void;
  onCancelRename: () => void;
  onSubmitRename: (category: CategoriaDTO) => void;
  onArchive: (category: CategoriaDTO) => void;
  onUnarchive: (category: CategoriaDTO) => void;
  onDelete: (category: CategoriaDTO) => void;
  onCancelPendingAction: () => void;
  onConfirmPendingAction: () => Promise<void>;
}

export function CategoryTree({
  busy,
  showArchived,
  visibleRoots,
  duplicateIds,
  categoryIdsWithChildren,
  editingId,
  editingName,
  pendingAction,
  onShowArchivedChange,
  onChangeName,
  onStartRename,
  onCancelRename,
  onSubmitRename,
  onArchive,
  onUnarchive,
  onDelete,
  onCancelPendingAction,
  onConfirmPendingAction,
}: CategoryTreeProps) {
  return (
    <>
      <section className="category-list" aria-labelledby="category-list-title">
        <header className="category-list-header">
          <div>
            <h2 id="category-list-title">Categorías existentes</h2>
            <p>
              Archivar conserva la información histórica; eliminar requiere que
              no haya historial asociado.
            </p>
          </div>
          <label className="show-archived-toggle">
            <input
              type="checkbox"
              checked={showArchived}
              onChange={(event) => onShowArchivedChange(event.target.checked)}
            />
            Mostrar archivadas
          </label>
        </header>
        {visibleRoots.map((node) => (
          <CategoryTreeItem
            key={node.category.id}
            node={node}
            depth={0}
            busy={busy}
            editingId={editingId}
            editingName={editingName}
            duplicateIds={duplicateIds}
            categoryIdsWithChildren={categoryIdsWithChildren}
            onChangeName={onChangeName}
            onStartRename={onStartRename}
            onCancelRename={onCancelRename}
            onSubmitRename={onSubmitRename}
            onArchive={onArchive}
            onUnarchive={onUnarchive}
            onDelete={onDelete}
          />
        ))}
        {visibleRoots.length === 0 && (
          <p className="accounts-feedback">
            No hay categorías {showArchived ? "registradas" : "activas"}.
          </p>
        )}
      </section>
      {pendingAction && (
        <CategoryActionDialog
          category={pendingAction.category}
          action={pendingAction.action}
          busy={busy}
          onCancel={onCancelPendingAction}
          onConfirm={onConfirmPendingAction}
        />
      )}
    </>
  );
}
