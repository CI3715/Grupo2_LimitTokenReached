# Evidencias de pruebas y validación

La validación de Cuentas Claras combina pruebas de dominio, casos de uso, repositorios, contratos, HTTP y frontend, además de revisiones manuales. La [matriz de trazabilidad](matriz-trazabilidad.md) relaciona estas evidencias con los requisitos. Una prueba existente describe un caso reproducible; solo se registra como ejecutada cuando se dispone de un resultado. La evidencia parcial de una capa no certifica por sí sola un escenario completo de extremo a extremo.

## Ejecuciones locales documentadas

Las ejecuciones del 9 de diciembre de 2026 se realizaron en el entorno de desarrollo disponible. Cargo se ejecutó con `--offline`, que impide descargas de dependencias durante la prueba; esa opción no constituye una auditoría de tráfico de la aplicación. Los resultados se refieren a la revisión indicada y a las dependencias presentes en ese entorno, no a instaladores de otras plataformas.

| Fecha y revisión | Comando y lugar | Resultado | Alcance y límites |
|---|---|---|---|
| 2026-12-09; `db9eea6`, antes de los cambios documentales de ADR | Desde `app/`: `cargo test --offline -p aplicacion --test consultar_patrimonio_test` | **9 pruebas exitosas**. | Fechas, tasas aplicables e inversas, falta de tasa y suma antes del redondeo. No acredita un acuerdo del equipo sobre desempates ni el escenario visual completo. |
| 2026-12-09; `28a0c43` | Desde `app/`: `cargo test --offline -p infraestructura --test fusion_eventos --test cifrado_respaldo --test contrato_transporte --test sincronizacion_presupuestos_e9 --test flujo_presupuestos_e9` | **43 pruebas exitosas**: 16 de cifrado, 16 de fusión, 3 de transporte, 7 de sincronización E9 y 1 de presupuestos. | Incluye frase incorrecta, archivos alterados, preservación del libro, importación repetida y transportes memoria, carpeta y Git local. Las pruebas de presupuesto usan un cifrador de prueba; el resultado no demuestra una auditoría de red ni validación visual en dos instalaciones. |
| 2026-12-09; `28a0c43` | Desde `app/`: `cargo test --offline -p division` | **22 pruebas exitosas**, incluidos casos de propiedades; doc-tests sin casos. | División y balances en Rust para los valores probados y generados. No demuestra todas las entradas posibles ni reemplaza la validación del servidor Python. |
| 2026-12-09; `28a0c43` | Desde `app/`: `npm run test:privacidad-e9` | **1 archivo de prueba exitoso**, sin casos omitidos. | Observa `fetch` y WebSocket en servicios frontend con `invoke` simulado. No observa Tauri ni el tráfico de todos los procesos. |
| 2026-12-09; `28a0c43` | Desde `app/`: `npm run test:backup-errors` | **1 archivo de prueba exitoso**, sin casos omitidos. | Presentación y tratamiento de errores de respaldo en frontend; no demuestra cada ruta real de extremo a extremo. |
| 2026-12-09; `28a0c43` | Desde la raíz: `env PYTEST_DISABLE_PLUGIN_AUTOLOAD=1 DATABASE_PATH=/tmp/cuentas-claras-auditoria-sin-http.db servidor/.venv/bin/python -m pytest servidor/tests/entrega5 --ignore=servidor/tests/entrega5/test_auth_http.py -q` | **89 pruebas exitosas** en Python 3.14.10 con el entorno actualizado. | Contratos, registro, inicio de sesión y restauración de correos; excluye los 10 casos de integración HTTP. |
| 2026-12-09; `28a0c43` | La suite completa `servidor/.venv/bin/python -m pytest servidor/tests/entrega5 -q` y su repetición con plugins automáticos desactivados y base temporal. | El entorno actualizado permitió recopilar **99 casos**, pero la ejecución completa fue interrumpida al quedar esperando. Un caso HTTP individual alcanzó el límite de 25 segundos. | La traza de diagnóstico mostró espera en el portal de AnyIO/TestClient; la causa no quedó determinada. No se afirma éxito ni fallo funcional de los 10 casos HTTP. Antes de actualizar el entorno, un intento previo no recopiló por ausencia de `cryptography`, que sí estaba declarada. |

