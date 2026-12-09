# ADR-024: Librería local para gráficas de informes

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

## Actualización de implementación — 2026-12-09

`app/src/components/informes/ReportCharts.tsx` importa Chart.js y react-chartjs-2; sus versiones se encuentran en `app/pnpm-lock.yaml`. El `app/package-lock.json` consultado no las resuelve, mientras Tauri usa pnpm y CI ejecuta `npm install`. Las tablas, la operación offline, 360 px y los instaladores requieren validación en los flujos e instalaciones correspondientes; esta decisión no demuestra esos resultados.
