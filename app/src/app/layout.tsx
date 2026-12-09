import type { Metadata } from "next";

import type { ReactNode } from "react";
import { AuthSessionProvider } from "@/features/auth/useAuthSession";
import { StartupScreen } from "@/components/startup/StartupScreen";
import Script from "next/script";
import { ThemeProvider, themeBootstrapScript } from "@/components/theme/theme-provider";

import "./globals.css";

export const metadata: Metadata = {
  title: "Cuentas Claras",

  description:
    "Tus cuentas personales, organizadas por moneda en tu dispositivo.",
};

type RootLayoutProps = {
  children: ReactNode;
};

const tauriHmrWebSocketScript = `
  (() => {
    if (window.location.hostname !== "tauri.localhost") return;
    const devHost = ${JSON.stringify(process.env.TAURI_DEV_HOST || "10.0.2.2")};
    const NativeWebSocket = window.WebSocket;
    window.WebSocket = new Proxy(NativeWebSocket, {
      construct(target, args, newTarget) {
        const url = String(args[0]);
        if (url.startsWith("ws://tauri.localhost/")) {
          args[0] = url.replace(
            "ws://tauri.localhost",
            "ws://" + devHost + ":3000",
          );
        }
        return Reflect.construct(target, args, newTarget);
      },
    });
  })();
`;

export default function RootLayout({ children }: RootLayoutProps) {
  return (
    <html lang="es" suppressHydrationWarning>
      <body>
        {process.env.NODE_ENV === "development" && (
          <Script
            id="tauri-dev-hmr-websocket"
            strategy="beforeInteractive"
            dangerouslySetInnerHTML={{ __html: tauriHmrWebSocketScript }}
          />
        )}
        <Script
          id="theme-bootstrap"
          strategy="beforeInteractive"
          dangerouslySetInnerHTML={{ __html: themeBootstrapScript }}
        />
        <ThemeProvider>
          <AuthSessionProvider>
            {children}
            <StartupScreen />
          </AuthSessionProvider>
        </ThemeProvider>
      </body>
    </html>
  );
}
