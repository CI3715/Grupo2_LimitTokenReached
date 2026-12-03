"use client";

import { useEffect, useRef, useState } from "react";

import { minorUnits } from "@/types/account-money";
import type { Account } from "@/types/accounts";
import "./adoptar-cuentas-default-dialog.css";

type Props = {
  cuentas: Account[];
  cargando: boolean;
  ocupado: boolean;
  error: string;
  onAdoptar: (cuentaIds: string[]) => void;
  onOmitir: () => void;
  onClose: () => void;
};

export function AdoptarCuentasDefaultDialog({
  cuentas,
  cargando,
  ocupado,
  error,
  onAdoptar,
  onOmitir,
  onClose,
}: Props) {
  const dialog = useRef<HTMLDialogElement>(null);
  const [seleccionadas, setSeleccionadas] = useState<Set<string>>(new Set());

  useEffect(() => {
    const node = dialog.current;
    const previousFocus = document.activeElement as HTMLElement | null;
    const previousOverflow = document.body.style.overflow;
    node?.showModal();
    document.body.style.overflow = "hidden";

    return () => {
      node?.close();
      document.body.style.overflow = previousOverflow;
      previousFocus?.focus();
    };
  }, []);

  function cambiarSeleccion(cuentaId: string) {
    setSeleccionadas((actuales) => {
      const siguientes = new Set(actuales);
      if (siguientes.has(cuentaId)) siguientes.delete(cuentaId);
      else siguientes.add(cuentaId);
      return siguientes;
    });
  }

  return (
    <dialog
      ref={dialog}
      className="adopt-default-dialog"
      aria-labelledby="adopt-default-title"
      aria-busy={cargando || ocupado}
      onCancel={(event) => {
        event.preventDefault();
        if (!ocupado) onClose();
      }}
      onClick={(event) => {
        if (event.target !== event.currentTarget || ocupado) return;
        const bounds = event.currentTarget.getBoundingClientRect();
        if (
          event.clientX < bounds.left ||
          event.clientX > bounds.right ||
          event.clientY < bounds.top ||
          event.clientY > bounds.bottom
        ) {
          onClose();
        }
      }}
    >
      <header className="adopt-default-header">
        <p className="eyebrow">Cuentas de este dispositivo</p>
        <h2 id="adopt-default-title">¿Quieres traer tus cuentas locales?</h2>
        <p>
          Selecciona las cuentas que quieres asociar a tu perfil. Las demás
          permanecerán en el perfil local.
        </p>
      </header>

      <section className="adopt-default-content" aria-live="polite">
        {cargando && <p>Cargando cuentas…</p>}
        {!cargando && !error && cuentas.length === 0 && (
          <p>No hay cuentas locales disponibles para traer.</p>
        )}
        {!cargando && cuentas.length > 0 && (
          <ul className="adopt-default-list">
            {cuentas.map((cuenta) => (
              <li key={cuenta.id}>
                <label htmlFor={`adopt-account-${cuenta.id}`}>
                  <input
                    id={`adopt-account-${cuenta.id}`}
                    type="checkbox"
                    checked={seleccionadas.has(cuenta.id)}
                    disabled={ocupado}
                    onChange={() => cambiarSeleccion(cuenta.id)}
                  />
                  <span className="adopt-default-details">
                    <strong>{cuenta.nombre}</strong>
                    <small>
                      {cuenta.moneda_codigo} {minorUnits(cuenta.saldo).toString()}
                    </small>
                  </span>
                </label>
              </li>
            ))}
          </ul>
        )}
        {error && (
          <p className="adopt-default-error" role="alert">
            {error}
          </p>
        )}
      </section>

      <footer className="adopt-default-actions">
        <button
          type="button"
          className="account-secondary"
          disabled={ocupado}
          onClick={onOmitir}
        >
          Ahora no
        </button>
        <button
          type="button"
          className="account-primary"
          disabled={cargando || ocupado || seleccionadas.size === 0}
          onClick={() => onAdoptar(Array.from(seleccionadas))}
        >
          {ocupado ? "Guardando…" : "Son mías"}
        </button>
      </footer>
    </dialog>
  );
}
