# Evidencias de participación

**Estudiante:** Ricardo Anael Garcia Rengifo
**Cuenta de GitHub:** `RicardoGarcia2010274`
**Última revisión:** 10/12/2026

## Alcance y método

Revisé el historial Git de las referencias disponibles y los pull requests creados por mi cuenta de GitHub. El historial contiene **117 commits de trabajo** atribuidos a las variantes de autor `RicardoGarcia2010274` y `Ricardo Anael Garcia Rengifo`, excluyendo los commits automáticos cuyo asunto comienza con `Agent host session`; **84 no son commits de merge**. GitHub registra **55 PR creados, 53 integrados y 2 cerrados sin integrar**.

Estas cifras describen el historial disponible, no tareas independientes: puede haber commits intermedios, correcciones, reversiones y cambios que luego evolucionaron. Por eso, los aportes se respaldan principalmente con PR integrados y con commits representativos. No se atribuye como estado actual un cambio que haya sido revertido.

## Resumen de aportes

Participé en el proyecto desde sus primeros endpoints y la configuración de calidad hasta las funcionalidades financieras, autenticación, grupos, refactorización de frontend, despliegue y empaquetado multiplataforma. Mi trabajo abarcó backend Python/FastAPI, persistencia SQLite, contratos Rust/TypeScript, interfaz Next.js/Tauri, automatización CI y correcciones para Android.

## Aportes por etapas y áreas

### Integración inicial, API y calidad

Implementé y corregí el endpoint de conectividad `/ping`, su integración con el frontend y ajustes al contrato de respuesta. También participé en la puesta en marcha de la integración backend/frontend, documentación inicial y comprobaciones de calidad.

