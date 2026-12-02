"use client";

import { useCallback, useEffect, useState } from "react";

import {
  guardarPersistirSesion,
  obtenerPersistirSesion,
} from "@/services/autenticacion";

export function usePersistirSesion() {
  const [persistirSesion, setPersistirSesion] = useState(false);
  const [cargandoPreferencia, setCargandoPreferencia] = useState(true);
  const [guardandoPreferencia, setGuardandoPreferencia] = useState(false);
  const [errorPreferencia, setErrorPreferencia] = useState("");

  useEffect(() => {
    let activo = true;
    void obtenerPersistirSesion()
      .then((valor) => {
        if (activo) setPersistirSesion(valor);
      })
      .catch((error: unknown) => {
        if (activo) {
          setErrorPreferencia(
            typeof error === "string"
              ? error
              : "No se pudo consultar la preferencia de sesión.",
          );
        }
      })
      .finally(() => {
        if (activo) setCargandoPreferencia(false);
      });

    return () => {
      activo = false;
    };
  }, []);

  const cambiarPersistirSesion = useCallback(
    async (valor: boolean) => {
      const anterior = persistirSesion;
      setPersistirSesion(valor);
      setErrorPreferencia("");
      setGuardandoPreferencia(true);
      try {
        await guardarPersistirSesion(valor);
      } catch (error: unknown) {
        setPersistirSesion(anterior);
        setErrorPreferencia(
          typeof error === "string"
            ? error
            : "No se pudo guardar la preferencia de sesión.",
        );
      } finally {
        setGuardandoPreferencia(false);
      }
    },
    [persistirSesion],
  );

  return {
    persistirSesion,
    cargandoPreferencia,
    guardandoPreferencia,
    errorPreferencia,
    cambiarPersistirSesion,
  };
}
