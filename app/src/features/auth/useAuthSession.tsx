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

import { AdoptarCuentasDefaultDialog } from "@/components/accounts/AdoptarCuentasDefaultDialog";
import { useTauriEvento } from "@/features/tauri/useTauriEvento";
import {
  adoptarCuentasDefault,
  hayCuentasDefaultPendientes,
  cerrarSesion,
  hayDatosHeredadosPendientes,
  listarCuentasDefault,
  obtenerPerfil,
  obtenerPerfilLocal,
  omitirCuentasDefault,
  resolverDatosHeredados,
} from "@/services/autenticacion";
import type { UsuarioDTO } from "@/types/autenticacion";
import type { Account } from "@/types/accounts";

type AuthSessionValue = {
  usuario: UsuarioDTO | null;
  perfilLocalId: string | null;
  cargando: boolean;
  errorPerfil: string;
  esAplicacionTauri: boolean;
  mensajeSesion: string;
  abrirAdopcionCuentasDefault: () => void;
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
  const [mostrarAdopcionDefault, setMostrarAdopcionDefault] = useState(false);
  const [cuentasDefault, setCuentasDefault] = useState<Account[]>([]);
  const [cargandoCuentasDefault, setCargandoCuentasDefault] = useState(false);
  const [ocupadoAdopcionDefault, setOcupadoAdopcionDefault] = useState(false);
  const [errorAdopcionDefault, setErrorAdopcionDefault] = useState("");

  const abrirAdopcionCuentasDefault = useCallback(
    () => {
      setMostrarAdopcionDefault(true);
      setCargandoCuentasDefault(true);
      setErrorAdopcionDefault("");
      setCuentasDefault([]);
    },
    [],
  );
  const cerrarAdopcionCuentasDefault = useCallback(
    () => setMostrarAdopcionDefault(false),
    [],
  );

  useEffect(() => {
    if (!mostrarAdopcionDefault) return;
    let activo = true;
    void listarCuentasDefault()
      .then((cuentas) => {
        if (activo) setCuentasDefault(cuentas);
      })
      .catch((error: unknown) => {
        if (activo) {
          setErrorAdopcionDefault(
            typeof error === "string"
              ? error
              : "No se pudieron cargar las cuentas locales.",
          );
        }
      })
      .finally(() => {
        if (activo) setCargandoCuentasDefault(false);
      });

    return () => {
      activo = false;
    };
  }, [mostrarAdopcionDefault]);

  const adoptarCuentas = useCallback(
    async (cuentaIds: string[]) => {
      setOcupadoAdopcionDefault(true);
      setErrorAdopcionDefault("");
      try {
        await adoptarCuentasDefault(cuentaIds);
        window.dispatchEvent(new Event("accounts-changed"));
        cerrarAdopcionCuentasDefault();
      } catch (error: unknown) {
        setErrorAdopcionDefault(
          typeof error === "string"
            ? error
            : "No se pudieron traer las cuentas seleccionadas.",
        );
      } finally {
        setOcupadoAdopcionDefault(false);
      }
    },
    [cerrarAdopcionCuentasDefault],
  );

  const omitirAdopcionCuentas = useCallback(async () => {
    setOcupadoAdopcionDefault(true);
    setErrorAdopcionDefault("");
    try {
      await omitirCuentasDefault();
      cerrarAdopcionCuentasDefault();
    } catch (error: unknown) {
      setErrorAdopcionDefault(
        typeof error === "string"
          ? error
          : "No se pudo guardar la decisión.",
      );
    } finally {
      setOcupadoAdopcionDefault(false);
    }
  }, [cerrarAdopcionCuentasDefault]);

  const cargarPerfil = useCallback(() => {
    setErrorPerfil("");
    setMensajeSesion("");
    setUsuario(null);
    setMostrarAdopcionDefault(false);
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
        let hayCuentasDefault = false;
        let consultaCuentasExitosa = true;
        let mensajeInformativo = "";
        try {
          hayCuentasDefault = await hayCuentasDefaultPendientes();
        } catch (error: unknown) {
          consultaCuentasExitosa = false;
          mensajeInformativo =
            typeof error === "string"
              ? error
              : "No se pudieron revisar las cuentas locales.";
        }

        const hayHeredados = await hayDatosHeredadosPendientes();
        if (hayHeredados) {
          if (hayCuentasDefault) {
            await resolverDatosHeredados(false);
            mensajeInformativo =
              "Las cuentas anteriores siguen en el perfil local; puedes elegir cuáles traer.";
          } else if (consultaCuentasExitosa) {
            const asignar = window.confirm(
              "Este dispositivo tiene datos creados antes de separar los perfiles. ¿Quieres asociarlos a tu perfil? Si eliges No, permanecerán en el perfil local.",
            );
            await resolverDatosHeredados(asignar);
            if (!asignar) {
              mensajeInformativo =
                "Los datos anteriores permanecen en el perfil local.";
            }
          } else {
            mensajeInformativo =
              "No se pudieron revisar las cuentas locales; los datos anteriores permanecen en el perfil local.";
          }
        }
        setUsuario(perfil);
        if (hayCuentasDefault) abrirAdopcionCuentasDefault();
        if (mensajeInformativo) setMensajeSesion(mensajeInformativo);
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
  }, [abrirAdopcionCuentasDefault]);

  const manejarSesionVencida = useCallback((mensaje: string) => {
    setUsuario(null);
    setMostrarAdopcionDefault(false);
    setErrorPerfil(mensaje);
    setMensajeSesion(mensaje);
    setCargando(false);
  }, []);

  useTauriEvento<string>("sesion-vencida", manejarSesionVencida);

  useEffect(() => {
    void Promise.resolve().then(cargarPerfil);
    window.addEventListener("auth-session-changed", cargarPerfil);
    return () => window.removeEventListener("auth-session-changed", cargarPerfil);
  }, [cargarPerfil]);

  async function salir() {
    try {
      await cerrarSesion();
      setUsuario(null);
      setMostrarAdopcionDefault(false);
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
        abrirAdopcionCuentasDefault,
        cargarPerfil,
        salir,
      }}
    >
      {children}
      {mostrarAdopcionDefault && (
        <AdoptarCuentasDefaultDialog
          cuentas={cuentasDefault}
          cargando={cargandoCuentasDefault}
          ocupado={ocupadoAdopcionDefault}
          error={errorAdopcionDefault}
          onAdoptar={(cuentaIds) => void adoptarCuentas(cuentaIds)}
          onOmitir={() => void omitirAdopcionCuentas()}
          onClose={cerrarAdopcionCuentasDefault}
        />
      )}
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
