"use client";

import { useCallback, useEffect, useMemo, useRef, useState } from "react";
import { AccountsSidebar } from "@/components/accounts/accounts-sidebar";
import { useAuthSession } from "@/features/auth/useAuthSession";
import { archiveCategory, deleteCategory, renameCategory } from "@/services/manageCategories";
import { createCategory } from "@/services/createCategory";
import { listCategoriesIncludingArchived } from "@/services/listCategories";
import type {
  ArchivarCategoriaRequest,
  CrearCategoriaRequest,
  EliminarCategoriaRequest,
  RenombrarCategoriaRequest,
} from "@/types/categories";
import type { CategoriaDTO, TipoCategoriaDTO } from "@/types/movements";
import "./categorias.css";

function normalizeName(name: string) {
  return name.trim().normalize("NFD").replace(/[\u0300-\u036f]/g, "").toLocaleLowerCase();
}

function errorText(error: unknown) {
  if (typeof error === "string") return error;
  if (error instanceof Error) return error.message;
  if (error && typeof error === "object" && "mensaje" in error && typeof error.mensaje === "string") {
    return error.mensaje;
  }
  return "Ocurrió un error inesperado.";
}

function CategoryActionDialog({
  category,
  action,
  busy,
  onCancel,
  onConfirm,
}: {
  category: CategoriaDTO;
  action: "archive" | "delete";
  busy: boolean;
  onCancel: () => void;
  onConfirm: () => Promise<void>;
}) {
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
      <footer>
        <button
          type="button"
          className="account-secondary"
          disabled={busy}
          onClick={onCancel}
        >
          Cancelar
        </button>
        <button
          type="button"
          className="category-action-confirm"
          disabled={busy}
          onClick={() => void onConfirm()}
        >
          {busy
            ? isArchive
              ? "Archivando…"
              : "Eliminando…"
            : isArchive
              ? "Archivar"
              : "Eliminar"}
        </button>
      </footer>
    </dialog>
  );
}

