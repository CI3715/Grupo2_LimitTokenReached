# Evidencias de participación

**Estudiante:** Víctor Farías (GitHub: `VimFarias`)

**Carnet:** [COMPLETAR CARNET]

**Identidades en Git:** `Victor Farias <140566364+VimFarias@users.noreply.github.com>` · 
                        `VimFarias <140566364+VimFarias@users.noreply.github.com>`

## Resumen cuantitativo del historial

La auditoría del historial de Git del repositorio hasta la revisión `a844a29` en `main` registra los siguientes aportes:

- **En la rama `main`:** **189 commits** en donde **142 commits propios de cambios (no merge)**, **47 merges** (integración de Pull Requests y sincronización de ramas) y **42 Pull Requests** creados.
- **En todas las ramas remotas (`--remotes=origin`):** **195 commits** en total (`146` commits propios de cambios y `49` merges). Los 6 commits adicionales presentes en ramas remotas fuera de `main` corresponden al trabajo en curso o pendiente de integración en ramas específicas (`origin/fix/eliminar-categoria`, `origin/refactor/puertos-IO-reloj` y `origin/feat/mostrar-categoria-frontend`), detallados en sus respectivas secciones.

> **Nota sobre atribución:** Un commit de merge en GitHub integra cambios de una rama completa y puede contener aportes de otros integrantes; en este documento se distinguen los commits de autoría individual de los merges de integración y los Pull Requests asociados.

> **Nota sobre atribución:** Un commit de merge en GitHub integra cambios de una rama completa y puede contener aportes de otros integrantes; en este documento se distinguen los commits de autoría individual de los merges de integración y los Pull Requests asociados.

---

## Entrega 1 — Inicialización del workspace Rust, entorno Tauri 2 y conexión (`/ping`)

Inicialicé la estructura de *crates* de la arquitectura hexagonal en Rust (`dominio`, `aplicacion`, `infraestructura`, `contrato`) y configuré el entorno ejecutable nativo con **Tauri 2** en `app/src-tauri/`, vinculando el *workspace* de Rust con la exportación estática de Next.js. Implementé el puerto `Reloj`, el caso de uso `verificar_conexion`, el adaptador HTTP con `reqwest`, el comando `ping_servidor` con medición de latencia (`u64`) y las pruebas de integración asíncronas con Tokio.

**Evidencia:**

- **Commits:**
  - `94083f3`, `69ed9e6` — Inicialización de la estructura de *crates* con `cargo new --lib`.
  - `9f8d8fa`, `ae99b98` — Inicialización del entorno Tauri 2 y vinculación del *workspace* de Rust.
  - `93fa647`, `c73ef03` — Implementación del comando `ping_servidor` y conector HTTP.
  - `2be2a93`, `a8105a5` — Organización de la capa de aplicación (`casos_uso`, `puertos.rs`) y configuración de dependencias de prueba en `infraestructura`.
  - `34730d0`, `e746dff` — Externalización de URL del servidor y pruebas asíncronas.
  - `dcba588`, `4dedbad`, `a45fbb6`, `3b66a00`, `63b5a8a` — Ajustes de latencia a `u64`, formato de `url_endpoint`, `src-tauri/src/lib.rs` y formato estándar con `rustfmt`.
- **Pull Requests:** **PR #14**, **PR #17**, **PR #18**.

---

## Entrega 2 — Modularización de comandos Tauri, cuentas en SQLite y manejo de errores

Reestructuré los comandos de Tauri en submódulos independientes, definí los puertos, casos de uso y repositorios SQLite para la creación y consulta de cuentas locales, y conecté el manejo de `ErrorValidacionDTO` en Next.js para mostrar los errores de validación de campos en español.

**Evidencia:**

- **Commits:**
  - `2b87d92` — Extracción de comandos Tauri a submódulos independientes.
  - `fc61789`, `2e7525e` — Definición de puertos, casos de uso y exposición pública de comandos Tauri de cuentas.
  - `2f78843` — Creación de repositorios y migraciones SQLite para cuentas.
  - `1a6b6b2`, `6361bea`, `a7a76b7` — Integración de `ErrorValidacionDTO` y renderizado de errores de validación en español en Next.js.
- **Pull Requests:** **PR #29**, **PR #32**, **PR #37**, **PR #38**.

---

## Entrega 3 — Persistencia de movimientos, ajustes, categorías y orden cronológico

Implementé la persistencia SQLite de movimientos y ajustes con actualización transaccional de saldos, validación de confirmación para saldos negativos, registro y listado de categorías planas, el historial cronológico ordenado del más reciente al más antiguo y el retorno del monto resultante tras aplicar correcciones.

**Evidencia:**

