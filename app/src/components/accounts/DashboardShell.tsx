"use client";

import type { ReactNode, ComponentProps } from "react";
import { AccountsSidebar } from "@/components/accounts/accounts-sidebar";

type DashboardShellProps = {
  children: ReactNode;
  after?: ReactNode;
  pageClassName?: string;
  workspaceClassName?: string;
  active: NonNullable<ComponentProps<typeof AccountsSidebar>["active"]>;
  sesionActiva?: boolean;
  modoLocal?: boolean;
};

export function DashboardShell({
  children,
  after,
  pageClassName,
  workspaceClassName,
  active,
  sesionActiva,
  modoLocal,
}: DashboardShellProps) {
  return (
    <div
      className={
        pageClassName
          ? `accounts-page ${pageClassName}`
          : "accounts-page"
      }
    >
      <div className="accounts-shell">
        <AccountsSidebar
          active={active}
          sesionActiva={sesionActiva}
          modoLocal={modoLocal}
        />
        <main
          className={
            workspaceClassName
              ? `accounts-workspace ${workspaceClassName}`
              : "accounts-workspace"
          }
        >
          {children}
        </main>
      </div>
      {after}
    </div>
  );
}
