"use client";
import { Button } from "@/components/global/buttons/Button";
import { AccountsSidebar } from "@/components/accounts/accounts-sidebar";
import { CategoryCreateForm } from "@/components/categories/CategoryCreateForm";
import { CategoryTree } from "@/components/categories/CategoryTree";
import { useAuthSession } from "@/features/auth/useAuthSession";
import { useCategoryManagement } from "@/features/categories/useCategoryManagement";
import { useCategoryTree } from "@/features/categories/useCategoryTree";
import "./categorias.css";

export default function CategoriesPage() {
  const { usuario, perfilLocalId, cargando: authCargando } = useAuthSession();
  const management = useCategoryManagement(perfilLocalId, authCargando);
  const tree = useCategoryTree({
    categories: management.categories,
    busy: management.busy,
    onRename: management.rename,
    onArchive: management.archive,
    onUnarchive: management.unarchive,
    onDelete: management.remove,
  });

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
              <p className="breadcrumb">
                Inicio <span>/</span> Categorías
              </p>
              <h1>Categorías</h1>
              <p>
                Organiza ingresos y gastos en categorías y subcategorías de
                hasta dos niveles.
              </p>
            </div>
            <Button
              type="button"
              className="account-secondary"
              onClick={() => void management.load()}
              disabled={management.loading || management.busy}
            >
              Actualizar
            </Button>
          </header>

          {management.notice && (
            <p className="categories-notice" role="status">
              {management.notice}
            </p>
          )}
          {management.error && (
            <p className="categories-error" role="alert">
              {management.error}
            </p>
          )}
          {(authCargando ||
            management.loading ||
            (perfilLocalId && !management.dataIsCurrent)) && (
            <p className="accounts-feedback">
              Cargando categorías locales…
            </p>
          )}
          {!authCargando && !perfilLocalId && (
            <p className="accounts-feedback" role="status">
              No hay un perfil local activo para gestionar categorías.
            </p>
          )}

          {!management.loading && management.dataIsCurrent && (
            <>
              <CategoryCreateForm
                categories={management.categories}
                busy={management.busy}
                onCreate={management.create}
              />
              <CategoryTree
                visibleRoots={tree.visibleRoots}
                busy={management.busy}
                showArchived={tree.showArchived}
                duplicateIds={tree.duplicateIds}
                categoryIdsWithChildren={tree.categoryIdsWithChildren}
                editingId={tree.editingId}
                editingName={tree.editingName}
                pendingAction={tree.pendingAction}
                onShowArchivedChange={tree.setShowArchived}
                onChangeName={tree.setEditingName}
                onStartRename={tree.startRename}
                onCancelRename={tree.cancelRename}
                onSubmitRename={tree.submitRename}
                onArchive={tree.requestArchive}
                onUnarchive={tree.unarchive}
                onDelete={tree.requestDelete}
                onCancelPendingAction={tree.cancelPendingAction}
                onConfirmPendingAction={tree.confirmPendingAction}
              />
            </>
          )}
        </main>
      </div>
    </div>
  );
}