- **Commits:**
  - `9d3b0d1`, `f8d428b`, `da52bfd`, `2f3005a` — Conexión de registro y corrección de movimientos en `contrato` y `src-tauri`.
  - `0641e0d` — Implementación de persistencia SQLite de movimientos y actualización de saldos.
  - `bf736af`, `b63e2b5` — Exposición del historial de movimientos y correcciones, y confirmación para saldos negativos.
  - `d6ba210` — Creación y listado de categorías.
  - `4ecab23`, `9cc68fd`, `e48cf0a`, `470f71d` — Ordenamiento del historial del más reciente al más antiguo, corrección en ajustes y exposición del monto resultante en frontend.
- **Pull Requests:** **PR #46**, **PR #47**, **PR #49**, **PR #53**, **PR #73**, **PR #115**.

---

## Entrega 4 — Gestión de tasas de cambio, monedas propias, patrimonio y decimales USDT

Desarrollé las funciones de gestión de tasas de cambio, monedas personalizadas y consulta de patrimonio con fecha específica en Rust/Tauri, creé las migraciones SQLite para corregir la escala decimal de USDT y la dirección de conversión de tasas, y completé las pruebas unitarias de tasas, patrimonio y monedas.

**Evidencia:**

- **Commits:**
  - `1ea2098` — Definición de funciones para la gestión de tasas de cambio en Rust.
  - `b0309c2` — Implementación de monedas propias y consulta de patrimonio por fecha en Rust/Tauri.
  - `af368e8`, `2d5c8ae` — Pruebas unitarias de tasas, patrimonio y monedas.
  - `09df58a`, `fa4f7f8` — Migración SQLite `010` para decimales de USDT y dirección de tasas.
- **Pull Requests:** **PR #62**, **PR #64**, **PR #66**.

---

## Entregas 5 y 6 — Cliente social, división exacta con residuo y gestión de amistades

Implementé los DTOs sociales en `contrato/src/social.rs`, los adaptadores HTTP en Rust (`social_http.rs`), la centralización del manejo de sesión en `src-tauri`, la eliminación de amistades por nombre de usuario y las mejoras en el algoritmo de división exacta y manejo seguro de residuo en céntimos sin `panic` (`crate division`), además de corregir el botón de invitación de amigos en el frontend.

**Evidencia:**

- **Commits:**
  - `fac5306`, `5eed158`, `9cf2bed`, `1098dda`, `24e9b42` — DTOs sociales, adaptadores HTTP, comandos Tauri sociales y centralización del manejo de sesión.
  - `f531d00` — Eliminación de amistades por nombre de usuario.
  - `01a0155`, `9a52771`, `8eaad87`, `24770ac`, `32f569c` — Previsualización de división, manejo de decimales, conversión segura del residuo retornando `Result` y pruebas unitarias en `division` y `social`.
  - `41dce86` — Corrección del botón de invitación de amigos en el frontend.
- **Pull Requests:** **PR #82**, **PR #84**, **PR #87**, **PR #91**.

---

## Entrega 7 — Sincronización de gastos compartidos, idempotencia y perfiles locales

Diseñé e implementé la arquitectura completa de sincronización de gastos compartidos entre el servidor FastAPI (`GET /cambios` con paginación por cursor) y el cliente Tauri/SQLite bajo arquitectura hexagonal: persistencia local de eventos y cola offline con idempotencia, aplicación transaccional al libro local y descuento de saldo, sincronización automática periódica cada 60 segundos, pruebas integrales sin frontend, y soporte de autenticación/perfiles locales sin conexión con adopción de cuentas previas.

---

## Entrega 8 — Motor de eventos, respaldo cifrado, sincronización con Git y soporte multiperfil SSH

Construí el núcleo de *Event Sourcing*, respaldo cifrado y sincronización entre dispositivos sin intervención del servidor: persistencia de `device_id` al iniciar, IDs determinísticos (UUID v5) para gastos compartidos, motor de fusión idempotente y reconstrucción determinista de proyecciones en SQLite, serialización plana NDJSON con filtrado de credenciales, cifrado autenticado (Argon2id + AES-256-GCM), puerto `TransporteSincronizacion` con adaptador para repositorio **Git** (manejo de remoto vacío y lotes inmutables por dispositivo), validación de duplicados en importación y aislamiento de destino de respaldo por perfil con autenticación mediante **llave SSH** (`migración 022`) junto con la refactorización modular de la interfaz de sincronización.

**Evidencia:**

