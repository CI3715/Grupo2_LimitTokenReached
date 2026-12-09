# ADR-023: Valoración de presupuestos usando tasas de cambio históricas

**Fecha:** 2026-11-30
**Estado:** Aceptado  
**Decisores:** Grupo 2, Secc. 1 – LimitTokenReached  
**Etiquetas:** dominio, tasas, presupuestos, INV-02, INV-03, RF-PRE-02, Entrega-9

## Contexto
Los presupuestos se definen en la moneda base del usuario. Sin embargo, los gastos pueden registrarse en monedas extranjeras. El invariante INV-02 exige que:
> *"Si falta una tasa, el avance no se calcula: se muestra qué tasa falta, sin un porcentaje incorrecto (INV-02)."*

Y la sección 2.2 indica:
> *"Cada gasto se valora en moneda base con la tasa de su propia fecha... Una tasa registrada después no cambia el avance de gastos anteriores."*

## Decisión
Para calcular el avance de un presupuesto mensual, cada gasto en moneda extranjera se convertirá a la moneda base utilizando la **tasa de cambio vigente en la fecha exacta del gasto** (la más reciente con fecha igual o anterior). 

Si no existe una tasa con fecha igual o anterior al gasto, el sistema **no calculará el porcentaje** y alertará al usuario sobre la tasa faltante, en lugar de usar la tasa actual o adivinar un valor.

## Alternativas consideradas

| Alternativa | Motivo de descarte |
|-------------|-------------------|
| Usar la tasa de cambio actual para todos los gastos | Viola la especificación: distorsiona el avance histórico (ej. una pizza comprada en noviembre cambiaría de valor si la tasa sube en diciembre). |
| Ignorar los gastos en moneda extranjera en el cálculo del avance | Viola RF-PRE-02: el avance no reflejaría el gasto real del usuario. |
| Calcular el porcentaje usando la tasa actual y poner un asterisco | Viola INV-02: se estaría mostrando un porcentaje incorrecto o engañoso. |

## Consecuencias

### Positivas
- **Precisión histórica:** el avance de un mes cerrado no cambia si el usuario registra una tasa nueva meses después.
- **Transparencia (INV-02):** el usuario sabe exactamente por qué no puede ver un porcentaje (falta una tasa) y qué tasa debe registrar.
- **Aritmética para importes:** los límites e importes usan escala entera y operaciones decimales; el porcentaje de presentación se convierte a `f64`. La política y el momento de redondeo deben revisarse en cada conversión.

### Negativas / Restricciones
- Obliga al usuario a mantener su catálogo de tasas actualizado históricamente para tener un avance preciso.
- Aumenta la complejidad de la consulta SQL para el avance, que debe seleccionar una tasa aplicable por fecha mediante los repositorios y casos de uso.

## Verificación (QA / CI)
- [ ] Prueba unitaria: registrar un gasto en USD el 10/11 con tasa del 01/11. Registrar tasa nueva el 20/11. Verificar que el avance no cambia.
- [ ] Prueba unitaria: registrar gasto en USD sin tasa previa. Verificar que el reporte devuelve `tasa_faltante` y no calcula porcentaje.
- [ ] Prueba de cruce de umbral exacto con decimales (ej. 80.00000000%).

## Actualización de implementación — 2026-12-09

`app/crates/aplicacion/src/casos_uso/presupuestos.rs` valora gastos y usa `decimal_a_escalado` con `round_dp(0)`; la salida `porcentaje_gastado` se convierte a `f64`. `tests/flujo_presupuestos_e9.rs` cubre tasa histórica y `repositorio_presupuestos_sqlite.rs` cubre persistencia. No se afirma que todo redondeo ocurra exclusivamente al mostrar ni que todas las pruebas pendientes se hayan ejecutado.

## Referencias
- Especificación Técnica Entrega 9: Sección 2.2 (Avance del mes).
- INV-02: No mostrar porcentajes incorrectos si falta tasa.
- INV-03: Aritmética decimal exacta.
- ADR-006: Uso de `rust_decimal` (o i64) para Manejo de Dinero.
