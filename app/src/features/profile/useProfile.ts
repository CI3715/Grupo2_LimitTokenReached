"use client";

import { useLogin } from "@/features/auth/useLogin";
import { usePersistirSesion } from "@/features/auth/usePersistirSesion";
import { useAuthSession } from "@/features/auth/useAuthSession";
import { reautenticarOnlineDesdeFormulario } from "@/features/auth/reautenticarOnline";
import { useSocial } from "@/features/social/useSocial";
import type { ReautenticacionFormValues } from "@/types/schemas";
import type { UseFormReturn } from "react-hook-form";

export function useProfile() {
  const { usuario, cargando, salir } = useAuthSession();
  const social = useSocial(Boolean(usuario));
  const preferenciasSesion = usePersistirSesion();
  const { mensaje: mensajeLogin, enviar: enviarLogin } = useLogin(
    preferenciasSesion.persistirSesion,
  );

  function reautenticarOnline(
    contrasena: string,
    form: UseFormReturn<ReautenticacionFormValues>,
  ) {
    if (!usuario) return;
    return reautenticarOnlineDesdeFormulario(
      usuario.correo,
      contrasena,
      form,
      social.recargar,
    );
  }

  return {
    usuario,
    cargando,
    salir,
    amistades: social.amistades,
    usuarioEncontrado: social.usuarioEncontrado,
    cargandoAmistades: social.cargando,
    errorSocial: social.error,
    requiereSesionOnline: social.requiereSesionOnline,
    recargarAmistades: social.recargar,
    buscar: social.buscar,
    invitar: social.invitar,
    responder: social.responder,
    eliminar: social.eliminar,
    ...preferenciasSesion,
    mensajeLogin,
    enviarLogin,
    reautenticarOnline,
  };
}
