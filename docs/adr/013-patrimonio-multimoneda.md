# ADR-013: Patrimonio por fecha y conversión decimal

**Fecha:** 2026-10-27
**Estado:** Propuesto; hay implementación relacionada, sin evidencia aquí de aprobación formal del equipo
**Alcance:** Entrega 4, sección 2.3; INV-01/02/03, RF-CAM-04 y RF-INF-01

## Contexto

El patrimonio necesita combinar saldos de distintas monedas sin inventar equivalencias. La consulta debe explicar las tasas usadas y conservar los subtotales si no puede consolidar. Complementa [ADR-006](006-rust-decimal-dinero.md) y [ADR-011](011-calculo-saldo.md).

## Decisión propuesta

1. Recibir una fecha de consulta (hoy por defecto en la UI) y reconstruir saldos a esa fecha, incluyendo solo las cuentas y movimientos que correspondan al corte. Agrupar por moneda sin sumar monedas distintas.
2. Para cada moneda distinta de la base, buscar tasas activas directas hacia la base con fecha menor o igual al corte. Elegir la de fecha más reciente; ante empate, la última registrada según un orden estable del libro.
3. Si no hay directa aplicable, buscar una tasa aplicable en sentido contrario con el mismo criterio y convertir mediante su inversa. No construir rutas mediante una tercera moneda.
4. Calcular con `rust_decimal::Decimal`, preservando la precisión disponible durante conversiones y suma. En sentido inverso se puede dividir el saldo por el valor original para evitar truncar primero un recíproco. Las divisiones periódicas están limitadas por la precisión de `Decimal`; no se promete precisión infinita.
5. Redondear el total una sola vez, a los decimales de la base. La especificación consultada no fija el desempate. La implementación actual usa `Decimal::round_dp`: en rust_decimal 1.43.0 el punto medio se redondea al par más cercano. Esta observación no acredita un acuerdo formal del equipo ni una decisión explícita sobre esa política.
6. Si falta una tasa, devolver `total_consolidado: None`, conservar saldos/subtotales y describir cada par faltante y fecha límite. La UI oculta el total y cualquier valor consolidado anterior.
7. Si la consolidación es posible, devolver el total como texto y las tasas usadas con valor, fecha, fuente e indicación de inversa. Mantener trazable el valor original cuando se aplique la inversa; acordar esa representación entre caso de uso y UI.

## Alternativas

- Considerar USDT equivalente a USD automáticamente: incumple INV-02.
- Convertir USDT→VES→USD: las tasas cruzadas están fuera del alcance.
- Redondear cada cuenta antes de sumar: puede producir un total distinto del redondeo final exigido.
- Calcular con `f32`/`f64`: contradice INV-03.
- Mostrar un total parcial cuando falta una tasa: presenta como patrimonio consolidado un valor incompleto.

## Consecuencias

El resultado es explicable y permite consultas pasadas. Se necesitan pruebas de dominio/casos de uso con repositorio fake y reloj controlado, además de las pruebas de DTOs. Las consultas deben responder a cambios de base o eliminación de tasas sin modificar el libro de movimientos.

## Verificación pendiente

- [ ] Ejemplo 2.3: 316.100,00 VES; sin total en USD hasta registrar USDT→USD; después 350,00 USD.
- [ ] Selección por corte, empate por orden de registro, exclusión de tasas eliminadas y ausencia de tasas cruzadas.
- [ ] Documentar un acuerdo del equipo y validar explícitamente los casos de empate de redondeo; existe una prueba de suma previa al redondeo.
- [ ] Saldos históricos excluyen movimientos y cuentas posteriores al corte.
- [ ] Falta de tasa impide consolidar; registrar la comprobación del resto de capas.

## Actualización de implementación — 2026-12-09

El caso de uso `app/crates/aplicacion/src/casos_uso/consultar_patrimonio.rs` usa `round_dp`; `app/crates/aplicacion/tests/consultar_patrimonio_test.rs` incluye tasas faltantes, inversa y suma antes de redondear. La política descrita se corroboró en el código fuente local de rust_decimal 1.43.0, versión no fijada por un Cargo.lock versionado; no se afirma que el equipo haya acordado el desempate. El 2026-12-09, `cargo test --offline -p aplicacion --test consultar_patrimonio_test` terminó con 9 pruebas exitosas, incluidas tasa faltante, inversa y suma antes del redondeo; no cubre por sí solo el acuerdo sobre empates ni la demo completa.
