"use client";

import { useCallback, useEffect, useState } from "react";

import {
  buscarUsuario,
  eliminarAmistad,
  invitarAmistad,
  listarAmistades,
  responderInvitacionAmistad,
} from "@/services/social";
import type {
  InvitacionAmistadDTO,
  ListaAmistadesDTO,
  UsuarioResumenDTO,
} from "@/types/social";

const listaInicial: ListaAmistadesDTO = {
  amigos: [],
  enviadas: [],
  recibidas: [],
};

function mensajeDeError(error: unknown, fallback: string) {
  return typeof error === "string" ? error : fallback;
}

export function useSocial(activo: boolean) {
  const [amistades, setAmistades] = useState<ListaAmistadesDTO>(listaInicial);
  const [usuarioEncontrado, setUsuarioEncontrado] =
    useState<UsuarioResumenDTO | null>(null);
  const [cargando, setCargando] = useState(false);
  const [error, setError] = useState("");
  const [requiereSesionOnline, setRequiereSesionOnline] = useState(false);

  const cargarAmistades = useCallback(async (silenciosa = false) => {
    if (!activo) return;
    if (!silenciosa) setCargando(true);
    try {
      setAmistades(await listarAmistades());
      setError("");
      setRequiereSesionOnline(false);
    } catch (cause: unknown) {
      const requiereAutenticacion =
        cause === "No hay una sesión iniciada." ||
        cause === "Tu sesión venció, inicia sesión de nuevo.";
      setRequiereSesionOnline(requiereAutenticacion);
      if (!requiereAutenticacion) {
        console.error("No se pudieron cargar las amistades.", cause);
      }
      setError(
        requiereAutenticacion
          ? "Inicia sesión con el servidor para cargar tus amistades."
          : mensajeDeError(cause, "No se pudieron cargar las amistades."),
      );
    } finally {
      if (!silenciosa) setCargando(false);
    }
  }, [activo]);

  useEffect(() => {
    if (!activo) return;

    const reintentarCarga = () => {
      void cargarAmistades();
    };
    const actualizarSolicitudes = () => {
      if (document.visibilityState === "visible") {
        void cargarAmistades(true);
      }
    };
    void Promise.resolve().then(reintentarCarga);
    const intervalo = window.setInterval(actualizarSolicitudes, 30_000);
    window.addEventListener("auth-session-changed", reintentarCarga);
    window.addEventListener("online", reintentarCarga);
    window.addEventListener("focus", reintentarCarga);
    return () => {
      window.clearInterval(intervalo);
      window.removeEventListener("auth-session-changed", reintentarCarga);
      window.removeEventListener("online", reintentarCarga);
      window.removeEventListener("focus", reintentarCarga);
    };
  }, [activo, cargarAmistades]);

  async function buscar(nombreUsuario: string) {
    setError("");
    setUsuarioEncontrado(null);
    try {
      const resultado = await buscarUsuario(nombreUsuario.trim());
      setUsuarioEncontrado(resultado);
      return resultado;
    } catch (cause: unknown) {
      const mensaje = mensajeDeError(
        cause,
        "No se encontró el usuario.",
      );
      setError(mensaje);
    }
  }

  async function invitar(nombreUsuario: string) {
    setError("");
    try {
      await invitarAmistad({ usuario: nombreUsuario.trim() });
      await cargarAmistades();
      setUsuarioEncontrado(null);
      return true;
    } catch (cause: unknown) {
      const mensaje = mensajeDeError(
        cause,
        "No se pudo enviar la invitación.",
      );
      setError(mensaje);
      return false;
    }
  }

  async function responder(invitacion: InvitacionAmistadDTO, aceptar: boolean) {
    setError("");
    try {
      await responderInvitacionAmistad(invitacion.id, aceptar);
      await cargarAmistades();
    } catch (cause: unknown) {
      const mensaje = mensajeDeError(
        cause,
        "No se pudo responder la invitación.",
      );
      setError(mensaje);
    }
  }

  async function eliminar(nombreUsuario: string) {
    setError("");
    try {
      await eliminarAmistad(nombreUsuario);
      await cargarAmistades();
    } catch (cause: unknown) {
      const mensaje = mensajeDeError(
        cause,
        "No se pudo eliminar la amistad.",
      );
      setError(mensaje);
    }
  }

  return {
    amistades,
    usuarioEncontrado,
    cargando,
    error,
    requiereSesionOnline,
    buscar,
    invitar,
    responder,
    eliminar,
    recargar: cargarAmistades,
  };
}
