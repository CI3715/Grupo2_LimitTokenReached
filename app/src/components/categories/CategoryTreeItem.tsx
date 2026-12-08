"use client";

import type { CategoriaDTO } from "@/types/movements";
import { Button } from "../global/buttons/Button";

export interface CategoryTreeNode {
  category: CategoriaDTO;
  children: CategoryTreeNode[];
}

interface CategoryTreeItemProps {
  node: CategoryTreeNode;
  depth: number;
  busy: boolean;
  editingId: string | null;
  editingName: string;
  duplicateIds: ReadonlySet<string>;
  categoryIdsWithChildren: ReadonlySet<string>;
  onChangeName: (name: string) => void;
  onStartRename: (category: CategoriaDTO) => void;
  onCancelRename: () => void;
  onSubmitRename: (category: CategoriaDTO) => void;
  onArchive: (category: CategoriaDTO) => void;
  onUnarchive: (category: CategoriaDTO) => void;
  onDelete: (category: CategoriaDTO) => void;
}

export function CategoryTreeItem({
  node,
  depth,
  busy,
  editingId,
  editingName,
  duplicateIds,
  categoryIdsWithChildren,
  onChangeName,
  onStartRename,
  onCancelRename,
  onSubmitRename,
  onArchive,
  onUnarchive,
  onDelete,
}: CategoryTreeItemProps) {
  const { category, children } = node;
  const isEditing = editingId === category.id;
  const hasChildren = categoryIdsWithChildren.has(category.id);

  return (
    <article
      className={`category-item${category.archivada ? " is-archived" : ""}`}
    >
      <div className="category-item-main">
        <div className="category-item-title">
          {depth > 0 && (
            <span className="category-tree-marker" aria-hidden="true">
              ↳
            </span>
          )}
          {isEditing ? (
            <form
              className="category-rename-form"
              onSubmit={(event) => {
                event.preventDefault();
                onSubmitRename(category);
              }}
            >
              <label className="sr-only" htmlFor={`rename-${category.id}`}>
                Nuevo nombre para {category.nombre}
              </label>
              <input
                id={`rename-${category.id}`}
                value={editingName}
                maxLength={80}
                onChange={(event) => onChangeName(event.target.value)}
              />
              <Button
                disabled={busy || !editingName.trim()}
                type="submit"
                className="account-primary"
              >
                Guardar
              </Button>
              <Button
                className="account-secondary"
                type="button"
                disabled={busy}
                onClick={onCancelRename}
              >
                Cancelar
              </Button>
            </form>
          ) : (
            <>
              <h3>{category.nombre}</h3>
              <span className="category-type">{category.tipo}</span>
              {category.archivada && (
                <span className="category-archived-label">Archivada</span>
              )}
              {duplicateIds.has(category.id) && (
                <span className="category-duplicate-warning" role="status">
                  Nombre repetido entre categorías hermanas
                </span>
              )}
            </>
          )}
        </div>
        {!isEditing && (
          <div className="category-item-actions">
            <Button
              type="button"
              className="account-secondary"
              disabled={busy}
              onClick={() => onStartRename(category)}
            >
              Renombrar
            </Button>
            {category.archivada ? (
              <Button
                type="button"
                className="account-secondary"
                disabled={busy}
                onClick={() => onUnarchive(category)}
              >
                Desarchivar
              </Button>
            ) : (
              <Button
                type="button"
                className="account-secondary"
                disabled={busy}
                onClick={() => onArchive(category)}
              >
                Archivar
              </Button>
            )}

            <Button
              type="button"
              className="account-secondary category-delete"
              disabled={busy || hasChildren}
              onClick={() => onDelete(category)}
              title={
                hasChildren
                  ? "Elimina primero sus subcategorías."
                  : "Eliminar físicamente"
              }
            >
              Eliminar
            </Button>
          </div>
        )}
      </div>
      {children.length > 0 && (
        <div className="category-children">
          {children.map((child) => (
            <CategoryTreeItem
              key={child.category.id}
              node={child}
              depth={depth + 1}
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
        </div>
      )}
    </article>
  );
}
