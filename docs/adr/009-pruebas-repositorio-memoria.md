# ADR-009: Pruebas de Dominio con Repositorio en Memoria

**Fecha:** 2026-10-13  
**Estado:** Aceptado (En implementación progresiva)  
**Decisores:** Grupo 2, Secc. 1 – LimitTokenReached  
**Etiquetas:** pruebas, QA, repositorio-fake, memoria, TDD, INV-13

## Contexto
Los criterios de aceptación exigen que las reglas de negocio se puedan validar de forma aislada, rápida y sin depender de la infraestructura de persistencia (SQLite) ni de adaptadores de red.

## Decisión
Se implementará un **`RepositorioEventos` en memoria (Fake)** que almacene los datos en estructuras `Vec` protegidas por `Arc<Mutex<...>>` para soportar pruebas asíncronas. 

Este repositorio en memoria implementará el **mismo trait (puerto)** definido en la capa de aplicación, evitando la duplicación de contratos. Las pruebas de invariantes y validaciones se ejecutarán contra esta implementación en memoria.

## Alternativas consideradas
| Alternativa | Motivo de descarte |
|-------------|-------------------|
| Usar SQLite en memoria (`:memory:`) | Acopla las pruebas de dominio a la infraestructura de BD. Más lento y viola la restricción de "sin base de datos". |
| Mocking con librerías (`mockall`) | Mayor complejidad y verbosidad. Un Fake simple es más legible y fácil de mantener. |

## Consecuencias
### Positivas
- **Velocidad:** las pruebas se ejecutan en milisegundos.
- **Aislamiento total:** cada prueba puede iniciar con un estado limpio sin afectar el sistema de archivos.
- **Sin duplicación:** el fake implementa el puerto real, no un trait homónimo.

### Negativas / Restricciones
- No valida el comportamiento real de SQLite (como las restricciones de llaves foráneas o transacciones complejas).
- Requiere mantener dos implementaciones del repositorio (Real y Fake).

## Verificación (QA / CI)
- [x] El crate `infraestructura` contiene un `RepositorioMemoria` que implementa el puerto real sin duplicar traits.
- [ ] Las pruebas de dominio (INV-01, INV-03, etc.) se ejecutan exclusivamente contra el fake (pendiente de migración completa de los casos de uso; actualmente la mayoría de pruebas usan SQLite real).
- [x] El README del proyecto explica cómo ejecutar estas pruebas.

**Alcance actual:** el fake de memoria existe y es funcional, pero la mayoría de los casos de uso se prueban contra SQLite real en `infraestructura/tests/`. Solo 4 casos de uso (`patrimonio`, `crear_moneda`, `eliminar_moneda`, `registrar_tasa`) tienen pruebas con fakes en `aplicacion/tests/`. Esta limitación está documentada.

## Referencias
- Especificación Técnica: Criterios de Aceptación (Pruebas automatizadas).
- Martin Fowler: Test Doubles (Fake vs. Mock).
- ADR-004: Arquitectura Hexagonal (Puertos y Adaptadores).
