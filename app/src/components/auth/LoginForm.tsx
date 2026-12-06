"use client";

import type { UseFormReturn } from "react-hook-form";
import { Button } from "../global/buttons/Button";
import { GlobalForm, FormField } from "@/components/forms";
import { PersistirSesionCheckbox } from "@/components/auth/PersistirSesionCheckbox";
import { LoginFooter } from "@/components/auth/LoginFooter";
import { loginSchema, type LoginFormValues } from "@/types/schemas";
import "./auth.css";

type LoginFormProps = {
  mensaje: string;
  persistirSesion: boolean;
  cargandoPreferencia: boolean;
  errorPreferencia: string;
  onPersistirSesionChange: (valor: boolean) => void;
  onSubmit: (
    datos: LoginFormValues,
    form: UseFormReturn<LoginFormValues>,
  ) => void | Promise<void>;
};

export function LoginForm({
  mensaje,
  persistirSesion,
  cargandoPreferencia,
  errorPreferencia,
  onPersistirSesionChange,
  onSubmit,
}: LoginFormProps) {
  return (
    <section className="auth-card" aria-labelledby="login-title">
      <p className="breadcrumb">Cuenta</p>
      <h1 id="login-title">Iniciar sesión</h1>
      <p>Identifícate ante el servidor para usar las funciones compartidas.</p>
      <GlobalForm<LoginFormValues>
        className="form-stack"
        schema={loginSchema}
        defaultValues={{ correo: "", contrasena: "" }}
        onSubmit={onSubmit}
      >
        {(form) => (
          <>
            <FormField<LoginFormValues> name="correo" label="Correo">
              {(props) => (
                <input
                  {...props}
                  type="email"
                  autoComplete="email"
                  {...form.register("correo")}
                />
              )}
            </FormField>
            <FormField<LoginFormValues> name="contrasena" label="Contraseña">
              {(props) => (
                <input
                  {...props}
                  type="password"
                  autoComplete="current-password"
                  {...form.register("contrasena")}
                />
              )}
            </FormField>
            <PersistirSesionCheckbox
              id="login-persist-session"
              checked={persistirSesion}
              disabled={cargandoPreferencia}
              error={errorPreferencia}
              onChange={onPersistirSesionChange}
            />
            {mensaje && (
              <p className="form-error" role="alert">
                {mensaje}
              </p>
            )}
            <Button
              className="account-primary"
              type="submit"
              disabled={form.formState.isSubmitting || cargandoPreferencia}
            >
              {form.formState.isSubmitting ? "Conectando…" : "Iniciar sesión"}
            </Button>
          </>
        )}
      </GlobalForm>
      <LoginFooter />
    </section>
  );
}
