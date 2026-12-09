import { invoke } from "@tauri-apps/api/core";

export type AccountOpeningBalance = {
  cuenta_id: string;
  saldo_inicial: string;
};

export async function getAccountOpeningBalance(
  accountId: string,
): Promise<AccountOpeningBalance> {
  return invoke<AccountOpeningBalance>("obtener_saldo_inicial_cuenta", {
    cuentaId: accountId,
  });
}
