"use client";

import { useState } from "react";

import { AccountsHeader } from "@/components/accounts/accounts-header";
import { AccountsList } from "@/components/accounts/accounts-list";
import { AccountsSidebar } from "@/components/accounts/accounts-sidebar";
import { AccountsSummary } from "@/components/accounts/accounts-summary";
import { NewAccountModal } from "@/components/accounts/new-account-modal";
import { useAccounts } from "@/features/accounts/useAccounts";
import { useAuthSession } from "@/features/auth/useAuthSession";
import { hayCuentasDefaultPendientes } from "@/services/autenticacion";

import "./home/home.css";

export default function HomePage() {
  const { accounts, currencies, create } = useAccounts();
  const {
    usuario,
    perfilLocalId,
    cargando,
    abrirAdopcionCuentasDefault,
  } = useAuthSession();
  const puedeCrearCuenta = Boolean(perfilLocalId) && !cargando;
  const [createOpen, setCreateOpen] = useState(false);
  const [announcement, setAnnouncement] = useState("");

  return (
    <div className="accounts-page">
      <div className="accounts-shell">
        <AccountsSidebar
          sesionActiva={Boolean(usuario)}
          modoLocal={!usuario && Boolean(perfilLocalId)}
        />
        <main className="accounts-workspace">
          <AccountsHeader
            onCreateAccount={() => setCreateOpen(true)}
            onImportDefaultAccounts={abrirAdopcionCuentasDefault}
            mostrarImportacionDefault={Boolean(usuario)}
            disabled={!puedeCrearCuenta}
          />
          {!cargando && !perfilLocalId && (
            <p className="accounts-feedback" role="status">
              Inicia sesión una vez para crear tu perfil local y guardar tus
              cuentas en este dispositivo.
            </p>
          )}
          <span className="sr-only" role="status">
            {announcement}
          </span>
          <AccountsSummary accounts={accounts} currencies={currencies} />
          <AccountsList
            accounts={accounts}
            currencies={currencies}
            onCreateAccount={() => setCreateOpen(true)}
            createDisabled={!puedeCrearCuenta}
          />
          <p className="accounts-footnote">
            Tú tienes el control de tus cuentas.
          </p>
        </main>
      </div>
      {createOpen && (
        <NewAccountModal
          currencies={currencies}
          onClose={() => setCreateOpen(false)}
          onCreate={async (input) => {
            await create(input);
            setCreateOpen(false);
            setAnnouncement(
              `Cuenta ${input.nombre} agregada a la vista previa`,
            );

            if (usuario) {
              try {
                if (await hayCuentasDefaultPendientes()) {
                  abrirAdopcionCuentasDefault();
                }
              } catch (error: unknown) {
                console.error(
                  "No se pudieron revisar las cuentas locales.",
                  error,
                );
                setAnnouncement(
                  "La cuenta se creó, pero no se pudieron revisar las cuentas locales.",
                );
              }
            }
          }}
        />
      )}
    </div>
  );
}