export default function CategoriesPage() {
  const { usuario, perfilLocalId, cargando: authCargando } = useAuthSession();
  const [categories, setCategories] = useState<CategoriaDTO[]>([]);
  const [loadedProfile, setLoadedProfile] = useState<string | null>(null);
  const [loading, setLoading] = useState(true);
  const [busy, setBusy] = useState(false);
  const [showArchived, setShowArchived] = useState(false);
  const [name, setName] = useState("");
  const [type, setType] = useState<TipoCategoriaDTO>("Gasto");
  const [parentId, setParentId] = useState("");
  const [editingId, setEditingId] = useState<string | null>(null);
  const [editingName, setEditingName] = useState("");
  const [error, setError] = useState("");
  const [notice, setNotice] = useState("");
  const [pendingDelete, setPendingDelete] = useState<CategoriaDTO | null>(null);
  const [pendingArchive, setPendingArchive] = useState<CategoriaDTO | null>(null);

  const load = useCallback(async () => {
    if (!perfilLocalId) return;
    setLoading(true);
    setError("");
    try {
      const result = await listCategoriesIncludingArchived();
      setCategories(result);
      setLoadedProfile(perfilLocalId);
    } catch (caught: unknown) {
      console.error("No se pudieron cargar las categorías.", caught);
      setCategories([]);
      setLoadedProfile(perfilLocalId);
      setError("No se pudieron cargar las categorías: " + errorText(caught));
    } finally {
      setLoading(false);
    }
  }, [perfilLocalId]);

  useEffect(() => {
    if (authCargando || !perfilLocalId) return;
    const request = window.setTimeout(() => void load(), 0);
    return () => window.clearTimeout(request);
  }, [authCargando, load, perfilLocalId]);

  const activeParents = useMemo(
    () => categories.filter((category) => !category.padre_id && !category.archivada && category.tipo === type),
    [categories, type],
  );
  const visibleRoots = useMemo(() => {
    return categories.filter((category) => {
      if (category.padre_id) return false;
      const children = categories.filter((child) => child.padre_id === category.id);
      return showArchived || !category.archivada || children.some((child) => !child.archivada);
    });
  }, [categories, showArchived]);
  const dataIsCurrent = Boolean(perfilLocalId && loadedProfile === perfilLocalId);

  async function handleCreate(event: React.FormEvent<HTMLFormElement>) {
    event.preventDefault();
    if (busy || !name.trim()) return;
    setBusy(true);
    setError("");
    setNotice("");
    try {
      const request: CrearCategoriaRequest = {
        nombre: name.trim(),
        tipo: type,
        padre_id: parentId || null,
      };
      await createCategory(request);
      setName("");
      setParentId("");
      setNotice("Categoría creada correctamente.");
      await load();
    } catch (caught: unknown) {
      console.error("No se pudo crear la categoría.", caught);
      setError("No se pudo crear la categoría: " + errorText(caught));
    } finally {
      setBusy(false);
    }
  }

  async function handleRename(category: CategoriaDTO) {
    if (busy || !editingName.trim()) return;
    setBusy(true);
    setError("");
    setNotice("");
    try {
      const request: RenombrarCategoriaRequest = {
        categoria_id: category.id,
        nuevo_nombre: editingName.trim(),
      };
      await renameCategory(request);
      setEditingId(null);
      setNotice("Nombre actualizado.");
      await load();
    } catch (caught: unknown) {
      console.error("No se pudo renombrar la categoría.", caught);
      setError("No se pudo renombrar la categoría: " + errorText(caught));
    } finally {
      setBusy(false);
    }
  }

  function handleArchive(category: CategoriaDTO) {
    if (busy) return;
    setPendingArchive(category);
  }

  async function confirmArchive() {
    const category = pendingArchive;
    if (!category || busy) return;

    setBusy(true);
    setError("");
    setNotice("");
    try {
      const request: ArchivarCategoriaRequest = { categoria_id: category.id };
      await archiveCategory(request);
      setPendingArchive(null);
      setNotice(`«${category.nombre}» fue archivada.`);
      await load();
    } catch (caught: unknown) {
      console.error("No se pudo archivar la categoría.", caught);
      setPendingArchive(null);
      setError("No se pudo archivar la categoría: " + errorText(caught));
    } finally {
      setBusy(false);
    }
  }

  function handleDelete(category: CategoriaDTO) {
    if (busy) return;
    const children = categories.filter((item) => item.padre_id === category.id);
    if (children.length > 0) return;

    setPendingDelete(category);
  }

  async function confirmDelete() {
    const category = pendingDelete;
    if (!category || busy) return;

    setBusy(true);
    setError("");
    setNotice("");
    try {
      const request: EliminarCategoriaRequest = { categoria_id: category.id };
      await deleteCategory(request);
      setPendingDelete(null);
      setNotice(`«${category.nombre}» fue eliminada.`);
      await load();
    } catch (caught: unknown) {
      console.error("No se pudo eliminar la categoría.", caught);
      setPendingDelete(null);
      setError(`No se pudo eliminar «${category.nombre}». Si tiene movimientos o historial asociado, archívala en su lugar. ${errorText(caught)}`);
    } finally {
      setBusy(false);
    }
  }

  function hasDuplicate(category: CategoriaDTO) {
    return categories.some((other) =>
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
      <article className={`category-item${category.archivada ? " is-archived" : ""}`} key={category.id}>
        <div className="category-item-main">
          <div className="category-item-title">
            {depth > 0 && <span className="category-tree-marker" aria-hidden="true">↳</span>}
            {editingId === category.id ? (
              <form
                className="category-rename-form"
                onSubmit={(event) => {
                  event.preventDefault();
                  void handleRename(category);
                }}
              >
                <label className="sr-only" htmlFor={`rename-${category.id}`}>Nuevo nombre para {category.nombre}</label>
                <input id={`rename-${category.id}`} value={editingName} maxLength={80} onChange={(event) => setEditingName(event.target.value)} />
                <button className="account-primary" type="submit" disabled={busy || !editingName.trim()}>Guardar</button>
                <button className="account-secondary" type="button" disabled={busy} onClick={() => setEditingId(null)}>Cancelar</button>
              </form>
            ) : (
              <>
                <h3>{category.nombre}</h3>
                <span className="category-type">{category.tipo}</span>
                {category.archivada && <span className="category-archived-label">Archivada</span>}
                {duplicate && <span className="category-duplicate-warning" role="status">Nombre repetido entre categorías hermanas</span>}
              </>
            )}
          </div>
          {editingId !== category.id && (
            <div className="category-item-actions">
              <button
                type="button"
                className="account-secondary"
                disabled={busy}
                onClick={() => {
                  setEditingId(category.id);
                  setEditingName(category.nombre);
                }}
              >
                Renombrar
              </button>
              {!category.archivada && (
                <button type="button" className="account-secondary" disabled={busy} onClick={() => void handleArchive(category)}>
                  Archivar
                </button>
              )}
              <button
                type="button"
                className="account-secondary category-delete"
                disabled={busy || hasChildren}
                title={hasChildren ? "Elimina primero sus subcategorías." : "Eliminar físicamente"}
                onClick={() => void handleDelete(category)}
              >
                Eliminar
              </button>
            </div>
          )}
        </div>
        {children.length > 0 && <div className="category-children">{children.map((child) => renderCategory(child, depth + 1))}</div>}
      </article>
    );
  }

  const pendingActionCategory = pendingArchive ?? pendingDelete;

  return (
    <div className="accounts-page categories-page">
      <div className="accounts-shell">
        <AccountsSidebar
          active="categories"
          sesionActiva={Boolean(usuario)}
          modoLocal={!usuario && Boolean(perfilLocalId)}
        />
        <main className="accounts-workspace">
          <header className="accounts-header categories-header">
            <div>
              <p className="breadcrumb">Inicio <span>/</span> Categorías</p>
              <h1>Categorías</h1>
              <p>Organiza ingresos y gastos en categorías y subcategorías de hasta dos niveles.</p>
            </div>
            <button type="button" className="account-secondary" onClick={() => void load()} disabled={loading || busy}>
              Actualizar
            </button>
          </header>

          {notice && <p className="categories-notice" role="status">{notice}</p>}
          {error && <p className="categories-error" role="alert">{error}</p>}
          {(authCargando || loading || (perfilLocalId && !dataIsCurrent)) && <p className="accounts-feedback">Cargando categorías locales…</p>}
          {!authCargando && !perfilLocalId && <p className="accounts-feedback" role="status">No hay un perfil local activo para gestionar categorías.</p>}

          {!loading && dataIsCurrent && (
            <>
              <form className="category-create-form" onSubmit={(event) => void handleCreate(event)}>
                <h2>Crear categoría</h2>
                <label>
                  Nombre
                  <input value={name} onChange={(event) => setName(event.target.value)} maxLength={80} required placeholder="Ej. Transporte" />
                </label>
                <label>
                  Tipo
                  <select value={type} onChange={(event) => { setType(event.target.value as TipoCategoriaDTO); setParentId(""); }}>
                    <option value="Gasto">Gasto</option>
                    <option value="Ingreso">Ingreso</option>
                  </select>
                </label>
                <label>
                  Categoría padre (opcional)
                  <select value={parentId} onChange={(event) => setParentId(event.target.value)}>
                    <option value="">Sin categoría padre</option>
                    {activeParents.map((parent) => <option key={parent.id} value={parent.id}>{parent.nombre}</option>)}
                  </select>
                </label>
                <button className="account-primary" type="submit" disabled={busy || !name.trim()}>
                  {busy ? "Guardando…" : parentId ? "Crear subcategoría" : "Crear categoría"}
                </button>
                {parentId && <small>Las subcategorías no pueden tener categorías hijas.</small>}
              </form>

              <section className="category-list" aria-labelledby="category-list-title">
                <header className="category-list-header">
                  <div>
                    <h2 id="category-list-title">Categorías existentes</h2>
                    <p>Archivar conserva la información histórica; eliminar requiere que no haya historial asociado.</p>
                  </div>
                  <label className="show-archived-toggle">
                    <input type="checkbox" checked={showArchived} onChange={(event) => setShowArchived(event.target.checked)} />
                    Mostrar archivadas
                  </label>
                </header>
                {visibleRoots.map((root) => renderCategory(root))}
                {visibleRoots.length === 0 && <p className="accounts-feedback">No hay categorías {showArchived ? "registradas" : "activas"}.</p>}
              </section>
            </>
          )}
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
        </main>
      </div>
    </div>
  );
}
