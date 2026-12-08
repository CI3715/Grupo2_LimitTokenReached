"use client";

import type { Dispatch, SetStateAction } from "react";
import type { Account } from "@/types/accounts";

export function ReportFilters({
  from,
  setFrom,
  to,
  setTo,
  accountId,
  setAccountId,
  accounts,
}: {
  from: string;
  setFrom: Dispatch<SetStateAction<string>>;
  to: string;
  setTo: Dispatch<SetStateAction<string>>;
  accountId: string;
  setAccountId: Dispatch<SetStateAction<string>>;
  accounts: Account[];
}) {
  return (
    <div className="report-filters">
      <label>
        Desde
        <input
          type="date"
          value={from}
          max={to || undefined}
          onChange={(event) => setFrom(event.target.value)}
        />
      </label>
      <label>
        Hasta
        <input
          type="date"
          value={to}
          min={from || undefined}
          onChange={(event) => setTo(event.target.value)}
        />
      </label>
      <label>
        Cuenta
        <select value={accountId} onChange={(event) => setAccountId(event.target.value)}>
          <option value="">Todas las cuentas</option>
          {accounts.map((account) => (
            <option key={account.id} value={account.id}>{account.nombre}</option>
          ))}
        </select>
      </label>
    </div>
  );
}
