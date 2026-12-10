# ADR-003: Licencia de Código Abierto

- **Fecha:** 2026-10-06
- **Estado:** Aceptado
- **Decisores:** Grupo 2, Secc. 1 – LimitTokenReached
- **Etiquetas:** licencia, open source, legal, Apache-2.0

## Contexto

La Guía Técnica del proyecto **Cuentas Claras** exige que:
1. Todos los repositorios sean **públicos desde el primer día**.
2. Todas las piezas compartan la **misma licencia**.

Sin un archivo `LICENSE`, un repositorio público queda por defecto como **"todos los derechos reservados"**, lo que impide legalmente que otros usen, modifiquen o contribuyan al código, incluso aunque sea visible.

Además, el proyecto tiene dos componentes con dependencias de terceros (app cliente y servidor), por lo que la licencia elegida debe ser **compatible con el ecosistema** y proteger tanto a los contribuyentes como a los usuarios.

## Decisión

El código y la documentación de autoría del equipo se distribuirán bajo la
licencia **Apache License 2.0**:
- `/app` (cliente)
- `/servidor` (backend)
- `/docs` (documentación)

Las dependencias de terceros conservan sus licencias originales; no se
"relicencian" bajo Apache-2.0. Sus licencias y avisos se inventariarán y
acompañarán a los instaladores cuando se distribuyan.

## Alternativas consideradas

| Alternativa       | Motivo de descarte                                                                 |
| ----------------- | ---------------------------------------------------------------------------------- |
| **MIT**           | Más simple, pero **no incluye una concesión expresa de patentes**. Para un proyecto que puede recibir contribuciones de terceros, la protección de patentes de Apache-2.0 es preferible. |
| **GPL / AGPL**    | Copyleft fuerte. **AGPL** obligaría a liberar el código de cualquier servicio en red que use este proyecto, lo cual es demasiado restrictivo para un proyecto académico que busca adopción. |
| **BSD-3-Clause**  | Similar a MIT, sin concesión expresa de patentes. Mismas razones que MIT.          |

## Consecuencias

### Positivas
- **Permisiva:** permite construir productos cerrados encima del proyecto, lo que favorece la adopción.
- **Concesión de patentes:** protege a los contribuyentes frente a reclamaciones de patentes por parte de otros usuarios del código.
- **Compatible con GPL-3.0:** el código Apache-2.0 puede incluirse en proyectos GPL-3.0 (no al revés).
- **Estándar reconocido:** GitHub detecta y muestra la licencia automáticamente si el archivo se llama `LICENSE` en la raíz.

### Negativas / Restricciones
- **Incompatibilidad con GPL-2.0:** Apache-2.0 **no es compatible con GPL-2.0** debido a sus cláusulas de patentes. Si una dependencia usa GPL-2.0, no se puede incluir directamente en el proyecto.
- **Avisos de terceros:** si se distribuyen dependencias que traen avisos o textos de licencia, deben conservarse y acompañar al instalador. Esto no cambia la licencia del código propio.
- **Mantenimiento:** se debe mantener un archivo `THIRD-PARTY-NOTICES` actualizado para documentar las dependencias y facilitar la revisión de compatibilidad; por sí solo, el archivo no garantiza esa compatibilidad.

### Verificación
- [x] Existe un archivo `LICENSE` en la raíz del monorepo.
- [x] La CI incluye una comprobación de licencias Python que bloquea familias de licencias excluidas por el proyecto.
- [x] Verificar las atribuciones y generar los avisos de terceros requeridos para el Release.
- [x] Inventariar las licencias de las dependencias distribuidas, incluidas las del cliente.

## Actualización de implementación — 2026-12-09

El repositorio contiene `LICENSE`. `.github/workflows/ci.yml` ejecuta `pip-licenses` para dependencias Python; esa comprobación no certifica las licencias de todas las dependencias JavaScript y Rust ni la publicación de `THIRD-PARTY-NOTICES`.

## Auditoría de instaladores — 2026-12-10

Se generó `THIRD-PARTY-NOTICES` a partir del grafo de producción de
`app/pnpm-lock.yaml` y de la unión de dependencias Rust normales para Windows,
Linux y Android de `app/Cargo.lock`. El aviso enumera 37 versiones de paquetes
frontend y 374 crates externos, e incluye los documentos de licencia y avisos
de copyright encontrados en sus fuentes. Las dependencias opcionales y de
desarrollo no se incluyen en el grafo frontend. Este grafo conservador puede
incluir dependencias de producción usadas para generar recursos estáticos,
aunque no se copien al instalador. El servidor Python se despliega aparte y no
se empaqueta en estos instaladores.

Los cinco crates Rust internos declaran ahora `Apache-2.0` en sus manifiestos.
Cinco crates externos declaran `MPL-2.0`; aparecen con su licencia original y
los textos MPL disponibles se reproducen en el aviso. La búsqueda inicial de
`LGPL` en el `package-lock.json` de npm incluía variantes opcionales de Sharp;
el workflow de Release usa pnpm y el grafo de producción auditado excluye esas
dependencias opcionales. La comprobación de inventario no cambia ni sustituye
las licencias originales de terceros, ni constituye por sí sola una opinión
legal sobre su compatibilidad.

## Referencias
- [Apache License 2.0 – Texto oficial](https://www.apache.org/licenses/LICENSE-2.0)
- [Apache License v2.0 and GPL Compatibility](https://www.apache.org/licenses/GPL-compatibility.html)
- [GitHub – Adding a license to a repository](https://docs.github.com/en/repositories/managing-your-repositorys-settings-and-features/customizing-your-repository/adding-a-license-to-a-repository)
- [Assembling LICENSE and NOTICE files (Apache)](https://infra.apache.org/licensing-howto.html)
