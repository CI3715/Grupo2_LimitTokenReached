# ADR-022: Modelado de categorías y presupuestos como eventos inmutables

**Fecha:** 2026-11-30
**Estado:** Aceptado  
**Decisores:** Grupo 2, Secc. 1 – LimitTokenReached  
**Etiquetas:** dominio, libro, inmutabilidad, INV-04, sincronización, Entrega-9

## Contexto
En la entrega 9 se agregan categorías jerárquicas y presupuestos mensuales. La aplicación ya cuenta con un mecanismo de sincronización y respaldo basado en un libro de eventos inmutables (Entrega 8). El invariante INV-04 establece que:
> *"Cada cambio es un evento nuevo del libro: nada se reescribe (INV-04)."*

Además, los criterios de aceptación exigen:
> *"Los eventos nuevos aparecen en la exportación y se sincronizan entre dispositivos."*

## Decisión
No almacenar categorías y presupuestos como simples estados mutables en la base de datos SQLite. En su lugar, **modelar cada cambio como un nuevo evento en el libro personal** (ej. `CategoriaCreada`, `CategoriaRenombrada`, `PresupuestoDefinido`, `CategoriaArchivada`). 

El estado actual (la "proyección") se calculará leyendo y aplicando estos eventos en orden determinista. Los nuevos eventos se documentan en `docs/formato-exportacion.md`.

## Alternativas consideradas

| Alternativa | Motivo de descarte |
|-------------|-------------------|
| Actualizar directamente las filas de la tabla `categorias` en SQLite | Viola INV-04 ("nada se reescribe"). Rompe el mecanismo de sincronización de la Entrega 8, ya que los cambios no viajarían entre dispositivos. |
| Crear un mecanismo de sincronización separado solo para categorías y presupuestos | Duplica la lógica de transporte, cifrado y fusión ya implementada en la Entrega 8. Aumenta la complejidad y el riesgo de bugs. |
| Guardar categorías como texto plano en el libro sin estructura JSON | Dificulta la proyección y la validación de tipos en el dominio. |

## Consecuencias

### Positivas
- **Sincronización gratuita:** las categorías y presupuestos se sincronizan entre dispositivos usando el mismo mecanismo de la Entrega 8.
- **Auditoría completa:** mantiene un historial inmutable de cómo han evolucionado los límites y categorías a lo largo del tiempo.
- **Cumplimiento de INV-04:** garantiza que el libro personal sea una fuente de verdad inmutable.

### Negativas / Restricciones
- Aumenta la complejidad de la proyección SQLite, que ahora debe interpretar nuevos tipos de eventos para mantener las tablas de categorías y presupuestos actualizadas.
- Requiere manejar conflictos de sincronización (ej. dos hermanas con el mismo nombre creadas offline), lo cual se resuelve conservando ambas y señalándolo en la UI.

## Verificación (QA / CI)
- [x] El archivo `docs/formato-exportacion.md` describe eventos de categorías y presupuestos; la lista debe contrastarse con la implementación vigente.
- [ ] Prueba de sincronización: crear una categoría en el dispositivo A y verificar que aparece en el dispositivo B tras la sincronización.
- [ ] Prueba de exportación: el archivo `.txt` exportado contiene los eventos `CategoriaCreada` y `PresupuestoDefinido`.

## Actualización de implementación — 2026-12-09

`docs/formato-exportacion.md` documenta los eventos realmente admitidos; no se confirma aquí la cifra histórica de siete. `tests/sincronizacion_presupuestos_e9.rs` incluye `eventos_de_categorias_se_exportan_con_los_campos_reales` y pruebas de convergencia de presupuestos y categorías hermanas con un cifrador de prueba. Es cobertura automatizada de repositorios y fusión, no una demostración visual en dos instalaciones.

## Referencias
- Especificación Técnica Entrega 9: Sección 2.1 (Cambios sobre una categoría).
- INV-04: Nada se reescribe en el libro.
- ADR-019: Cifrado y respaldo del libro (Entrega 8).
