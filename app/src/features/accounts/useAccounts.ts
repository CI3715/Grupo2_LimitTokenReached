"use client";
 
 import { useCallback, useEffect, useState } from "react";
 import { useAuthSession } from "@/features/auth/useAuthSession";
 import type { Account, CreateAccountInput, Currency } from "@/types/accounts";
 import { createAccount } from "@/services/createAcount";
 import { listCurrencies } from "@/services/listCurrencies";
 import { listAccounts } from "@/services/listAccounts";
 
 export function useAccounts() {
   const { perfilLocalId, cargando: authCargando } = useAuthSession();
   const [accounts, setAccounts] = useState<Account[]>([]);
   const [accountsProfileId, setAccountsProfileId] = useState<string | null>(null);
   const [currencies, setCurrencies] = useState<Currency[]>([]);
   const [announcement, setAnnouncement] = useState("");
 

    // C
    useEffect(() => {
     async function loadCurrencies() {
       try {
         setCurrencies(await listCurrencies());
       } catch (error: unknown) {
         console.error("No se pudo cargar el catálogo de monedas.", error);
         setAnnouncement("No se pudo cargar el catálogo de monedas.");
       }
     }
 
     void loadCurrencies();
    }, []);

    // Carga las cuentas guardadas en la BD
    useEffect(() => {
      if (authCargando) return;
      if (!perfilLocalId) return;

      let cancelado = false;
      async function loadAccounts() {
        try {
          const cuentas = await listAccounts();
          if (!cancelado) {
            setAccounts(cuentas);
            setAccountsProfileId(perfilLocalId);
          }
        } catch (error: unknown) {
          console.error("No se pudieron cargar las cuentas:", error);
          if (!cancelado) setAnnouncement("No se pudieron cargar las cuentas");
        }
      }

      void loadAccounts();
      return () => {
        cancelado = true;
      };
    }, [authCargando, perfilLocalId]);

    async function create(input: CreateAccountInput) {
      const account = await createAccount(input);
 
      setAccounts((current) => [...current, account]);
      setAccountsProfileId(perfilLocalId);
      setAnnouncement(`Cuenta ${account.nombre} creada correctamente.`);
 
      return account;
    }

    const refresh = useCallback(async () => {
      if (!perfilLocalId) return [];
      const nextAccounts = await listAccounts();
      setAccounts(nextAccounts);
      setAccountsProfileId(perfilLocalId);
      return nextAccounts;
    }, [perfilLocalId]);

    useEffect(() => {
      if (authCargando || !perfilLocalId) return;
      const recargarCuentas = () => {
        void refresh().catch((error: unknown) => {
          console.error("No se pudieron actualizar las cuentas.", error);
          setAnnouncement("No se pudieron actualizar las cuentas.");
        });
      };
      window.addEventListener("accounts-changed", recargarCuentas);
      return () => {
        window.removeEventListener("accounts-changed", recargarCuentas);
      };
    }, [authCargando, perfilLocalId, refresh]);
 
    return {
      accounts:
        !authCargando &&
        perfilLocalId &&
        accountsProfileId === perfilLocalId
          ? accounts
          : [],
      currencies,
      announcement,
      create,
      refresh,
    };
  }
