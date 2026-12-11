# Evidencias de participación

**Estudiante:** Carlos Eduardo Bisogno Bautista (GitHub: `BISONGO B. CARLOS E.`)

**Carnet:** 22-10041

**Identidades en Git:** `<carlosbisognob@gmail.com>` · `BISONGO B. CARLOS E. <126696114+CarlosEdBis@users.noreply.github.com>`

## Resumen cuantitativo del historial

La auditoría del historial de Git del repositorio hasta la revisión `cbd6f40` en `main` registra los siguientes aportes:

- **En la rama `main`:** **102 commits** en donde **63 commits propios de cambios (no merge)**, **26 merges de sincronización de ramas** y **13 merges de PR**.
- **En todas las ramas (`--all`):** **107 commits** en total (`68` commits propios de cambios, `26` merges de sincronización de ramas y `13` merges de PR). Los 5 commits no presentes directamente en `main` corresponden a trabajo histórico o previo a refactorizaciones en ramas específicas (`feature/pantalla-patrimonio`, `refactor/new-ui` y un commit local pendiente de subida en `fix/usar-android`), detallados explícitamente en su sección.

> **Nota sobre atribución:** Un commit de merge en GitHub integra cambios de una rama completa y puede contener aportes de otros integrantes; en este documento se distinguen los commits de autoría individual de los merges de integración.

---

## Entrega 1 — Inicialización del proyecto, arquitectura de capas y conexión (`/ping`)

Inicialicé la aplicación frontend con Next.js, TypeScript y exportación estática para integrarla con Tauri 2 (`app/src-tauri/`). Definí la organización por capas en `app/src` (`app`, `features`, `components`, `services`, `types`) y configuré reglas de ESLint (`eslint-plugin-boundaries` y `no-restricted-imports` en `app/eslint.config.mjs`) para impedir que las páginas accedan directamente a `services`. Implementé los tipos iniciales de conexión, los primeros componentes visuales de `/ping`, el hook `usePing`, el servicio `pingService`, la reducción de `globals.css` y la resolución de conflictos iniciales del frontend.

**Evidencia:**

