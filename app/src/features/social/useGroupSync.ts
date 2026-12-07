"use client";

import { useCallback, useEffect, useState } from "react";

import { useAuthSession } from "@/features/auth/useAuthSession";
import { useTauriEvento } from "@/features/tauri/useTauriEvento";
import type { Account } from "@/types/accounts";
import { listAccounts } from "@/services/listAccounts";
import { listCategories } from "@/services/listCategories";
import type { CategoriaDTO } from "@/types/movements";
import {
  DEFAULT_GROUP_CATEGORY_ID,
  elegirCuentaGrupo,
  elegirCategoriaGrupo,
  obtenerCategoriaGrupo,
  obtenerCuentaGrupo,
  obtenerEstadoSincronizacion,
  sincronizarGrupos,
  type SyncStatus,
} from "@/services/groupSync";

export function useGroupSync(grupoId: string | null, moneda: string) {
  const { usuario, perfilLocalId, cargando: authCargando } = useAuthSession();
  const usuarioId = usuario?.id;
  const [cuentas, setCuentas] = useState<Account[]>([]);
  const [cuentasProfileId, setCuentasProfileId] = useState<string | null>(null);
  const [seleccion, setSeleccion] = useState("");
  const [seleccionProfileId, setSeleccionProfileId] = useState<string | null>(null);
  const [categorias, setCategorias] = useState<CategoriaDTO[]>([]);
  const [categoriasProfileId, setCategoriasProfileId] = useState<string | null>(null);
  const [categoriaSeleccionada, setCategoriaSeleccionada] = useState(
    DEFAULT_GROUP_CATEGORY_ID,
  );
  const [categoriaProfileId, setCategoriaProfileId] = useState<string | null>(null);
  const [categoriaGrupoId, setCategoriaGrupoId] = useState<string | null>(null);
  const [estado, setEstado] = useState<SyncStatus>({
    cursor: 0,
    ultima_sincronizacion: null,
    sesion_vencida: false,
  });
  const [guardando, setGuardando] = useState(false);
  const [sincronizando, setSincronizando] = useState(false);
  const [cargandoCategorias, setCargandoCategorias] = useState(false);
  const [error, setError] = useState("");

  const cargar = useCallback(async () => {
    if (!grupoId || !usuarioId || !perfilLocalId) return;
    setError("");
    setCargandoCategorias(true);
    try {
      const [
        cuentasDisponibles,
        seleccionGuardada,
        categoriaGuardada,
        categoriasDisponibles,
        estadoActual,
      ] = await Promise.all([
        listAccounts(),
        obtenerCuentaGrupo(grupoId),
        obtenerCategoriaGrupo(grupoId),
        listCategories(),
        obtenerEstadoSincronizacion(),
      ]);
      setCuentas(cuentasDisponibles);
      setCuentasProfileId(usuarioId);
      setSeleccion(seleccionGuardada?.cuenta_id ?? "");
      setSeleccionProfileId(usuarioId);
      setCategorias(categoriasDisponibles);
      setCategoriasProfileId(perfilLocalId);
      setCategoriaSeleccionada(
        categoriaGuardada?.categoria_id ?? DEFAULT_GROUP_CATEGORY_ID,
      );
      setCategoriaProfileId(perfilLocalId);
      setCategoriaGrupoId(grupoId);
      setEstado(estadoActual);
    } catch (cause: unknown) {
      console.error("No se pudo cargar la sincronización del grupo.", cause);
      setError(
        typeof cause === "string"
          ? cause
          : "No se pudo cargar la sincronización del grupo.",
      );
    } finally {
      setCargandoCategorias(false);
    }
  }, [grupoId, perfilLocalId, usuarioId]);

  const actualizarEstado = useCallback(async () => {
    try {
      setEstado(await obtenerEstadoSincronizacion());
    } catch (cause: unknown) {
      console.error(
        "No se pudo actualizar el estado de sincronización.",
        cause,
      );
    }
  }, []);

  useTauriEvento<number>("sincronizacion-completada", (cursor) => {
    setEstado((anterior) => ({ ...anterior, cursor }));
    void actualizarEstado();
  });

  useTauriEvento<string>("sesion-vencida", (mensaje) => {
    setEstado((anterior) => ({ ...anterior, sesion_vencida: true }));
    setError(mensaje);
  });

  useEffect(() => {
    if (authCargando) return;
    if (!usuarioId) return;
    void Promise.resolve().then(cargar);
  }, [authCargando, cargar, usuarioId]);

  async function vincular(cuentaId: string) {
    if (!grupoId || !cuentaId || !usuarioId) return false;
    setGuardando(true);
    setError("");
    try {
      await elegirCuentaGrupo(
        { grupo_id: grupoId, cuenta_id: cuentaId, moneda },
        moneda,
      );
      setSeleccion(cuentaId);
      setSeleccionProfileId(usuarioId);
      if (!sincronizando) {
        await sincronizar();
      }
      return true;
    } catch (cause: unknown) {
      console.error("No se pudo vincular la cuenta al grupo.", cause);
      setError(
        typeof cause === "string"
          ? cause
          : "No se pudo vincular la cuenta al grupo.",
      );
      return false;
    } finally {
      setGuardando(false);
    }
  }

  async function cambiarCategoria(categoriaId: string) {
    if (!grupoId || !perfilLocalId || !categoriaId) return false;
    setGuardando(true);
    setError("");
    try {
      await elegirCategoriaGrupo({
        grupo_id: grupoId,
        categoria_id: categoriaId,
      });
      setCategoriaSeleccionada(categoriaId);
      setCategoriaProfileId(perfilLocalId);
      setCategoriaGrupoId(grupoId);
      return true;
    } catch (cause: unknown) {
      console.error("No se pudo guardar la categoría del grupo.", cause);
      setError(
        typeof cause === "string"
          ? cause
          : "No se pudo guardar la categoría del grupo.",
      );
      return false;
    } finally {
      setGuardando(false);
    }
  }

  async function sincronizar() {
    setSincronizando(true);
    setError("");
    try {
      await sincronizarGrupos();
      await cargar();
      return true;
    } catch (cause: unknown) {
      console.error("No se pudo sincronizar los gastos del grupo.", cause);
      setError(
        typeof cause === "string"
          ? cause
          : "No se pudo sincronizar los gastos del grupo.",
      );
      return false;
    } finally {
      setSincronizando(false);
    }
  }

  return {
    cuentas: cuentasProfileId === usuarioId ? cuentas : [],
    seleccion: seleccionProfileId === usuarioId ? seleccion : "",
    categorias:
      categoriasProfileId === perfilLocalId
        ? categorias.filter((categoria) => categoria.tipo === "Gasto" && !categoria.archivada)
        : [],
    categoriaSeleccionada:
      categoriaProfileId === perfilLocalId && categoriaGrupoId === grupoId
        ? categoriaSeleccionada
        : DEFAULT_GROUP_CATEGORY_ID,
    cargandoCategorias,
    estado,
    guardando,
    sincronizando,
    error,
    vincular,
    cambiarCategoria,
    sincronizar,
  };
}
