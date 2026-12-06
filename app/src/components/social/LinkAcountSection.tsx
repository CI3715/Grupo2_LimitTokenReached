import type { Account } from "@/types/accounts"
import type { CategoriaDTO } from "@/types/movements"
import type { GroupSyncView } from "@/types/social";
import { formatSyncTimestamp } from "@/utils/time";
import { Button } from "@/components/global/buttons/Button";

function nombreCategoria(categoria: CategoriaDTO, categorias: CategoriaDTO[]) {
  const padre = categoria.padre_id
    ? categorias.find((item) => item.id === categoria.padre_id)
    : undefined;
  return padre ? `${padre.nombre} › ${categoria.nombre}` : categoria.nombre;
}

interface LinkAccountSectionProps{
    cuentaVinculada: Account | undefined;
    sync: GroupSyncView;
    cuentasElegibles: Account[];
}

export function LinkAccountSection({cuentaVinculada, sync, cuentasElegibles}:LinkAccountSectionProps){
    return (
        <section className="group-account-sync" aria-label="Cuenta y sincronización del grupo">
        <header className="group-account-sync-heading">
          <h3>Vincular cuenta</h3>
          {cuentaVinculada && (
            <div className="group-linked-account">
              <span>Cuenta vinculada</span>
              <strong>{cuentaVinculada.nombre}</strong>
            </div>
          )}
        </header>

        <div className="group-account-sync-controls">
          <select
            value={sync.seleccion}
            disabled={sync.guardando || cuentasElegibles.length === 0}
            onChange={(event) => void sync.vincular(event.target.value)}
          >
            <option value="">Selecciona una cuenta</option>
            {cuentasElegibles.map((cuenta) => (
              <option key={cuenta.id} value={cuenta.id}>
                {cuenta.nombre}
              </option>
            ))}
          </select>
          {cuentaVinculada && (
            <Button
              className="account-primary"
              type="button"
              disabled={sync.sincronizando || sync.estado.sesion_vencida}
              onClick={() => void sync.sincronizar()}
            >
                {sync.sincronizando ? "Sincronizando..." : "Sincronizar"}
            </Button>
          )}
        </div>

        <label className="group-category-select">
          Categoría para nuevos gastos recibidos
          <select
            value={sync.categoriaSeleccionada}
            disabled={
              sync.guardando ||
              sync.cargandoCategorias ||
              sync.categorias.length === 0
            }
            onChange={(event) => void sync.cambiarCategoria(event.target.value)}
          >
            {sync.categorias.map((categoria) => (
              <option key={categoria.id} value={categoria.id}>
                {nombreCategoria(categoria, sync.categorias)}
              </option>
            ))}
          </select>
          <small>
            {sync.cargandoCategorias
              ? "Cargando categorías…"
              : "Se aplicará a las partes que se descarguen desde ahora. Si no eliges otra, se usará “Otros gastos”."}
          </small>
        </label>

        <div className="group-account-sync-status">
          {sync.estado.ultima_sincronizacion && (
            <small>
              Última sincronización:{" "}
              {formatSyncTimestamp(sync.estado.ultima_sincronizacion)}
            </small>
          )}
          {sync.estado.sesion_vencida && (
            <small className="group-sync-error" role="alert">
              Tu sesión venció, inicia sesión de nuevo
            </small>
          )}
          {sync.error && (
            <small className="group-sync-error" role="alert">
              {sync.error}
            </small>
          )}
        </div>
      </section>

    )
}