- **Commits:**
  - [`33957ab`](https://github.com/CI3715/Grupo2_LimitTokenReached/commit/33957ab) — Crear proyecto con Next.js, agregar Tauri y output configurado (`app/next.config.ts`, `app/src-tauri/*`, `app/AGENTS.md`, `app/README.md`).
  - [`146e63d`](https://github.com/CI3715/Grupo2_LimitTokenReached/commit/146e63d) — Creación de capas en `app/src` y restricción de llamadas a servicios con ESLint (`app/eslint.config.mjs`).
  - [`7e364e6`](https://github.com/CI3715/Grupo2_LimitTokenReached/commit/7e364e6) — Integración de `creacion_dir_app_nextjs`.
  - [`d258e7a`](https://github.com/CI3715/Grupo2_LimitTokenReached/commit/d258e7a) — Agregar `ping.ts` con tipos para TypeScript (`app/src/types/ping.ts`).
  - [`9f61a1b`](https://github.com/CI3715/Grupo2_LimitTokenReached/commit/9f61a1b) — Creación de componentes (`ConnectionButton.tsx`, `InfoCard.tsx`, `LatencyBadge.tsx`, `StatusIndicator.tsx`), `usePing.ts` y `pingService.ts`.
  - [`1c855f2`](https://github.com/CI3715/Grupo2_LimitTokenReached/commit/1c855f2) — Reducción de `globals.css`.
  - [`918c25f`](https://github.com/CI3715/Grupo2_LimitTokenReached/commit/918c25f) — Resolución de merge entre `main` y `feature/componentes-nextjs`.
  - [`dd831ff`](https://github.com/CI3715/Grupo2_LimitTokenReached/commit/dd831ff) — Corrección de `ruff` en `servidor/tests/test_arranque.py`.
- **Pull Requests:** [PR #20](https://github.com/CI3715/Grupo2_LimitTokenReached/pull/20) (mergeado en [`f0340c3`](https://github.com/CI3715/Grupo2_LimitTokenReached/commit/f0340c3)), [PR #25](https://github.com/CI3715/Grupo2_LimitTokenReached/pull/25) (mergeado en [`c5b0e4a`](https://github.com/CI3715/Grupo2_LimitTokenReached/commit/c5b0e4a)).

---

## Entrega 2 — Conexión Tauri–Frontend y gestión de cuentas

Conecté el frontend de cuentas con los comandos locales de Tauri, eliminando datos estáticos de prueba para leer las monedas y cuentas reales desde SQLite, y habilitando la visualización de mensajes de error provenientes del backend al crear cuentas. También integré PRs de casos de uso y eventos del equipo.

**Evidencia:**

- **Commits:**
  - [`73defed`](https://github.com/CI3715/Grupo2_LimitTokenReached/commit/73defed) — Agregar llamadas a Tauri en `app/src/services/` (`createAcount.ts`, `listAccounts.ts`, `listCurrencies.ts`), adaptación de `useAccounts.ts` y `new-account-modal.tsx`, y limpieza de componentes viejos.
  - [`840139e`](https://github.com/CI3715/Grupo2_LimitTokenReached/commit/840139e) — Carga de listado de monedas desde el backend y muestra de error de BD en la creación de cuentas.
  - [`2526b50`](https://github.com/CI3715/Grupo2_LimitTokenReached/commit/2526b50) — Obtención dinámica del tipo de moneda en `useAccounts.ts` y `new-account-modal.tsx`.
- **Pull Requests:** [PR #34](https://github.com/CI3715/Grupo2_LimitTokenReached/pull/34) (`0c6537d`), [PR #39](https://github.com/CI3715/Grupo2_LimitTokenReached/pull/39) (mergeado en [`5ac69ac`](https://github.com/CI3715/Grupo2_LimitTokenReached/commit/5ac69ac)); además de los merges de integración [PR #32](https://github.com/CI3715/Grupo2_LimitTokenReached/pull/32) (`cfca631`) y [PR #33](https://github.com/CI3715/Grupo2_LimitTokenReached/pull/33) (`0764fee`).

---

## Entrega 3 — Vista detallada de cuentas, movimientos, correcciones y categorías

Desarrollé la vista detallada de cuentas (`app/src/app/account/page.tsx`, `account-detail.tsx`), el listado y registro de movimientos conectados al backend (`useAccountMovements.ts`, `register-movement.ts`, `listMovements.ts`), la funcionalidad completa para corregir movimientos (`correct-movement.ts`, `correctMovement.ts`), y la gestión de categorías desde SQLite (`useMovementCategories.ts`, `createCategory.ts`, `listCategories.ts`). Además, rediseñé la barra lateral (`accounts-sidebar.tsx`), ajusté el comportamiento responsive, implementé el control de decimales según moneda en `account-money.ts`, normalicé la captura de errores en formularios y corregí un detalle en el caso de uso `corregir_movimiento.rs`.

**Evidencia:**

- **Commits:**
  - [`4bd5269`](https://github.com/CI3715/Grupo2_LimitTokenReached/commit/4bd5269), [`1f353df`](https://github.com/CI3715/Grupo2_LimitTokenReached/commit/1f353df), [`4e5c1d2`](https://github.com/CI3715/Grupo2_LimitTokenReached/commit/4e5c1d2) — Vista detallada de cuentas, llamadas a backend y ajustes del formulario de movimientos.
  - [`0996950`](https://github.com/CI3715/Grupo2_LimitTokenReached/commit/0996950) — Botón, lógica y servicio para corregir movimientos (`correct-movement.ts`, `correctMovement.ts`).
  - [`3b57f0c`](https://github.com/CI3715/Grupo2_LimitTokenReached/commit/3b57f0c) — Obtención y creación de categorías desde la base de datos.
  - [`acb1b9b`](https://github.com/CI3715/Grupo2_LimitTokenReached/commit/acb1b9b), [`ca3f25d`](https://github.com/CI3715/Grupo2_LimitTokenReached/commit/ca3f25d), [`5195f7d`](https://github.com/CI3715/Grupo2_LimitTokenReached/commit/5195f7d), [`a79ebb6`](https://github.com/CI3715/Grupo2_LimitTokenReached/commit/a79ebb6) — Rediseño de barra lateral, responsive y control de decimales por moneda.
  - [`0801bf3`](https://github.com/CI3715/Grupo2_LimitTokenReached/commit/0801bf3), [`87e3eb4`](https://github.com/CI3715/Grupo2_LimitTokenReached/commit/87e3eb4), [`cde8470`](https://github.com/CI3715/Grupo2_LimitTokenReached/commit/cde8470), [`9631fa0`](https://github.com/CI3715/Grupo2_LimitTokenReached/commit/9631fa0) — Normalización de captura de errores, validación numérica, desplazamiento horizontal y corrección en `app/crates/aplicacion/src/casos_uso/corregir_movimiento.rs`.
- **Pull Requests:** [PR #50](https://github.com/CI3715/Grupo2_LimitTokenReached/pull/50) (`cff7879`), [PR #52](https://github.com/CI3715/Grupo2_LimitTokenReached/pull/52) (`1a360f9`), [PR #54](https://github.com/CI3715/Grupo2_LimitTokenReached/pull/54) (`d234b1b`), [PR #57](https://github.com/CI3715/Grupo2_LimitTokenReached/pull/57) (`b3088d0`), [PR #58](https://github.com/CI3715/Grupo2_LimitTokenReached/pull/58) (`1ea2098`), y merge de integración de [PR #48](https://github.com/CI3715/Grupo2_LimitTokenReached/pull/48) (`90be02f`).

---

## Entrega 4 — Patrimonio multimoneda, tasas y ajustes visuales

Implementé la página de consulta de patrimonio (`app/src/app/patrimonio/page.tsx`), los servicios de patrimonio y cambio de moneda base (`consultarPatrimonio.ts`, `changeBaseCurrency.ts`, `types/patrimonio.ts`) y ajustes en los casos de uso y contratos Rust (`consultar_patrimonio.rs`, `cambiar_moneda_base.rs`, `registrar_tasa.rs`, `crear_categoria.rs`, `preferencias.rs`, `categorias.rs`, `005_tasas_cambio.sql`), además de mejoras de estilo y desplazamiento en monedas, patrimonio y tasas.

**Evidencia:**

- **Commits:**
  - [`0a99be6`](https://github.com/CI3715/Grupo2_LimitTokenReached/commit/0a99be6) _(rama `origin/feature/pantalla-patrimonio`)_ — Página de patrimonio, llamadas al backend y correcciones en Rust para consulta de patrimonio. Integrado posteriormente mediante el flujo de [PR #65](https://github.com/CI3715/Grupo2_LimitTokenReached/pull/65).
  - [`667e72e`](https://github.com/CI3715/Grupo2_LimitTokenReached/commit/667e72e) — Arreglos estéticos y de scroll en `accounts.css`, `monedas/page.tsx`, `patrimonio/page.tsx`, `tasas/page.tsx` y `RegistrarTasaForm.tsx`.
- **Pull Requests:** [PR #65](https://github.com/CI3715/Grupo2_LimitTokenReached/pull/65) (`09df58a`, integración de patrimonio, monedas y tasas), [PR #67](https://github.com/CI3715/Grupo2_LimitTokenReached/pull/67) (`4ecab23`).

---

## Entregas 5 y 6 — Formularios globales (`react-hook-form` + `zod`), modularización CSS y módulo social

Reestructuré los formularios de la aplicación bajo un componente global (`GlobalForm.tsx`, `FormField.tsx`, `FormSelect.tsx`, `FormError.tsx`) con `react-hook-form` y sub-esquemas `zod` centralizados en `app/src/types/schemas/` (`accounts.ts`, `auth.ts`, `categories.ts`, `currencies.ts`, `fields.ts`, `movements.ts`, `rates.ts`) y normalización de errores del backend (`app/src/types/validation/`). Modularicé la hoja de estilos principal `accounts.css` en archivos CSS dedicados por vista/componente. En el módulo social, actualicé `perfil/page.tsx`, `LoginForm.tsx`, `RegisterForm.tsx` y la barra lateral para gestionar amistades, búsqueda exacta de usuarios, envío/respuesta de invitaciones y notificaciones (`useSocial.ts`, `services/social.ts`, `types/social.ts`), además de corregir estilos en grupos y catálogo de monedas y ajustar `movements.test.mjs`.

**Evidencia:**

- **Commits:**
  - [`3f5bd49`](https://github.com/CI3715/Grupo2_LimitTokenReached/commit/3f5bd49), [`3f936b1`](https://github.com/CI3715/Grupo2_LimitTokenReached/commit/3f936b1), [`035989d`](https://github.com/CI3715/Grupo2_LimitTokenReached/commit/035989d), [`18c1c0f`](https://github.com/CI3715/Grupo2_LimitTokenReached/commit/18c1c0f) — Reestructuración global de formularios con `react-hook-form` + `zod`, `CreateCategoryForm.tsx`, `CorrectionMovementForm.tsx` y mejoras de consistencia en UI.
  - [`cb2717c`](https://github.com/CI3715/Grupo2_LimitTokenReached/commit/cb2717c), [`1745982`](https://github.com/CI3715/Grupo2_LimitTokenReached/commit/1745982), [`ff47ab7`](https://github.com/CI3715/Grupo2_LimitTokenReached/commit/ff47ab7), [`5907c52`](https://github.com/CI3715/Grupo2_LimitTokenReached/commit/5907c52) — Modularización CSS por página, actualización de perfil/login, sección de amigos y notificaciones de amistad/grupos, y arreglo de estilos de tasas.
  - [`4d36926`](https://github.com/CI3715/Grupo2_LimitTokenReached/commit/4d36926), [`f56c63a`](https://github.com/CI3715/Grupo2_LimitTokenReached/commit/f56c63a), [`cae2b28`](https://github.com/CI3715/Grupo2_LimitTokenReached/commit/cae2b28), [`96b09c2`](https://github.com/CI3715/Grupo2_LimitTokenReached/commit/96b09c2) — Integración de `useSocial.ts`, `services/social.ts`, `types/social.ts` y corrección de `app/scripts/movements.test.mjs`.
  - [`e70eb0e`](https://github.com/CI3715/Grupo2_LimitTokenReached/commit/e70eb0e) — Correcciones de UI en inicio de sesión de grupos (`GroupsWorkspace.tsx`, `grupos.css`) y estilos del catálogo de monedas (`monedas/page.tsx`, `monedas.css`).
- **Pull Requests:** [PR #75](https://github.com/CI3715/Grupo2_LimitTokenReached/pull/75) (`5725d0e`), [PR #77](https://github.com/CI3715/Grupo2_LimitTokenReached/pull/77) (`6bd893c`), [PR #85](https://github.com/CI3715/Grupo2_LimitTokenReached/pull/85) (`c606c34`), [PR #92](https://github.com/CI3715/Grupo2_LimitTokenReached/pull/92) (`7ba285b`).

---

## Entrega 7 — Sincronización de grupos y manejo de sesión expirada

Participé en la estabilización e integración del flujo de sincronización grupal: tras revertir una integración conflictiva anterior, eliminé archivos obsoletos, implementé el botón de sincronización y la selección de cuenta vinculada al grupo (`useGroupSync.ts`, `services/groupSync.ts`, `GroupDetail.tsx`), actualicé la suite `app/scripts/group-sync.test.mjs`, corregí el manejo de sesión expirada en Rust (`app/src-tauri/src/comandos/autenticacion.rs`), bloqueé la corrección manual de movimientos provenientes de grupos (`account-detail.tsx`, `types/movements.ts`) y corregí la vista de creación de gastos grupales (`GroupForms.tsx`, `useGroups.ts`).

**Evidencia:**

- **Commits:**
  - [`612cb91`](https://github.com/CI3715/Grupo2_LimitTokenReached/commit/612cb91) — Reversión del merge conflictivo de PR #111.
  - [`0384d8e`](https://github.com/CI3715/Grupo2_LimitTokenReached/commit/0384d8e), [`1daa6a5`](https://github.com/CI3715/Grupo2_LimitTokenReached/commit/1daa6a5), [`0cb2685`](https://github.com/CI3715/Grupo2_LimitTokenReached/commit/0cb2685), [`635fe0e`](https://github.com/CI3715/Grupo2_LimitTokenReached/commit/635fe0e) — Botón de sincronización, selección de cuenta vinculada, limpieza de componentes eliminados, corrección de sesión expirada en `autenticacion.rs` y actualización de `group-sync.test.mjs`.
  - [`9c896fa`](https://github.com/CI3715/Grupo2_LimitTokenReached/commit/9c896fa) — Impedir la corrección de gastos generados por grupo.
  - [`54955c4`](https://github.com/CI3715/Grupo2_LimitTokenReached/commit/54955c4) — Corrección de vista en creación de gastos grupales.
- **Pull Requests:** [PR #112](https://github.com/CI3715/Grupo2_LimitTokenReached/pull/112) (`ed825ec`), [PR #113](https://github.com/CI3715/Grupo2_LimitTokenReached/pull/113) (`470f71d`), [PR #114](https://github.com/CI3715/Grupo2_LimitTokenReached/pull/114) (`e4f899b`), [PR #130](https://github.com/CI3715/Grupo2_LimitTokenReached/pull/130) (`a732ddc`).

---

## Entrega 8 — Interfaz de respaldo cifrado y sincronización local

Construí la página de respaldo y sincronización de cuentas locales (`app/src/app/respaldo/page.tsx`, `respaldo.css`, `BackupWorkspace.tsx`), su hook (`useBackup.ts`), servicios (`services/backup.ts`), tipos (`types/backup.ts`) y esquema de validación (`types/schemas/backup.ts`), incorporando la selección de carpeta destino y nombre de archivo predeterminado para exportación y sincronización entre dispositivos.

**Evidencia:**

- **Commits:**
  - [`fbd431e`](https://github.com/CI3715/Grupo2_LimitTokenReached/commit/fbd431e) — Página de respaldo y sincronización de cuentas locales (`respaldo/page.tsx`, `BackupWorkspace.tsx`, `useBackup.ts`, `services/backup.ts`, `types/schemas/backup.ts`).
  - [`de08bc9`](https://github.com/CI3715/Grupo2_LimitTokenReached/commit/de08bc9) — Selección de carpeta y nombre predeterminado de archivo.
  - [`52c1966`](https://github.com/CI3715/Grupo2_LimitTokenReached/commit/52c1966) — Correcciones en formulario y servicio de sincronización.
- **Pull Requests:** [PR #130](https://github.com/CI3715/Grupo2_LimitTokenReached/pull/130) (`a732ddc`).

---

## Entregas 9 y 10 — Modo oscuro global, refactorización modular, diálogos nativos y soporte Android

Durante la fase final realicé correcciones integrales de estilo y modo oscuro (`app/src/app/theme.css`) en todas las vistas de la aplicación, ajusté notificaciones en categorías y tasas, componeticé las páginas de tasas y respaldo separando su lógica de negocio en hooks y secciones, integré `@tauri-apps/plugin-dialog` para la selección nativa de rutas de respaldo, y configuré Tauri/Next.js para habilitar el funcionamiento en Android.

**Evidencia:**

- **Commits en `main`:**
  - [`0560e8d`](https://github.com/CI3715/Grupo2_LimitTokenReached/commit/0560e8d), [`ce152da`](https://github.com/CI3715/Grupo2_LimitTokenReached/commit/ce152da), [`206f118`](https://github.com/CI3715/Grupo2_LimitTokenReached/commit/206f118), [`5bb0529`](https://github.com/CI3715/Grupo2_LimitTokenReached/commit/5bb0529), [`29e3430`](https://github.com/CI3715/Grupo2_LimitTokenReached/commit/29e3430), [`b184fd0`](https://github.com/CI3715/Grupo2_LimitTokenReached/commit/b184fd0), [`be3cf0b`](https://github.com/CI3715/Grupo2_LimitTokenReached/commit/be3cf0b), [`8b11a4a`](https://github.com/CI3715/Grupo2_LimitTokenReached/commit/8b11a4a), [`68476cd`](https://github.com/CI3715/Grupo2_LimitTokenReached/commit/68476cd), [`cdd2d0a`](https://github.com/CI3715/Grupo2_LimitTokenReached/commit/cdd2d0a) — Modo oscuro global (`theme.css`), correcciones en cuentas, patrimonio, presupuestos, categorías, tasas, monedas, grupos, respaldo, conexión y perfil, más notificaciones de eliminar/archivar en categorías y tasas.
  - [`82f5beb`](https://github.com/CI3715/Grupo2_LimitTokenReached/commit/82f5beb), [`a10e5fe`](https://github.com/CI3715/Grupo2_LimitTokenReached/commit/a10e5fe) — Componetización y reestructuración de tasas (`TasasHeader.tsx`, `TasasListar.tsx`, `TasasPar.tsx`, `TasasTabla.tsx`, `TasaDeleteDialog.tsx`, `useTasas.ts`, `useTasasList.ts`, `tasas.constants.ts`).
  - [`5281a4f`](https://github.com/CI3715/Grupo2_LimitTokenReached/commit/5281a4f), [`3c63bb9`](https://github.com/CI3715/Grupo2_LimitTokenReached/commit/3c63bb9), [`a2eea8d`](https://github.com/CI3715/Grupo2_LimitTokenReached/commit/a2eea8d) — Refactorización de respaldo (`BackupExportSection.tsx`, `BackupImportSection.tsx`, `BackupSyncSection.tsx`, `useBackupWorkspace.ts`, `backup.constants.ts`), integración de `@tauri-apps/plugin-dialog` y capacidades en `app/src-tauri/capabilities/default.json`.
  - [`05077aa`](https://github.com/CI3715/Grupo2_LimitTokenReached/commit/05077aa) — Configuración de Android y proxy WebSocket HMR en `app/src/app/layout.tsx`, `app/src-tauri/tauri.conf.json`, `app/Cargo.toml` y `app/package.json`.
- **Pull Requests:** [PR #151](https://github.com/CI3715/Grupo2_LimitTokenReached/pull/151) (`5548bab`), [PR #168](https://github.com/CI3715/Grupo2_LimitTokenReached/pull/168) (`c580c25`), [PR #169](https://github.com/CI3715/Grupo2_LimitTokenReached/pull/169) (`4ffd5e1`), [PR #179](https://github.com/CI3715/Grupo2_LimitTokenReached/pull/179) (`3408c02`).
- **Commits en ramas no integradas directamente a `main`:**
  - [`df00319`](https://github.com/CI3715/Grupo2_LimitTokenReached/commit/df00319), [`b8e1f6f`](https://github.com/CI3715/Grupo2_LimitTokenReached/commit/b8e1f6f), [`0e5a196`](https://github.com/CI3715/Grupo2_LimitTokenReached/commit/0e5a196) _(rama remota `origin/refactor/new-ui`)_ — Reestructuración visual de barra lateral, página de cuentas y logotipo.
  - `2d3b916` _(commit local en rama `fix/usar-android`, pendiente de push)_ — Ajustes de interfaz móvil (`mobile-accounts-chrome.tsx`, `home.css`) en la página de cuentas.
