# ADR-020: Motor de sugerencias de categorías 100% local y determinista

**Fecha:** 2026-11-30
**Estado:** Aceptado  
**Decisores:** Grupo 2, Secc. 1 – LimitTokenReached  
**Etiquetas:** dominio, privacidad, sugerencias, RNF-02, RNF-03, INV-16, RF-INF-06, Entrega-9

## Contexto
En la entrega 9 se indica que:
> *"La sugerencia se calcula localmente: el texto de las compras no se envía al servidor de Cuentas Claras ni a ningún servicio externo (RNF-02, INV-16)."*

Además, la sección 2.4 exige:
> *"Con 50.000 movimientos, la sugerencia aparece en menos de 200 ms."*

Y los criterios de aceptación requieren:
> *"La sugerencia sigue el orden de la sección 2.4, es determinista, muestra su motivo y nunca se aplica sin confirmación."*

Esto busca preservar la privacidad de los hábitos de consumo del usuario, procurando que el motor de sugerencias funcione sin conexión y que, con el mismo libro y el mismo texto, siempre se obtenga el mismo resultado.

## Decisión
Se implementa un **motor de sugerencias determinista que se ejecuta íntegramente en el cliente (dispositivo)**, sin realizar llamadas a red. El motor sigue un orden de resolución estricto:
1. Normalización del texto (minúsculas, sin acentos, sin signos).
2. Búsqueda de coincidencia exacta en el historial local.
3. Búsqueda de palabras en común en el historial local (palabras de 3+ letras, ignorando palabras vacías).
4. Consulta a un diccionario de fábrica embebido en la aplicación.
5. Si no hay coincidencia y se proporciona un grupo, se considera su categoría predeterminada activa; si no, no se sugiere categoría.

**Características del motor:**
- Es una librería pura dentro del crate `dominio` o `aplicacion`, sin dependencias de red.
- Gana la categoría con más incidencias en el historial; los empates se resuelven a favor de la categoría usada más recientemente.
- Nunca sugiere categorías archivadas.

## Alternativas consideradas

| Alternativa | Motivo de descarte |
|-------------|-------------------|
| Usar una API externa o modelo de lenguaje (LLM) para sugerir | Viola explícitamente RNF-02 e INV-16: el texto de las compras saldría del dispositivo. |
| No implementar sugerencias y dejar el campo vacío | Viola RF-INF-06 y reduce la usabilidad de la aplicación. |
| Usar el servidor para calcular la sugerencia y enviarla al cliente | Viola RNF-03 (debe funcionar offline) y RNF-02 (privacidad). |
| Sugerir "Otros gastos" por defecto si no hay coincidencia | Viola la especificación: *"Si nada coincide, el campo queda vacío. No se adivina 'Otros gastos'"*. |

## Consecuencias

### Positivas
- **Privacidad prevista (INV-16, RNF-02):** el cálculo de sugerencias se realiza localmente; la ausencia de tráfico del proceso completo requiere verificación independiente.
- **Funcionamiento offline (RNF-03):** la sugerencia está disponible sin conexión a internet.
- **Determinismo:** con el mismo libro y el mismo texto, la sugerencia y su motivo son siempre idénticos.
- **Transparencia:** el usuario ve el motivo de la sugerencia (ej. "Coincidencia exacta", "Diccionario de fábrica").

### Negativas / Restricciones
- Requiere mantener y actualizar un diccionario de fábrica embebido en el código base.
- El rendimiento debe optimizarse cuidadosamente para cumplir el SLA de <200ms con 50.000 movimientos (mitigación: usar índices en memoria y normalización eficiente).

## Verificación (QA / CI)
- [ ] Prueba unitaria con la tabla de casos de la sección 2.4 (Mercado, farmacia, regalo para ana).
- [ ] Prueba de rendimiento con 50.000 movimientos simulados (debe responder en <200ms).
- [ ] Prueba E2E offline (The Budget Flow) verificando que no se emiten peticiones de red al escribir la nota.
- [ ] Verificación de que categorías archivadas nunca aparecen en los resultados.

## Actualización de implementación — 2026-12-09

El caso de uso `app/crates/aplicacion/src/casos_uso/sugerir_categoria.rs` consulta repositorios locales y `MotorSugerencias`; el frontend lo invoca mediante `app/src/services/suggestCategory.ts`. `app/crates/infraestructura/tests/sugerencias_integracion.rs` incluye categorías archivadas y rendimiento con 50.000 movimientos. Tener una prueba no certifica el límite de 200 ms: el resultado depende de la ejecución y el entorno. La captura de tráfico completa sigue pendiente de evidencia.

## Referencias
- Especificación Técnica Entrega 9: Sección 2.4 (Sugerencia Automática de Categoría).
- Criterios de Aceptación: *"La sugerencia sigue el orden de la sección 2.4, es determinista..."*.
- RNF-02: Privacidad de los datos de compras.
- RNF-03: Funcionamiento sin conexión.
- INV-16: El servidor no almacena categorías ni presupuestos.
