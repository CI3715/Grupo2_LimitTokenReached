"use client";

import { useMemo, useState } from "react";
import { CategoryActionDialog } from "@/components/categories/CategoryActionDialog";
import { normalizeName } from "@/types/categories";
import type { CategoriaDTO } from "@/types/movements";
import { Button } from "../global/buttons/Button";

interface CategoryTreeProps {
  categories: CategoriaDTO[];
  busy: boolean;
  onRename: (category: CategoriaDTO, newName: string) => Promise<boolean>;
  onArchive: (category: CategoriaDTO) => Promise<void>;
  onUnarchive: (category: CategoriaDTO) => Promise<void>;
  onDelete: (category: CategoriaDTO) => Promise<void>;
}

export function CategoryTree({
  categories,
  busy,
  onRename,
  onArchive,
  onUnarchive,
  onDelete,
}: CategoryTreeProps) {
  const [showArchived, setShowArchived] = useState(false);
  const [editingId, setEditingId] = useState<string | null>(null);
  const [editingName, setEditingName] = useState("");
  const [pendingDelete, setPendingDelete] = useState<CategoriaDTO | null>(null);
  const [pendingArchive, setPendingArchive] = useState<CategoriaDTO | null>(null);

  const visibleRoots = useMemo(
    () =>
      categories.filter((category) => {
        if (category.padre_id) return false;
        const children = categories.filter(
          (child) => child.padre_id === category.id,
        );
        return (
          showArchived ||
          !category.archivada ||
          children.some((child) => !child.archivada)
        );
      }),
    [categories, showArchived],
  );

  async function handleRename(category: CategoriaDTO) {
    if (busy || !editingName.trim()) return;
    const renamed = await onRename(category, editingName);
    if (renamed) {
      setEditingId(null);
      setEditingName("");
    }
  }

  function handleArchive(category: CategoriaDTO) {
    if (busy) return;
    setPendingArchive(category);
  }

  async function confirmArchive() {
    const category = pendingArchive;
    if (!category || busy) return;
    await onArchive(category);
    setPendingArchive(null);
  }

  function handleDelete(category: CategoriaDTO) {
    if (busy) return;
    const hasChildren = categories.some((item) => item.padre_id === category.id);
    if (hasChildren) return;
    setPendingDelete(category);
  }

  async function confirmDelete() {
    const category = pendingDelete;
    if (!category || busy) return;
    await onDelete(category);
    setPendingDelete(null);
  }

  function hasDuplicate(category: CategoriaDTO) {
    return categories.some(
      (other) =>
        other.id !== category.id &&
        other.tipo === category.tipo &&
        other.padre_id === category.padre_id &&
        normalizeName(other.nombre) === normalizeName(category.nombre),
    );
  }

  function renderCategory(category: CategoriaDTO, depth = 0) {
    const children = categories
      .filter((child) => child.padre_id === category.id)
      .filter((child) => showArchived || !child.archivada);
    if (!showArchived && category.archivada && children.length === 0) return null;

    const duplicate = hasDuplicate(category);
    const hasChildren = categories.some((item) => item.padre_id === category.id);

    return (
      <article
        className={`category-item${category.archivada ? " is-archived" : ""}`}
        key={category.id}
      >
        <div className="category-item-main">
          <div className="category-item-title">
            {depth > 0 && (
              <span className="category-tree-marker" aria-hidden="true">
                ↳
              </span>
            )}
            {editingId === category.id ? (
              <form
                className="category-rename-form"
                onSubmit={(event) => {
                  event.preventDefault();
                  void handleRename(category);
                }}
              >
                <label
                  className="sr-only"
                  htmlFor={`rename-${category.id}`}
                >
                  Nuevo nombre para {category.nombre}
                </label>
                <input
                  id={`rename-${category.id}`}
                  value={editingName}
                  maxLength={80}
                  onChange={(event) => setEditingName(event.target.value)}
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
                  onClick={() => setEditingId(null)}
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
                {duplicate && (
                  <span className="category-duplicate-warning" role="status">
                    Nombre repetido entre categorías hermanas
                  </span>
                )}
              </>
            )}
          </div>
          {editingId !== category.id && (
            <div className="category-item-actions">
              <Button
                type="button"
                className="account-secondary"
                disabled={busy}
                onClick={() => {
                  setEditingId(category.id);
                  setEditingName(category.nombre);
                }}
              >
                Renombrar
              </Button>
              {category.archivada ? (
                <Button
                  type="button"
                  className="account-secondary"
                  disabled={busy}
                  onClick={() => void onUnarchive(category)}
                >
                  Desarchivar
                </Button>
              ) : (
                <Button
                  type="button"
                  className="account-secondary"
                  disabled={busy}
                  onClick={() => handleArchive(category)}
                >
                  Archivar
                </Button>
              )}

              <Button
                type="button"
                className="account-secondary category-delete"
                disabled={busy || hasChildren}
                onClick={() => handleDelete(category)}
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
            {children.map((child) => renderCategory(child, depth + 1))}
          </div>
        )}
      </article>
    );
  }

  const pendingActionCategory = pendingArchive ?? pendingDelete;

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
              onChange={(event) => setShowArchived(event.target.checked)}
            />
            Mostrar archivadas
          </label>
        </header>
        {visibleRoots.map((root) => renderCategory(root))}
        {visibleRoots.length === 0 && (
          <p className="accounts-feedback">
            No hay categorías {showArchived ? "registradas" : "activas"}.
          </p>
        )}
      </section>
      {pendingActionCategory && (
        <CategoryActionDialog
          category={pendingActionCategory}
          action={pendingArchive ? "archive" : "delete"}
          busy={busy}
          onCancel={() => {
            setPendingDelete(null);
            setPendingArchive(null);
          }}
          onConfirm={pendingArchive ? confirmArchive : confirmDelete}
        />
      )}
    </>
  );
}
