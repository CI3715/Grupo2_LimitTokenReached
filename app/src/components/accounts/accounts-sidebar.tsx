"use client";

import Image from "next/image";
import Link from "next/link";
import { useState } from "react";
import { Moon } from "lucide-react";
import logo from "@/img/logo-rm-bg.png";
import { useTheme } from "@/components/theme/theme-provider";

export function AccountsSidebar({
  active = "accounts",
  sesionActiva = false,
  modoLocal = false,
}: {
  active?:
    | "accounts"
    | "connection"
    | "patrimonio"
    | "informes"
    | "presupuestos"
    | "tasas"
    | "monedas"
    | "auth"
    | "profile"
    | "groups"
    | "backup"
    | "categories";
  sesionActiva?: boolean;
  modoLocal?: boolean;
}) {
  const [open, setOpen] = useState(false);
  const { theme, toggleTheme } = useTheme();

  return (
    <>
      <button
        type="button"
        className={`sidebar-toggle${open ? " is-hidden" : ""}`}
        aria-expanded={open}
        aria-controls="accounts-navigation"
        onClick={() => setOpen((isOpen) => !isOpen)}
      >
        <span aria-hidden="true">☰</span>
        <span className="sr-only">Abrir navegación</span>
      </button>
      {open && (
        <button
          type="button"
          className="sidebar-backdrop"
          aria-label="Cerrar navegación"
          onClick={() => setOpen(false)}
        />
      )}
      <aside
        id="accounts-navigation"
        className={`accounts-sidebar${open ? " is-open" : ""}`}
      >
        <Link href="/" className="accounts-brand" onClick={() => setOpen(false)}>
          <Image
            className="brand-logo"
            src={logo}
            alt=""
            width={40}
            height={40}
            priority
          />
          <span>
            Cuentas Claras<small>finanzas locales</small>
          </span>
        </Link>
        <button
          type="button"
          className="theme-toggle"
          role="switch"
          aria-checked={theme === "dark"}
          aria-label={theme === "dark" ? "Activar modo claro" : "Activar modo oscuro"}
          onClick={toggleTheme}
        >
          <Moon className="theme-toggle-icon" size={20} strokeWidth={2.25} aria-hidden="true" />
          <span className="theme-switch-track" aria-hidden="true">
            <span />
          </span>
        </button>
        {!sesionActiva && modoLocal && (
          <p className="eyebrow">Modo local · último perfil</p>
        )}
        <p className="eyebrow">Principal</p>
        <nav aria-label="Principal">
          <Link
            href="/"
            aria-current={active === "accounts" ? "page" : undefined}
            className={active === "accounts" ? "nav-current" : undefined}
            onClick={() => setOpen(false)}
          >
            <span aria-hidden="true">▦</span> Mis cuentas
          </Link>
          <Link
            href="/patrimonio/"
            aria-current={active === "patrimonio" ? "page" : undefined}
            className={active === "patrimonio" ? "nav-current" : undefined}
            onClick={() => setOpen(false)}
          >
            <span aria-hidden="true">🏛️</span> Patrimonio
          </Link>
          <Link
            href="/informes/evolucion/"
            aria-current={active === "informes" ? "page" : undefined}
            className={active === "informes" ? "nav-current" : undefined}
            onClick={() => setOpen(false)}
          >
            <span aria-hidden="true">▥</span> Evolución mensual
          </Link>
          <Link
            href="/presupuestos/"
            aria-current={active === "presupuestos" ? "page" : undefined}
            className={active === "presupuestos" ? "nav-current" : undefined}
            onClick={() => setOpen(false)}
          >
            <span aria-hidden="true">▤</span> Presupuestos
          </Link>
          <Link
            href="/categorias/"
            aria-current={active === "categories" ? "page" : undefined}
            className={active === "categories" ? "nav-current" : undefined}
            onClick={() => setOpen(false)}
          >
            <span aria-hidden="true">◈</span> Categorías
          </Link>
          <Link
            href="/tasas/"
            aria-current={active === "tasas" ? "page" : undefined}
            className={active === "tasas" ? "nav-current" : undefined}
            onClick={() => setOpen(false)}
          >
            <span aria-hidden="true">↔</span> Tasas
          </Link>
          <Link
            href="/monedas/"
            aria-current={active === "monedas" ? "page" : undefined}
            className={active === "monedas" ? "nav-current" : undefined}
            onClick={() => setOpen(false)}
          >
            <span aria-hidden="true">¤</span> Monedas
          </Link>
          <Link
            href="/grupos/"
            aria-current={active === "groups" ? "page" : undefined}
            className={active === "groups" ? "nav-current" : undefined}
            onClick={() => setOpen(false)}
          >
            <span aria-hidden="true">◎</span> Grupos
          </Link>
        </nav>
        <div className="sidebar-divider" />
        <p className="eyebrow">Sistema</p>
        <nav aria-label="Sistema">
          <Link
            href="/respaldo/"
            aria-current={active === "backup" ? "page" : undefined}
            className={active === "backup" ? "nav-current" : undefined}
            onClick={() => setOpen(false)}
          >
            <span aria-hidden="true">▤</span> Respaldo
          </Link>
          <Link
            href="/conexion/"
            aria-current={active === "connection" ? "page" : undefined}
            className={active === "connection" ? "nav-current" : undefined}
            onClick={() => setOpen(false)}
          >
            <span aria-hidden="true">⌁</span> Conexión
          </Link>
          {sesionActiva ? (
            <Link
              href="/perfil/"
              aria-current={active === "profile" ? "page" : undefined}
              className={active === "profile" ? "nav-current" : undefined}
              onClick={() => setOpen(false)}
            >
              <span aria-hidden="true">◉</span> Mi perfil
            </Link>
          ) : (
            <Link
              href="/login/"
              aria-current={active === "auth" ? "page" : undefined}
              className={active === "auth" ? "nav-current" : undefined}
              onClick={() => setOpen(false)}
            >
              <span aria-hidden="true">◎</span> Iniciar sesión
            </Link>
          )}
        </nav>
      </aside>
    </>
  );
}
