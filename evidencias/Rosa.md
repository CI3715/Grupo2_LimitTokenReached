# Evidencias de participación

**Estudiante:** Rosa Valentina Ramírez Duque

**Carnet:** 20-10527

**Última revisión:** 09/12/2026

## Resumen de participación

Durante el trimestre participé en el desarrollo de interfaces locales, contratos entre capas, pruebas automatizadas, integración continua y documentación técnica. Mis aportes abarcaron la interfaz de cuentas y movimientos, la validación de autenticación y funciones sociales, la sincronización y los respaldos, y las pruebas de presupuestos. En la entrega final contribuí a la documentación y revisión técnica del informe.

La auditoría del historial disponible hasta la revisión anterior a la entrega 10 identificó **64 commits con mi correo institucional**, incluidos **12 merges**, y **20 PR abiertos por mi cuenta**, de los cuales 18 figuraban integrados. Para evitar contar dos veces el aporte de un squash, el inventario distinguió 51 commits de cambios no merge y el antecedente equivalente. Los seis commits documentales de la entrega 10 se enumeran por separado a continuación. Un commit de merge puede integrar trabajo de otras personas y no implica autoría individual de todo su contenido.

## Entrega 1 — Interfaz y puesta en marcha

Inicialicé el frontend con Next.js, desarrollé la interfaz de conexión y participé en la resolución de conflictos de integración con Tauri. También trabajé en la guía de desarrollo del README. El README se integró mediante squash; los commits previos se conservan como antecedente y no deben contarse como una segunda implementación equivalente.

