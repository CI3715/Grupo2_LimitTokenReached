# Mensajes de Validación 

Este documento lista los mensajes de error que el dominio envía al frontend 
cuando se violan las reglas de negocio de Categorías y Presupuestos.

## Categorías
| Regla Violada | Mensaje al Usuario |
|---------------|--------------------|
| Nombre vacío o solo espacios | "El nombre de la categoría no puede estar vacío." |
| Nombre duplicado entre hermanas | "Ya existe una categoría con este nombre bajo la misma categoría padre." |
| Subcategoría de subcategoría (3er nivel) | "No se permiten más de dos niveles de categorías." |
| Tipo de subcategoría distinto al padre | "La subcategoría debe ser del mismo tipo (Gasto/Ingreso) que su padre." |
| Eliminar categoría con historial | "No se puede eliminar porque tiene movimientos. Se sugiere archivarla." |

## Presupuestos
| Regla Violada | Mensaje al Usuario |
|---------------|--------------------|
| Límite cero o negativo | "El límite del presupuesto debe ser mayor a cero." |
| Umbral fuera de 1-99% | "El umbral de aviso debe estar entre 1% y 99%." |
| Presupuesto sobre categoría de Ingreso | "Los presupuestos solo pueden definirse para categorías de Gasto." |
| Dos presupuestos activos para el mismo mes/categoría | "Ya existe un presupuesto activo para esta categoría en este mes." |
