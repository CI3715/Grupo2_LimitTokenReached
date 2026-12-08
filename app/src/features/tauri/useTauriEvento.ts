"use client";

import { isTauri } from "@tauri-apps/api/core";
import { listen, type UnlistenFn } from "@tauri-apps/api/event";
import { useEffect, useRef } from "react";

/**
 * Suscribe un componente a un evento emitido por el backend de Tauri.
 *
 * Fuera de Tauri (por ejemplo, al abrir la app en el navegador) no se
 * registra ningún listener, de modo que el hook puede usarse sin guardas
 * adicionales.
 */
export function useTauriEvento<T>(
  evento: string,
  manejar: (payload: T) => void,
) {
  const manejarRef = useRef(manejar);

  useEffect(() => {
    manejarRef.current = manejar;
  }, [manejar]);

  useEffect(() => {
    if (!isTauri()) return;

    let activo = true;
    let desuscribir: UnlistenFn | undefined;

    void listen<T>(evento, (event) => manejarRef.current(event.payload))
      .then((unlisten) => {
        if (activo) {
          desuscribir = unlisten;
        } else {
          unlisten();
        }
      })
      .catch((error: unknown) => {
        console.error(`No se pudo escuchar el evento "${evento}".`, error);
      });

    return () => {
      activo = false;
      desuscribir?.();
    };
  }, [evento]);
}
