"use client";

import type { UseFormReturn } from "react-hook-form";

import { FormField, GlobalForm } from "@/components/forms";
import {
  reautenticacionSchema,
  type ReautenticacionFormValues,
} from "@/types/schemas";
import "./auth.css";

type Props = {
  onSubmit: (
    contrasena: string,
    form: UseFormReturn<ReautenticacionFormValues>,
  ) => void | Promise<void>;
};

export function ReautenticacionOnlineForm({ onSubmit }: Props) {
  return (
    <section className="online-reauth-form">
      <h3>Iniciar sesión con el servidor</h3>
      <p>Ingresa tu contraseña.</p>
      <GlobalForm<ReautenticacionFormValues>
        className="form-stack"
        schema={reautenticacionSchema}
        defaultValues={{ contrasena: "" }}
        onSubmit={(values, form) => onSubmit(values.contrasena, form)}
      >
        {(form) => (
          <>
            <FormField<ReautenticacionFormValues>
              name="contrasena"
              label="Contraseña"
            >
              {(props) => (
                <input
                  {...props}
                  type="password"
                  autoComplete="current-password"
                  {...form.register("contrasena")}
                />
              )}
            </FormField>
            <button
              className="account-primary"
              type="submit"
              disabled={form.formState.isSubmitting}
            >
              {form.formState.isSubmitting
                ? "Conectando…"
                : "Conectar y cargar amistades"}
            </button>
          </>
        )}
      </GlobalForm>
    </section>
  );
}