**Evidencia:** [inicio del frontend](https://github.com/CI3715/Grupo2_LimitTokenReached/commit/adcec9f), [interfaz de conexión](https://github.com/CI3715/Grupo2_LimitTokenReached/commit/2768bd1), [PR #6](https://github.com/CI3715/Grupo2_LimitTokenReached/pull/6) y [PR #19](https://github.com/CI3715/Grupo2_LimitTokenReached/pull/19). La interfaz y la configuración evolucionaron después de esa integración.

## Entrega 2 — Mis cuentas

Desarrollé la pantalla de cuentas, el formulario de creación, subtotales por moneda, servicios para comandos Tauri y un adaptador de muestra para navegador. Los montos cruzaban la frontera como texto y los subtotales de presentación evitaban sumar monedas distintas. Documenté la revisión visual y las pruebas de interfaz con IPC simulado.

**Archivos históricos:** `app/src/features/accounts/`, `app/src/services/`, `app/src/components/accounts/` y `docs/qa-mis-cuentas.md`. [Listado y subtotales](https://github.com/CI3715/Grupo2_LimitTokenReached/commit/397b914), [formulario de cuenta](https://github.com/CI3715/Grupo2_LimitTokenReached/commit/2f926bf) y [PR #27](https://github.com/CI3715/Grupo2_LimitTokenReached/pull/27). La documentación de QA de esa revisión reporta lint, exportación estática y comprobaciones visuales con datos de muestra; no acredita persistencia SQLite mediante ese adaptador simulado.

## Entrega 3 — Registro de movimientos

Desarrollé el formulario de ingresos y gastos, la selección de categorías, el tratamiento de errores y la advertencia de saldo negativo. El servicio y los tipos mantuvieron el monto como texto, y las comparaciones de la advertencia utilizaron BigInt. Incorporé pruebas de contrato y respuestas inesperadas con IPC simulado.

**Evidencia:** [commit 986adb0](https://github.com/CI3715/Grupo2_LimitTokenReached/commit/986adb0) y [PR #48](https://github.com/CI3715/Grupo2_LimitTokenReached/pull/48). Entre los archivos originales figuran `app/src/components/movements/movement-form.tsx`, `app/src/services/registerMovement.ts` y `app/scripts/movements.test.mjs`. El formulario se integró y fue modificado por el equipo en entregas posteriores; la versión vigente no se atribuye íntegramente a mi implementación inicial.

## Entrega 4 — QA, decisiones y CI

Elaboré las ADR 012 y 013 de tasas y patrimonio, la matriz de QA y pruebas de regresión del repositorio SQLite de monedas. También corregí pruebas de movimientos y participé en la automatización de integración de PR tras las verificaciones configuradas.

**Evidencia:** [PR #59](https://github.com/CI3715/Grupo2_LimitTokenReached/pull/59), [PR #61](https://github.com/CI3715/Grupo2_LimitTokenReached/pull/61), [PR #68](https://github.com/CI3715/Grupo2_LimitTokenReached/pull/68), [QA de la entrega 4](../docs/qa-entrega-4.md) y `app/crates/infraestructura/tests/repositorio_monedas_sqlite.rs`. El [run de CI del PR de QA](https://github.com/CI3715/Grupo2_LimitTokenReached/actions/runs/40603169237) terminó exitosamente para esa revisión; el documento QA mantiene el alcance de las demostraciones manuales.

## Entrega 5 — Contratos y autenticación

Desarrollé DTO y validaciones de registro en Python, Rust y TypeScript, junto con pruebas de contratos, registro e inicio de sesión. La suite contempla duplicados, errores por campo y protección de contraseñas en las respuestas.

**Evidencia:** [commit 46c557f](https://github.com/CI3715/Grupo2_LimitTokenReached/commit/46c557f), [PR #69](https://github.com/CI3715/Grupo2_LimitTokenReached/pull/69), `app/crates/contrato/src/autenticacion.rs`, `app/src/types/autenticacion.ts` y `servidor/tests/entrega5/`. El [workflow histórico](https://github.com/CI3715/Grupo2_LimitTokenReached/actions/runs/41847371333) terminó exitosamente para ese SHA. En la revisión final pasaron 89 pruebas Python sin los casos HTTP; la ejecución HTTP local quedó inconclusa, como se detalla en [evidencias de validación](../docs/informe-final/evidencias-validacion.md).

## Entrega 6 — Sesión, autorización y flujos sociales

Preparé pruebas de sesión y endpoints con Python, Rust y Node.js. Los casos incluyen tokens inválidos o vencidos, acceso de personas ajenas, amistades, grupos, reparto exacto y balance cero.

**Evidencia:** [commit 7e24f31](https://github.com/CI3715/Grupo2_LimitTokenReached/commit/7e24f31), [PR #74](https://github.com/CI3715/Grupo2_LimitTokenReached/pull/74), `servidor/qa/entrega6/test_acceso.py`, `servidor/qa/entrega6/test_flujo_social.py` y `app/crates/infraestructura/tests/autenticacion_http.rs`. El [workflow histórico](https://github.com/CI3715/Grupo2_LimitTokenReached/actions/runs/42860546615) terminó exitosamente para esa revisión; su resultado no demuestra automáticamente la ejecución de toda la carpeta QA separada.

## Entrega 7 — Sincronización grupal

Implementé indicadores y controles de sincronización, un planificador periódico y protección frente a intentos simultáneos. Estas piezas formaron parte de los [PR #93](https://github.com/CI3715/Grupo2_LimitTokenReached/pull/93) y [#111](https://github.com/CI3715/Grupo2_LimitTokenReached/pull/111).

**Estado histórico:** los controles del PR #111 se integraron y luego se revirtieron mediante [612cb91](https://github.com/CI3715/Grupo2_LimitTokenReached/commit/612cb91) y [PR #112](https://github.com/CI3715/Grupo2_LimitTokenReached/pull/112). Los indicadores originales y el planificador se eliminaron en [1daa6a5](https://github.com/CI3715/Grupo2_LimitTokenReached/commit/1daa6a5); el equipo integró correcciones posteriores en el [PR #113](https://github.com/CI3715/Grupo2_LimitTokenReached/pull/113). Por ello estas evidencias describen mi aporte histórico, no afirman que esos componentes originales permanezcan en la versión final. Los commits representativos son [155e0ca](https://github.com/CI3715/Grupo2_LimitTokenReached/commit/155e0ca) y [489f25e](https://github.com/CI3715/Grupo2_LimitTokenReached/commit/489f25e).

## Entrega 8 — Respaldo, formato y errores

Documenté criptografía, configuración de sincronización y matriz de validación. Ajusté la ADR 019 a la implementación real de Argon2id y AES-256-GCM y amplié la especificación de exportación. También contribuí a pruebas de importación antigua y al tratamiento de errores tipados en la frontera de Tauri.

**Evidencia:** [PR #131](https://github.com/CI3715/Grupo2_LimitTokenReached/pull/131), [#132](https://github.com/CI3715/Grupo2_LimitTokenReached/pull/132) y [#133](https://github.com/CI3715/Grupo2_LimitTokenReached/pull/133); [errores tipados](https://github.com/CI3715/Grupo2_LimitTokenReached/commit/7625cb4); [ADR 019](../docs/adr/019-cifrado-respaldo.md), [guía](../docs/guia-sincronizacion.md) y [formato](../docs/formato-exportacion.md). La suite de contrato de transporte es trabajo del equipo; mi commit [45dd4db](https://github.com/CI3715/Grupo2_LimitTokenReached/commit/45dd4db) corrigió una llamada de esa suite.

## Entrega 9 — Eventos, presupuestos y validación offline

Actualicé la documentación de eventos de categorías y presupuestos y desarrollé pruebas de integración para convergencia, duplicados, conflictos y cambios concurrentes. También añadí un flujo SQLite con tasas históricas y categorías archivadas, una prueba de privacidad de servicios frontend con IPC simulado y el registro de la validación manual offline.

**Evidencia:** [PR #140](https://github.com/CI3715/Grupo2_LimitTokenReached/pull/140), [#149](https://github.com/CI3715/Grupo2_LimitTokenReached/pull/149) y [#150](https://github.com/CI3715/Grupo2_LimitTokenReached/pull/150); [sincronización](../app/crates/infraestructura/tests/sincronizacion_presupuestos_e9.rs), [flujo de presupuestos](../app/crates/infraestructura/tests/flujo_presupuestos_e9.rs), [privacidad frontend](../app/scripts/privacidad-e9.test.mjs) y [registro QA](../qa/entrega9/README.md). Los resultados locales registrados incluyen suites exitosas de fusión, cifrado, transporte y presupuestos. La prueba frontend no captura el tráfico de todos los procesos y el registro manual no detalla una captura ni dos instalaciones aisladas.

## Entrega 10 — Informe y revisión técnica

Preparé documentación académica de tecnologías, arquitectura y bases de datos, diagramas C4 y entidad-relación, desafíos, mejoras, conclusión y organización del informe. Revisé y actualicé las 22 ADR, y consolidé una matriz de trazabilidad y evidencias de validación. Los seis commits de este bloque están en la rama documental; su integración en `main` depende del PR del equipo.

| Commit                                                                       | Aporte                                                                       |
| ---------------------------------------------------------------------------- | ---------------------------------------------------------------------------- |
| [84fad81](https://github.com/CI3715/Grupo2_LimitTokenReached/commit/84fad81) | Sección de contribución individual.                                          |
| [db9eea6](https://github.com/CI3715/Grupo2_LimitTokenReached/commit/db9eea6) | Tecnologías y arquitectura, con diagramas C4.                                |
| [78607d6](https://github.com/CI3715/Grupo2_LimitTokenReached/commit/78607d6) | Revisión y actualización de las 22 ADR.                                      |
| [28a0c43](https://github.com/CI3715/Grupo2_LimitTokenReached/commit/28a0c43) | Desafíos y sugerencias de mejora.                                            |
| [e4f0efc](https://github.com/CI3715/Grupo2_LimitTokenReached/commit/e4f0efc) | Matriz de trazabilidad y evidencias de validación.                           |
| [6de11e1](https://github.com/CI3715/Grupo2_LimitTokenReached/commit/6de11e1) | Bases de datos, diagramas entidad-relación, conclusión e índice del informe. |

Los diez documentos del informe están organizados en [docs/informe-final](../docs/informe-final/README.md). Como evidencia de validación de este bloque, ejecuté nueve pruebas de patrimonio y documenté los resultados de división, integración y frontend en [evidencias de validación](../docs/informe-final/evidencias-validacion.md). Los resultados se limitan a las revisiones y entornos indicados allí; la auditoría de tráfico, la demostración en instalaciones aisladas y las verificaciones completas de distribución permanecen pendientes de evidencia.
