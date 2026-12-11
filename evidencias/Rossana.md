# Evidencias de participación

**Estudiante:** Rossana Ilardo (`rossanai`)

**Última revisión:** 10/12/2026

## Servidor y dominio de movimientos

Preparé el esqueleto de FastAPI con capas de dominio, aplicación e infraestructura y configuré `import-linter`. También añadí un script para exportar OpenAPI. En Rust implementé las validaciones de movimientos y correcciones y el cálculo de saldos. Las correcciones preservan el movimiento original y se registran como ajustes.

**Evidencia:** [estructura del servidor `60b7119`](https://github.com/CI3715/Grupo2_LimitTokenReached/commit/60b7119), [exportación OpenAPI #9](https://github.com/CI3715/Grupo2_LimitTokenReached/pull/9) y [dominio de movimientos #42](https://github.com/CI3715/Grupo2_LimitTokenReached/pull/42).

## Entregas 6 y 7 — División de gastos y sincronización

Escribí cuatro pruebas con Hypothesis para la división de gastos en Python. Cubren el reparto en partes iguales y su residuo, el reparto por porcentajes, los montos fijos y el determinismo. Añadí pruebas de aislamiento e idempotencia en el servidor y de recuperación ante reintentos en la aplicación Rust.

**Evidencia:** [propiedades de división #86](https://github.com/CI3715/Grupo2_LimitTokenReached/pull/86), [privacidad e idempotencia en el servidor #109](https://github.com/CI3715/Grupo2_LimitTokenReached/pull/109) y [sincronización en Rust #110](https://github.com/CI3715/Grupo2_LimitTokenReached/pull/110).

## Entrega 8 — Reconstrucción, fusión y respaldo

Escribí un script independiente que reconstruye saldos desde el libro de eventos y añadí una prueba que compara sus resultados con los de la aplicación. También contribuí a las pruebas de fusión de eventos y cifrado del respaldo.

**Evidencia:** [script de reconstrucción #122](https://github.com/CI3715/Grupo2_LimitTokenReached/pull/122), [pruebas de fusión y cifrado `d13f056`](https://github.com/CI3715/Grupo2_LimitTokenReached/commit/d13f056) y [comparación de saldos #127](https://github.com/CI3715/Grupo2_LimitTokenReached/pull/127).

## Entrega 9 — Presupuestos y sugerencias

Automaticé los casos de avance del presupuesto de noviembre, el uso de tasas históricas y el cruce del umbral. Añadí dos casos que ya están integrados: una tasa faltante en otra categoría y el rechazo al eliminar una categoría con presupuesto histórico. Preparé la tabla de sugerencias y reproduje en Rust el caso en que Restaurantes gana por recencia aunque Mercado tenga más coincidencias exactas. El PR de esa prueba estaba abierto al 10/12/2026. El caso está marcado con `#[ignore]` por el fallo conocido.

**Evidencia:** [avance de presupuestos #144](https://github.com/CI3715/Grupo2_LimitTokenReached/pull/144), [tabla de sugerencias `f7a0356`](https://github.com/CI3715/Grupo2_LimitTokenReached/commit/f7a0356), [casos adicionales #185](https://github.com/CI3715/Grupo2_LimitTokenReached/pull/185) y [reproducción en Rust #188](https://github.com/CI3715/Grupo2_LimitTokenReached/pull/188).

## Entrega 10 — Revisión de la auditoría y CI

Preparé el cambio de S5 para que el workflow ejecute las cuatro pruebas de división de Python. Verifiqué que las cuatro pasaran en Windows después de que la división se trasladó al dominio. El refactor del servidor integró ese paso de CI en `main` y la corrida de GitHub Actions terminó en verde.

**Evidencia:** [propuesta de CI #184](https://github.com/CI3715/Grupo2_LimitTokenReached/pull/184), [refactor integrado #189](https://github.com/CI3715/Grupo2_LimitTokenReached/pull/189) y [ejecución del job de backend](https://github.com/CI3715/Grupo2_LimitTokenReached/actions/runs/48217236689/job/148008082733).
