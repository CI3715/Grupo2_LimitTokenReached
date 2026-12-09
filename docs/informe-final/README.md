# Integración del informe final

Los documentos de este directorio son fuentes Markdown para integrar el informe de Cuentas Claras. La especificación de la Entrega 10 solicita un PDF final en `docs/informe-final.pdf`, con las ocho secciones en el orden indicado a continuación.

| Orden | Sección solicitada | Fuente y estado |
|---|---|---|
| 1 | Portada | Pendiente de elaborar con datos y enlaces confirmados por el equipo. |
| 2 | Tecnologías utilizadas | [tecnologias-utilizadas.md](tecnologias-utilizadas.md). |
| 3 | Arquitectura | [arquitectura-del-sistema.md](arquitectura-del-sistema.md), incluidos diagramas C4. |
| 4 | Resumen de tablas de bases de datos | [bases-de-datos.md](bases-de-datos.md), con diagramas entidad-relación local y del servidor. |
| 5 | Desafíos y cómo se superaron | [desafios-del-proyecto.md](desafios-del-proyecto.md). |
| 6 | Sugerencias para mejorar | [sugerencias-de-mejora.md](sugerencias-de-mejora.md). |
| 7 | Secciones individuales | [aporte-individual-rosa.md](aporte-individual-rosa.md); faltan los aportes de las demás personas. Máximo dos páginas por integrante. |
| 8 | Conclusión | [conclusion.md](conclusion.md). |

[matriz-trazabilidad.md](matriz-trazabilidad.md) y [evidencias-validacion.md](evidencias-validacion.md) son documentos complementarios para fundamentar el informe y su revisión. La información específica de cada ejecución debe citarse con su revisión y alcance; no es necesario incorporar las matrices completas al cuerpo del PDF.

## Diagramas

Los diagramas C4 y entidad-relación se mantienen como bloques Mermaid dentro de sus respectivas fuentes. Para incorporarlos al PDF, utilizar un editor o conversor compatible con Mermaid que los renderice, o exportarlos como imágenes legibles y colocarlos junto al texto correspondiente. Comprobar que el documento final conserve etiquetas, cardinalidades y tamaño de letra legible. El diagrama local contiene únicamente claves foráneas declaradas; las relaciones lógicas adicionales se explican en el texto.

## Datos que debe completar el equipo

- Nombre completo y carné de cada integrante, y composición definitiva de la portada.
- Enlaces verificados al repositorio, al Release y al servidor desplegado cuando correspondan.
- Aportes individuales, aprendizajes, retrospectivas y evidencias de las demás personas, con el límite de dos páginas por integrante.
- Resultados y evidencia de las verificaciones pendientes antes de describirlas como exitosas, y confirmación de la versión definitiva de los documentos comunes.

Las secciones disponibles deben revisarse en conjunto con el informe del equipo para resolver la numeración, el formato y cualquier actualización posterior del código. La generación y publicación del PDF colectivo se realizan después de esa integración.