- **Commits:**
  - `f4f3330`, `99fafc6`, `6af073c` — Persistencia de `device_id`, indexación de eventos, derivación de `event_id` determinísticos y modelado del libro de eventos en `dominio`.
  - `a46b9e7`, `9018e8e`, `eb13ded`, `f45dde9`, `5232933` — Motor de fusión idempotente, serialización plana NDJSON, cifrado AES-GCM, casos de uso de respaldo/sincronización/integridad y congelamiento de IDs derivados en tests.
  - `b688e4a`, `f411ffe`, `8179e5e` — Comandos Tauri de respaldo/sincronización, pruebas de ejecución y ajuste de proyecciones/reenvío en fusión.
  - `166b911`, `0955698`, `57dabef`, `b6fe1c4`, `bd5f47b` — Puerto `TransporteSincronizacion`, adaptador `TransporteGit`, soporte para primer sync con remoto Git vacío y conservación de lotes cifrados ante conversiones de Git.
  - `0be6b3e`, `0d145b3` — Deduplicación de entradas repetidas en importación y reporte detallado del campo con error.
  - `e36a9cc`, `27730ce`, `0a62643`, `225a779` — Autenticación de respaldo Git con llave SSH por perfil (`transporte_git.rs`, `llave_ssh.rs`), persistencia de destino por perfil (`022_respaldo_por_perfil.sql`), comandos Tauri y pruebas unitarias de validación SSH.
  - `9cd5cb2`, `97a6197`, `bcef31d`, `0f57f16` — Conexión del frontend con destino de respaldo por perfil, descomposición modular de `BackupSyncSection` (`BackupSyncDestinationFields`, `BackupSyncFeedback`, `BackupSyncStatus`, `useBackupSyncForm`) y aviso cuando la sincronización ya está al día.
- **Pull Requests:** **PR #123**, **PR #125**, **PR #128**, **PR #139**, **PR #204**.

---

## Entregas 9 y 10 — Motor local de sugerencias, categorías en grupos, verificación de borrado y refactorización arquitectónica

Desarrollé el **motor local de sugerencias de categorías** en Rust (`motor_sugerencias.rs`, `sugerir_categoria.rs`, `ADR-020`) con normalización, coincidencia exacta, palabras significativas en común, priorización por frecuencia histórica y diccionario de fábrica, migrando el frontend para consumir el comando de backend y eliminar lógica duplicada en UI. Implementé la **categoría por defecto por grupo** (`019_categoria_por_grupo.sql`), el selector de categoría para gastos recibidos en grupos (`GroupDetail.tsx`, `useGroupSync.ts`), el aislamiento de sincronización de gastos por perfil (`021_sync_por_perfil.sql`), la visualización del nombre completo de categoría en el historial de movimientos, la verificación de uso en movimientos/presupuestos antes de permitir eliminar categorías, y una refactorización transversal de puertos (`Reloj`, `AlmacenArchivos`), comandos delgados en `src-tauri` y limpieza de código muerto.

**Evidencia:**

- **Commits:**
  - `34bde44`, `ad7eb74`, `f125762`, `c432e3b`, `5f65370` — Persistencia, validación y aplicación de la categoría por defecto de cada grupo a los gastos sincronizados (`019_categoria_por_grupo.sql`).
  - `07990b7`, `9373c9e`, `6400c5a`, `4635470`, `bb40bf0` — Motor local de sugerencias (`motor_sugerencias.rs`), comando Tauri `sugerir_categoria`, validación de jerarquía de 2 niveles en dominio, tolerancia a duplicados en sincronización y uso de categoría predeterminada de grupo en sugerencias.
  - `a5279ee` — Visualización del nombre completo de categoría (`Padre › Subcategoría`) en el historial de movimientos de cuenta.
  - `a147373`, `ceefb72`, `b6749ec` — Selector de categoría para gastos recibidos en grupos (`GroupDetail.tsx`, `useGroupSync.ts`, `groupSync.ts`, `group-sync.test.mjs`) y aislamiento de sincronización de grupos por perfil (`021_sync_por_perfil.sql`).
  - `a7f9ece`, `2983631`, `3c95399` — Delegación de sugerencias del frontend al backend (`suggestCategory.ts`), priorización de categorías por frecuencia histórica y actualización de `ADR-020` y tabla de casos.
  - `cdf949f`, `6ea5bfb`, `1c579b4`, `c48f0ab`, `17a2be9`, `e89316f`, `45aa799` — Refactorizaciones de arquitectura: suscripción reactiva a eventos de sincronización (`useTauriEvento.ts`), inyección de `ClienteSocial` y `Reloj`, puerto `AlmacenArchivos` para I/O, delegación de orquestación a casos de uso desde comandos Tauri delgados y eliminación de tipos/código muerto.
  - `dce7da4`, `bda4992`, `f0eb4e2`, `f162bf2` — Documentación del evento `CategoriaDesarchivada` en `docs/formato-exportacion.md` y verificación de uso en movimientos/presupuestos antes de permitir eliminar categorías en backend y frontend (`gestionar_categorias.rs`, `repositorio_categorias_sqlite.rs`, `CategoryActionDialog.tsx`, `useCategoryTree.ts`).
- **Pull Requests:** **PR #148**, **PR #153**, **PR #155**, **PR #156**, **PR #170**, **PR #177**, **PR #178**, **PR #180**, **PR #193**, **PR #207**, **PR #208**.