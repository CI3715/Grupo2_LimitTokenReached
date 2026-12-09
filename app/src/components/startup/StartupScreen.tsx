"use client";

import Image from "next/image";
import { useEffect, useState, useSyncExternalStore } from "react";
import { isTauri } from "@tauri-apps/api/core";

import logo from "@/img/logo-rm-bg.png";

import "./startup-screen.css";

function subscribeToStartup() {
  return () => {};
}

export function StartupScreen() {
  const [startupComplete, setStartupComplete] = useState(false);
  const isNativeApp = useSyncExternalStore(
    subscribeToStartup,
    isTauri,
    () => true,
  );

  useEffect(() => {
    if (!isTauri()) {
      return;
    }

    let activa = true;
    void import("@tauri-apps/api/core")
      .then(({ invoke }) => invoke("finalizar_inicio"))
      .then(() => {
        if (activa) setStartupComplete(true);
      })
      .catch((error: unknown) => {
        console.error("No se pudo completar el inicio de Cuentas Claras.", error);
      });

    return () => {
      activa = false;
    };
  }, []);

  if (!isNativeApp || startupComplete) return null;

  return (
    <div
      className="startup-screen"
      role="status"
      aria-live="polite"
      style={{
        position: "fixed",
        zIndex: 10000,
        inset: 0,
        display: "flex",
        flexDirection: "column",
        alignItems: "center",
        justifyContent: "center",
        background: "#f3f8f7",
        color: "#174b4a",
      }}
    >
      <Image
        className="startup-screen__logo"
        src={logo}
        alt=""
        priority
        unoptimized
      />
      <h1 className="startup-screen__title">Cuentas Claras</h1>
      <p className="startup-screen__message">Preparando tu espacio</p>
      <div
        className="startup-screen__progress"
        role="progressbar"
        aria-label="Cargando aplicación"
        aria-valuemin={0}
        aria-valuemax={100}
        aria-valuetext="Cargando"
      >
        <span className="startup-screen__progress-bar" />
      </div>
    </div>
  );
}
