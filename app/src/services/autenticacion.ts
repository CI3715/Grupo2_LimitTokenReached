import { invoke } from "@tauri-apps/api/core";

import type { Account } from "@/types/accounts";
import type {
  IniciarSesionRequest,
  RegistrarUsuarioRequest,
  UsuarioDTO,
} from "@/types/autenticacion";
import type { LoginFormValues } from "@/types/schemas";

export function registrarUsuario(datos: RegistrarUsuarioRequest) {
  return invoke<UsuarioDTO>("registrar_usuario", { ...datos });
}

export function iniciarSesion(datos: IniciarSesionRequest) {
  return invoke<UsuarioDTO>("iniciar_sesion", {
    ...datos,
    persistir_sesion: datos.persistir_sesion,
  });
}

export function iniciarSesionOnline(datos: LoginFormValues) {
  return invoke<UsuarioDTO>("iniciar_sesion_online", { ...datos });
}

export function obtenerPerfil() {
  return invoke<UsuarioDTO>("obtener_perfil");
}

export function obtenerPerfilLocal() {
  return invoke<string | null>("obtener_perfil_local");
}

export function obtenerPersistirSesion() {
  return invoke<boolean>("obtener_persistir_sesion");
}

export function guardarPersistirSesion(persistirSesion: boolean) {
  return invoke<void>("guardar_persistir_sesion", {
    persistir_sesion: persistirSesion,
  });
}

export function listarCuentasDefault() {
  return invoke<Account[]>("listar_cuentas_default");
}

export function adoptarCuentasDefault(cuentaIds: string[]) {
  return invoke<void>("adoptar_cuentas_default", { cuenta_ids: cuentaIds });
}

export function hayCuentasDefaultPendientes() {
  return invoke<boolean>("hay_cuentas_default_pendientes");
}

export function omitirCuentasDefault() {
  return invoke<void>("omitir_cuentas_default");
}

export function hayDatosHeredadosPendientes() {
  return invoke<boolean>("hay_datos_heredados_pendientes");
}

export function resolverDatosHeredados(asignarAlPerfil: boolean) {
  return invoke<void>("resolver_datos_heredados", {
    asignar_al_perfil: asignarAlPerfil,
  });
}

export function cerrarSesion() {
  return invoke<void>("cerrar_sesion");
}