**Evidencia:** [PR #3](https://github.com/CI3715/Grupo2_LimitTokenReached/pull/3), [#5](https://github.com/CI3715/Grupo2_LimitTokenReached/pull/5), [#10](https://github.com/CI3715/Grupo2_LimitTokenReached/pull/10), [#16](https://github.com/CI3715/Grupo2_LimitTokenReached/pull/16) y [#24](https://github.com/CI3715/Grupo2_LimitTokenReached/pull/24).

### Persistencia local, movimientos y eventos

Creé y amplié migraciones para cuentas, movimientos y categorías; integré el registro de eventos en SQLite y trabajé en la creación de eventos desde la aplicación.

**Evidencia:** [PR #30](https://github.com/CI3715/Grupo2_LimitTokenReached/pull/30), [#33](https://github.com/CI3715/Grupo2_LimitTokenReached/pull/33) y [#41](https://github.com/CI3715/Grupo2_LimitTokenReached/pull/41).

### Monedas, tasas y patrimonio

Implementé funcionalidades de tasas de cambio y eliminación de monedas, y participé en la integración de monedas, registro de tasas y consultas de patrimonio entre la interfaz y el backend.

**Evidencia:** [PR #60](https://github.com/CI3715/Grupo2_LimitTokenReached/pull/60), [#63](https://github.com/CI3715/Grupo2_LimitTokenReached/pull/63) y [#65](https://github.com/CI3715/Grupo2_LimitTokenReached/pull/65).

### Autenticación, servidor y funciones sociales

Integré el inicio de sesión con el servidor y corregí el manejo de vigencia de sesión. Implementé endpoints y migraciones para sesiones, amistades y grupos; trabajé en la vista de grupos y en la integración de la base de datos del servidor con Supabase. También participé en el sistema de sesiones locales por cuenta.

**Evidencia:** [PR #70](https://github.com/CI3715/Grupo2_LimitTokenReached/pull/70), [#71](https://github.com/CI3715/Grupo2_LimitTokenReached/pull/71), [#78](https://github.com/CI3715/Grupo2_LimitTokenReached/pull/78), [#79](https://github.com/CI3715/Grupo2_LimitTokenReached/pull/79), [#89](https://github.com/CI3715/Grupo2_LimitTokenReached/pull/89), [#117](https://github.com/CI3715/Grupo2_LimitTokenReached/pull/117) y [#137](https://github.com/CI3715/Grupo2_LimitTokenReached/pull/137).

### Categorías, presupuestos y arquitectura frontend

Desarrollé e integré la pantalla de categorías y el tema oscuro, corregí pruebas y participé en la refactorización/componentización de categorías, servidor, grupos, login, monedas, patrimonio y perfil. También extraje lógica de negocio de componentes y colaboré en las gráficas de presupuesto, gastos y patrimonio.

**Evidencia:** [PR #138](https://github.com/CI3715/Grupo2_LimitTokenReached/pull/138), [#145](https://github.com/CI3715/Grupo2_LimitTokenReached/pull/145), [#146](https://github.com/CI3715/Grupo2_LimitTokenReached/pull/146), [#157](https://github.com/CI3715/Grupo2_LimitTokenReached/pull/157), [#158](https://github.com/CI3715/Grupo2_LimitTokenReached/pull/158), [#159](https://github.com/CI3715/Grupo2_LimitTokenReached/pull/159), [#160](https://github.com/CI3715/Grupo2_LimitTokenReached/pull/160), [#161](https://github.com/CI3715/Grupo2_LimitTokenReached/pull/161), [#162](https://github.com/CI3715/Grupo2_LimitTokenReached/pull/162), [#163](https://github.com/CI3715/Grupo2_LimitTokenReached/pull/163), [#164](https://github.com/CI3715/Grupo2_LimitTokenReached/pull/164), [#165](https://github.com/CI3715/Grupo2_LimitTokenReached/pull/165), [#172](https://github.com/CI3715/Grupo2_LimitTokenReached/pull/172), [#176](https://github.com/CI3715/Grupo2_LimitTokenReached/pull/176) y [#181](https://github.com/CI3715/Grupo2_LimitTokenReached/pull/181).

### Respaldos, despliegue y distribución

Reparé problemas del módulo de respaldos y participé en su integración final. Preparé el Dockerfile para desplegar el servidor y añadí una pantalla de carga. Configuré automatizaciones de GitHub Actions para releases y ejecutables, y corregí dependencias y problemas de compilación Android.

**Evidencia:** [PR #182](https://github.com/CI3715/Grupo2_LimitTokenReached/pull/182), [#186](https://github.com/CI3715/Grupo2_LimitTokenReached/pull/186), [#187](https://github.com/CI3715/Grupo2_LimitTokenReached/pull/187), [#190](https://github.com/CI3715/Grupo2_LimitTokenReached/pull/190), [#191](https://github.com/CI3715/Grupo2_LimitTokenReached/pull/191), [#198](https://github.com/CI3715/Grupo2_LimitTokenReached/pull/198) y [#200](https://github.com/CI3715/Grupo2_LimitTokenReached/pull/200).

### Correcciones y adaptación Android

Contribuí a la configuración de firma y arranque de Android, a la adaptación responsive para móviles, a la corrección del tratamiento de fechas de patrimonio e informes y al acceso SAF para importar y exportar respaldos mediante URI `content://`.

**Evidencia:** [PR #201](https://github.com/CI3715/Grupo2_LimitTokenReached/pull/201), [#202](https://github.com/CI3715/Grupo2_LimitTokenReached/pull/202), [#203](https://github.com/CI3715/Grupo2_LimitTokenReached/pull/203), [#205](https://github.com/CI3715/Grupo2_LimitTokenReached/pull/205) y [#206](https://github.com/CI3715/Grupo2_LimitTokenReached/pull/206). El [release v0.1.6](https://github.com/CI3715/Grupo2_LimitTokenReached/releases/tag/v0.1.6) contiene los instaladores y el APK firmado generado por Actions.

## Commits representativos

| Commit | Fecha | Aporte |
| --- | --- | --- |
| [e2c8b26](https://github.com/CI3715/Grupo2_LimitTokenReached/commit/e2c8b26) | 06/10/2026 | Endpoint inicial de consulta de conexión `/ping`. |
| [fcdbd42](https://github.com/CI3715/Grupo2_LimitTokenReached/commit/fcdbd42) | 07/10/2026 | Corrección del endpoint y ajustes de lint y pruebas. |
| [b425064](https://github.com/CI3715/Grupo2_LimitTokenReached/commit/b425064) | 14/10/2026 | Migraciones para cuentas y estructura inicial de persistencia. |
| [9be79d6](https://github.com/CI3715/Grupo2_LimitTokenReached/commit/9be79d6) | 15/10/2026 | Integración del registro de eventos en SQLite. |
| [522834c](https://github.com/CI3715/Grupo2_LimitTokenReached/commit/522834c) | 27/10/2026 | Endpoints de registro de tasas y consulta de patrimonio. |
| [debfafd](https://github.com/CI3715/Grupo2_LimitTokenReached/commit/debfafd) | 08/11/2026 | Integración del inicio de sesión entre frontend y servidor. |
| [cf3ddfd](https://github.com/CI3715/Grupo2_LimitTokenReached/commit/cf3ddfd) | 11/11/2026 | Endpoints para amistades, sesiones y grupos. |
| [6407c82](https://github.com/CI3715/Grupo2_LimitTokenReached/commit/6407c82) | 24/11/2026 | Integración de la base de datos del servidor con Supabase. |
| [a57e1ff](https://github.com/CI3715/Grupo2_LimitTokenReached/commit/a57e1ff) | 01/12/2026 | Sistema de sesiones para cuentas separadas. |
| [090c39c](https://github.com/CI3715/Grupo2_LimitTokenReached/commit/090c39c) | 03/12/2026 | Pantalla de categorías, tema oscuro e integración backend. |
| [7d0bcb7](https://github.com/CI3715/Grupo2_LimitTokenReached/commit/7d0bcb7) | 07/12/2026 | Extracción de lógica de negocio de componentes frontend. |
| [1171e63](https://github.com/CI3715/Grupo2_LimitTokenReached/commit/1171e63) | 08/12/2026 | Gráficas de presupuesto, gastos y patrimonio. |
| [7a6c061](https://github.com/CI3715/Grupo2_LimitTokenReached/commit/7a6c061) | 10/12/2026 | Automatización de releases y generación de ejecutables en GitHub Actions. |
| [74dad71](https://github.com/CI3715/Grupo2_LimitTokenReached/commit/74dad71) | 10/12/2026 | Adaptación de importación/exportación de respaldos Android a SAF. |

La tabla es representativa, no sustituye el historial completo. Puede consultarse y reproducirse con:

```bash
git log --all --author="Ricardo" \
  --invert-grep --grep="Agent host session" \
  --pretty=format:"%h | %ad | %s" --date=short
```

Los PR [#174](https://github.com/CI3715/Grupo2_LimitTokenReached/pull/174) y [#175](https://github.com/CI3715/Grupo2_LimitTokenReached/pull/175) registran un intento de hash de correos y su posterior reversión; no se presenta esa solución experimental como parte del estado final. Los PR [#12](https://github.com/CI3715/Grupo2_LimitTokenReached/pull/12) y [#55](https://github.com/CI3715/Grupo2_LimitTokenReached/pull/55) figuran cerrados sin integrar y no están contados entre los 53 PR integrados.
