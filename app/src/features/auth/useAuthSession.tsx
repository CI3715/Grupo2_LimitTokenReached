"use client";

import { isTauri } from "@tauri-apps/api/core";
import {
  createContext,
  useCallback,
  useContext,
  useEffect,
  useState,
  type ReactNode,
} from "react";

import {
  cerrarSesion,
  hayDatosHeredadosPendientes,
  obtenerPerfil,
  obtenerPerfilLocal,
  resolverDatosHeredados,
} from "@/services/autenticacion";
import type { UsuarioDTO } from "@/types/autenticacion";

type AuthSessionValue = {
  usuario: UsuarioDTO | null;
  perfilLocalId: string | null;
  cargando: boolean;
  errorPerfil: string;
  esAplicacionTauri: boolean;
  mensajeSesion: string;
  cargarPerfil: () => void;
  salir: () => Promise<void>;
};

const AuthSessionContext = createContext<AuthSessionValue | null>(null);

export function AuthSessionProvider({ children }: { children: ReactNode }) {
  const [usuario, setUsuario] = useState<UsuarioDTO | null>(null);
  const [perfilLocalId, setPerfilLocalId] = useState<string | null>(null);
  const [cargando, setCargando] = useState(true);
  const [errorPerfil, setErrorPerfil] = useState("");
  const [esAplicacionTauri, setEsAplicacionTauri] = useState(false);
  const [mensajeSesion, setMensajeSesion] = useState("");

  const cargarPerfil = useCallback(() => {
    setErrorPerfil("");
    setMensajeSesion("");
    setUsuario(null);
    const disponible = isTauri();
    setEsAplicacionTauri(disponible);
    if (!disponible) {
      setUsuario(null);
      setPerfilLocalId(null);
      setCargando(false);
      setErrorPerfil(
        "El perfil solo se puede consultar desde la aplicación de escritorio.",
      );
      return;
    }

    setCargando(true);
    void (async () => {
      let errorPerfilLocal: unknown = null;
      try {
        setPerfilLocalId(await obtenerPerfilLocal());
      } catch (error: unknown) {
        errorPerfilLocal = error;
        setPerfilLocalId(null);
      }

      try {
        const perfil = await obtenerPerfil();
        setPerfilLocalId(await obtenerPerfilLocal());
        const hayHeredados = await hayDatosHeredadosPendientes();
        if (hayHeredados) {
          const asignar = window.confirm(
            "Este dispositivo tiene cuentas y categorías creadas antes de separar los datos por usuario. ¿Quieres asociarlas a tu perfil? Si eliges No, permanecerán separadas.",
          );
          await resolverDatosHeredados(asignar);
          if (!asignar) {
            setMensajeSesion(
              "Los datos anteriores permanecen separados y no se mostrarán en este perfil.",
            );
          }
        }
        setUsuario(perfil);
      } catch (error: unknown) {
        const mensaje =
          errorPerfilLocal !== null
            ? "No se pudo cargar el perfil local de este dispositivo."
            : typeof error === "string"
              ? error
              : "No se pudo consultar la sesión.";
        setUsuario(null);
        setErrorPerfil(mensaje);
        setMensajeSesion(
          mensaje.includes("Tu sesión venció")
            ? "Tu sesión venció, inicia sesión de nuevo."
            : "",
        );
      } finally {
        setCargando(false);
      }
    })();
  }, []);

  useEffect(() => {
    void Promise.resolve().then(cargarPerfil);
    window.addEventListener("auth-session-changed", cargarPerfil);
    return () => window.removeEventListener("auth-session-changed", cargarPerfil);
  }, [cargarPerfil]);

  async function salir() {
    try {
      await cerrarSesion();
      setUsuario(null);
      setErrorPerfil("");
      setMensajeSesion(
        perfilLocalId
          ? "Sesión cerrada. Tus cuentas siguen disponibles en modo local."
          : "",
      );
    } catch {
      const mensaje = "No se pudo cerrar la sesión en este dispositivo.";
      setUsuario(null);
      setErrorPerfil(mensaje);
      setMensajeSesion(mensaje);
    }
  }

  return (
    <AuthSessionContext.Provider
      value={{
        usuario,
        perfilLocalId,
        cargando,
        errorPerfil,
        esAplicacionTauri,
        mensajeSesion,
        cargarPerfil,
        salir,
      }}
    >
      {children}
    </AuthSessionContext.Provider>
  );
}

export function useAuthSession() {
  const contexto = useContext(AuthSessionContext);
  if (!contexto) {
    throw new Error("useAuthSession debe usarse dentro de AuthSessionProvider.");
  }
  return contexto;
}
