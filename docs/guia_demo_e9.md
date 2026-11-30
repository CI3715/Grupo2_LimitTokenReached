# Guía de Demostración: The Budget Flow (Entrega 9)

Acá es donde se detallan los pasos para demostrar el flujo completo de la Entrega 9, 
ejecutado completamente sin conexión a internet (RNF-03).

## Preparación
- Deshabilitar la conexión a internet (Modo Avión).
- Abrir la aplicación en un dispositivo limpio o con datos de prueba.

## Paso 1: Subcategorías (RF-LIB-07)
1. Ir a la pantalla de **Categorías**.
2. Seleccionar la categoría raíz **Alimentación**.
3. Crear las subcategorías: **Mercado**, **Restaurantes** y **Delivery**.
4. *Validación*: verificar que aparecen indentadas bajo Alimentación.

## Paso 2: Presupuesto (RF-PRE-01)
1. Ir a la pantalla de **Presupuestos**.
2. Definir un límite de **60.000,00 Bs** para **Alimentación** con umbral de **80%**.
3. *Validación*: verificar que la barra de avance aparece en 0%.

## Paso 3: Sugerencia (RF-INF-06)
1. Ir a **Registrar Gasto**.
2. Escribir en la nota: `mercado`.
   - *Resultado*: se sugiere **Alimentación › Mercado** (Motivo: "Palabra en común con el historial" o "Diccionario").
3. Escribir: `farmacia`.
   - *Resultado*: se sugiere **Salud**.
4. Escribir: `regalo para ana`.
   - *Resultado*: sin sugerencia (campo vacío).
5. *Validación*: cambiar la sugerencia de "farmacia" a "Entretenimiento" y confirmar. La próxima vez que se escriba "farmacia", el sistema debe sugerir "Entretenimiento" (aprendizaje local).

## Paso 4: Avance y Avisos (RF-PRE-02, RF-PRE-03)
Registrar los siguientes gastos en orden:
1. **20.000 Bs** en **Mercado** (Fecha: 03/11). -> *Estado: en orden (33%)*.
2. **26.610 Bs** (aprox $30) en **Restaurantes** (Fecha: 10/11). -> *Estado: en orden (78%)*.
3. **5.000 Bs** en **Delivery** (Fecha: 15/11). -> *Aviso: "Cerca del límite" (86%)*.
4. **9.000 Bs** en **Mercado** (Fecha: 22/11). -> *Aviso: "Excedido por 610,00 Bs" (101%)*.
*Validación*: ningún registro fue bloqueado por los avisos.

## Paso 5: Tasa de su Fecha (INV-02)
1. Registrar una tasa de cambio de **1 USD = 900,00 VES** con fecha **20/11**.
2. *Validación*: el avance del presupuesto **NO cambia**. La pizza del 10/11 sigue valiendo 26.610 Bs (usó la tasa de su fecha, no la nueva).

## Paso 6: Archivar (INV-04)
1. Intentar **Eliminar** la subcategoría **Delivery**.
   - *Resultado*: el sistema lo impide y ofrece **Archivar**.
2. Archivar **Delivery**.
3. *Validación*: 
   - Delivery ya no aparece en el formulario de nuevos gastos ni en las sugerencias.
   - En el **Reporte de Noviembre**, Delivery sigue apareciendo con sus 5.000 Bs gastados.
