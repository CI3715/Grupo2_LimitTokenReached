# ADR-023: Librería local para gráficas de informes

**Fecha:** 2026-12-08  
**Estado:** Aceptado  
**Decisores:** Grupo 2, Secc. 1 – LimitTokenReached  
**Etiquetas:** frontend, informes, gráficas, RNF-19

## Contexto

La Entrega 10 requiere gráficas de barras y líneas para patrimonio, gastos y evolución mensual. Deben funcionar en ventanas desde 360 px, admitir interacción táctil y no depender de una conexión a internet. Los valores exactos deben seguir disponibles mediante tablas accesibles.

## Decisión

Se usará **Chart.js** con **react-chartjs-2**. Ambas dependencias se empaquetan localmente con la aplicación; no se cargan scripts ni recursos de terceros en tiempo de ejecución. Las gráficas serán componentes de cliente y cada una tendrá una tabla HTML con los mismos valores, tasas faltantes y formato local.

## Alternativas consideradas

| Alternativa | Motivo de descarte |
|-------------|-------------------|
| SVG/Canvas propio | Requeriría mantener lógica de escalas, interacción y accesibilidad duplicada. |
| Gráficas alojadas remotamente | No funcionan sin conexión y dependen de un servicio externo. |

## Consecuencias

- Chart.js cubre barras y líneas con una sola dependencia de visualización.
- La UI debe registrar solo los controladores y componentes utilizados y mantener los cálculos monetarios en Rust.
- La tabla HTML complementaria aporta consulta exacta y accesibilidad, sin depender de la interacción del canvas.