La revisión anterior registró en `a7f9ece` 15 casos Rust exitosos de presupuestos, sincronización y categoría de grupo, además de la prueba frontend de privacidad. La ejecución actual ofrece resultados para cinco suites de infraestructura y no vuelve a ejecutar en este bloque la suite de categoría de grupo.

## GitHub Actions y ejecución histórica del equipo

Los enlaces corresponden a ejecuciones reales del repositorio. Una conclusión global no equivale a demostrar cada criterio del proyecto: se debe consultar el workflow de esa revisión y sus jobs para conocer el alcance.

| Fecha UTC, revisión y ejecución | Resultado | Alcance acreditado |
|---|---|---|
| 2026-11-04, `46c557f`, [run 41847371333](https://github.com/CI3715/Grupo2_LimitTokenReached/actions/runs/41847371333) | Workflow exitoso. | Validaciones seleccionadas de esa revisión, incluido `python -m pytest tests -q`; no acredita automáticamente toda la carpeta separada `servidor/qa`. |
| 2026-11-10, `7e24f31`, [run 42860546615](https://github.com/CI3715/Grupo2_LimitTokenReached/actions/runs/42860546615) | Workflow exitoso. | La configuración de esa revisión incluye pruebas de autenticación frontend y adaptador HTTP Rust, además de la selección Python. |
| 2026-12-02, `502f2d3`, [run 46947015223](https://github.com/CI3715/Grupo2_LimitTokenReached/actions/runs/46947015223) | Workflow exitoso. | Validaciones configuradas para el PR de presupuestos de esa revisión; no acredita la demostración visual completa. |
| 2026-12-09 20:44 UTC, `3c4dcfa`, [run 48401100327](https://github.com/CI3715/Grupo2_LimitTokenReached/actions/runs/48401100327) | Backend, frontend, Rust y auto-merge terminaron exitosamente. | Resultado del workflow para ese SHA de la rama del equipo; no corresponde al SHA actual de esta rama documental. |
| 2026-12-09 21:08 UTC, `49b728d`, [run 48405605894](https://github.com/CI3715/Grupo2_LimitTokenReached/actions/runs/48405605894) | Workflow **fallido**: backend, frontend y Rust exitosos; falló el paso de auto-merge del PR. | El fallo del job de integración no permite presentar el workflow global como exitoso. La consulta de jobs no establece aquí la causa concreta del fallo. |

Los comandos concretos de cada ejecución histórica son los definidos por su workflow versionado. En el CI actual se configuran, entre otros, `python -m pytest tests -q`, `python -m pytest qa/entrega6/test_propiedades.py -q`, `npm run test:movements`, `npm run test:auth`, `npm run test:backup-errors`, `npm run test:privacidad-e9`, `cargo test -p contrato -p aplicacion -p dominio -p division` y las suites de infraestructura seleccionadas. No se atribuye retroactivamente esa lista a versiones anteriores sin comparar su workflow.

## Cobertura disponible por nivel

- **Dominio y aplicación:** pruebas de división y propiedades en `app/crates/division/src/`, y pruebas con dobles de patrimonio, tasas y monedas en `app/crates/aplicacion/tests/`. La prueba de patrimonio descrita arriba fue ejecutada con resultado registrado.
- **Infraestructura y persistencia:** `app/crates/infraestructura/tests/` contiene pruebas SQLite de cuentas, movimientos, categorías, presupuestos, migraciones, sincronización e informes. Se ejecutaron únicamente las suites identificadas en la tabla local.
- **Contratos:** `app/crates/infraestructura/tests/contrato_transporte.rs` comparte pruebas entre memoria, carpeta y Git; estas tres pasaron en la ejecución local. Esto no demuestra que todos los puertos tengan dos implementaciones equivalentes.
- **HTTP y autenticación:** `servidor/tests/entrega5/`, `servidor/tests/entrega6/` y `servidor/tests/entrega7/` contienen casos de autenticación, acceso, gastos e idempotencia; `app/crates/infraestructura/tests/autenticacion_http.rs` prueba el adaptador cliente. Con el entorno actualizado, 89 casos no HTTP pasaron; los 10 casos HTTP no completaron la ejecución local.
- **Frontend:** `app/scripts/movements.test.mjs`, `autenticacion.test.mjs`, `backup-errors.test.mjs` y `privacidad-e9.test.mjs` comprueban fronteras y comportamiento con distintos dobles. En este bloque se ejecutaron los dos últimos.
- **Seguridad y respaldo:** la suite `cifrado_respaldo.rs` ejecutada incluye restauración, frase errónea, alteración, versión no soportada y ausencia de cambios en la base. Esos casos no prueban la ausencia de cualquier secreto posible en texto libre ni equivalen a una auditoría de seguridad completa.
- **Sincronización y presupuestos:** `fusion_eventos.rs`, `sincronizacion_presupuestos_e9.rs` y `flujo_presupuestos_e9.rs` cubren importación, conflictos, convergencia y flujo local. La suite E9 usa un cifrador doble; la criptografía se ejercita por separado.
- **Informes y rendimiento:** `app/crates/infraestructura/tests/informes_performance.rs` y `sugerencias_integracion.rs` contienen pruebas de rendimiento. En este bloque no se ejecutaron ni se ha acreditado aquí el cumplimiento de los límites en el entorno requerido.

## Validaciones manuales y criterios pendientes

[QA de la entrega 9](../../qa/entrega9/README.md) recoge el reporte de uso sin sesión y con Wi-Fi desactivado, incluida una cuenta de 400 Bs, el renombrado de una categoría con historial y la protección al intentar eliminarla. El registro no incluye una captura de tráfico ni el detalle de una comprobación visual entre dos instalaciones aisladas. La [matriz de sincronización y respaldo](../qa-sincronizacion-respaldo.md) reporta validación manual exitosa, pero no proporciona aquí las capturas ni los resultados detallados por instalación. [QA de la entrega 4](../qa-entrega-4.md) indica que la reapertura sin red y servidor no se había ejecutado en el momento documentado.

La entrega final requiere todavía evidencia verificable de los escenarios completos en instalaciones separadas, capturas de tráfico con control positivo, límites de rendimiento con 50.000 movimientos, instaladores Windows/Linux/Android desde el mismo commit, instalación limpia, actualización que conserve el libro y servidor de producción con HTTPS. Una afirmación de CI o una prueba de componente no sustituye esas comprobaciones.

## Lectura de la matriz de trazabilidad

La clasificación separa alcance, implementación y validación para cada uno de los 117 identificadores de la especificación general. Se identificaron 86 mínimos, 13 extensiones, 3 criterios excluidos expresamente de E10 y 15 asignaciones que requieren aclaración. La prioridad M/E original se conserva por separado, incluso cuando prevalece una exclusión o una asignación pendiente.

La implementación se clasificó como existente en 53 casos, parcial en 31 y no determinada en 33. En validación, 49 tienen evidencia parcial acreditada, 29 pruebas existentes sin ejecución vinculada, 3 ejecución local inconclusa y 36 evidencia insuficiente. No se atribuyó verificación completa a ningún identificador amplio. Estas cifras expresan el alcance de esta revisión y no una medición de avance ni una demostración de que las funcionalidades no determinadas estén ausentes. La ejecución de los casos HTTP permanece inconclusa con el entorno virtual actualizado.

## Resumen para el informe final

El equipo construyó pruebas de reglas financieras, contratos y adaptadores, y combinó repositorios simulados con integración sobre SQLite. Las ejecuciones locales registradas incluyen nueve pruebas de patrimonio, 22 de división y 43 de cifrado, transporte, fusión y presupuestos; las dos pruebas frontend seleccionadas también terminaron correctamente. La validación disponible demuestra escenarios concretos y deja pendientes la auditoría completa de tráfico, los resultados de rendimiento en las condiciones exigidas y la demostración de distribución en instalaciones limpias. Con el entorno virtual actualizado pasaron 89 pruebas Python sin HTTP; la ejecución HTTP quedó pendiente tras una espera prolongada en TestClient.
