# QA Entrega 9: flujo offline, privacidad y sincronización

## Alcance y estado

Las pruebas automatizadas ejercitan con SQLite real la creación de subcategorías, el límite, los cuatro gastos y sus estados, la tasa histórica y la conservación de la categoría archivada en el informe. También comprueban la exportación de eventos de categorías y presupuestos, y la sincronización por carpeta y conflictos de presupuesto. El cifrador del transporte es un doble de prueba.

La prueba `privacidad-e9.test.mjs` controla `fetch` y WebSocket en servicios frontend aislados con `invoke` simulado y verifica que la sugerencia opera sobre el historial recibido. No observa Tauri, procesos hijos ni el tráfico del sistema: **no constituye una auditoría de red completa**.

La responsable reportó que realizó la validación manual de la interfaz y completó el recorrido, con la observación sobre categorías predeterminadas registrada abajo. La prueba automatizada de fusión de categorías hermanas duplicadas forma parte de la suite normal y comprueba que ambas se conservan en los dos dispositivos. El backend expone `sugerir_categoria`, pero la pantalla de cuenta actualmente usa una función de sugerencia en el frontend. La confirmación general de la prueba manual no incluye en el registro detalles de una captura de tráfico del proceso.

No confundir `cargo test --offline` (sin descargas de Cargo) con una prueba de que la aplicación no envía tráfico de red.

## Resultado reportado de la validación manual

La responsable informó que ejecutó las validaciones de interfaz y reportó el recorrido completado. En particular:

- Creó una cuenta de 400 Bs sin iniciar sesión y pudo seguir usando la aplicación con el Wi-Fi desactivado.
- Creó la subcategoría `Mercado` y pudo renombrarla aun teniendo gastos asociados.
- Al intentar eliminar `Mercado` con historial, la aplicación rechazó la eliminación y sugirió archivarla.
- La interfaz mostró los estados cercano al límite y excedido para presupuestos de prueba. Los valores observados incluían movimientos adicionales, por lo que no se comparan directamente con los totales del ejemplo.
- **Observación para backend y frontend:** al intentar renombrar la categoría predeterminada `Alimentación` antes de registrar gastos, la operación fue rechazada con «Las categorías predeterminadas no se pueden modificar». La interfaz ofrecía la acción de renombrar. Revisar con el equipo si la restricción sobre categorías de fábrica cumple lo esperado y cómo debe presentarse; esta observación no afecta el renombrado comprobado de `Mercado`.

El reporte general de la responsable no aporta en este registro una captura de red, sus resultados ni detalles de la comprobación visual entre dos instalaciones. Por ello, no se registran aquí como observaciones independientes de esas pruebas.

## Pruebas automatizadas disponibles

Desde `app/`:

```fish
cargo test --offline -p infraestructura --test sincronizacion_presupuestos_e9 --test flujo_presupuestos_e9
npm run test:privacidad-e9
```

Registrar commit, fecha, sistema y resultado de cada ejecución. Para comprobar cifrado y transporte por separado se mantienen las suites de la Entrega 8; no se atribuyen sus resultados a este flujo E9.

## Guion para repetir la validación en dispositivos

La referencia es la especificación Entrega 9, secciones 2.5, 2.6 y 3. Usar datos sintéticos, instalaciones con bases aisladas y capturas sin credenciales.

1. **Preparación:** verificar que ambos dispositivos trabajen sin sesión y sin acceso a internet. Preparar moneda base VES, tasa USD/VES de 887,00 del 01/11 y una cuenta con fondos. Registrar las versiones y el estado inicial de cada libro.
2. **Jerarquía y presupuesto:** crear Mercado, Restaurantes y Delivery bajo Alimentación y fijar 60.000,00 Bs para noviembre con umbral de 80%. Confirmar que cada categoría pertenece al padre correcto.
3. **Sugerencias:** comprobar `mercado`, `farmacia` y `regalo para ana`; registrar el motivo o la ausencia de sugerencia. Cambiar una sugerencia, confirmar el gasto y comprobar que la elección influye en una búsqueda posterior. La sugerencia no debe registrar un movimiento sin confirmación.
4. **Gastos y avisos:** registrar 20.000 Bs, 30 USD, 5.000 Bs y 9.000 Bs en las fechas y subcategorías del ejemplo. Comparar los acumulados 20.000, 46.610, 51.610 y 60.610 Bs; comprobar el aviso de umbral y el de exceso de 610 Bs, sin bloquear los registros.
5. **Tasa histórica y archivo:** añadir la tasa de 900,00 del 20/11 y comprobar que el gasto del 10/11 sigue valorado en 26.610 Bs. Intentar eliminar Delivery con historial, comprobar el rechazo, archivarla y verificar que desaparece de selección y sugerencias, pero sigue en el informe de noviembre.
6. **Sincronización y conflictos:** con dos libros aislados, crear cambios sin conexión; sincronizar mediante una carpeta compartida en ambos órdenes partiendo de las mismas bases iniciales. Repetir la sincronización y comparar eventos y proyecciones. Para dos categorías hermanas con el mismo nombre creadas separadamente, comprobar que ambas se conservan y se señalan en la interfaz. Comprobar que una colisión de ID con contenido distinto se informa sin borrar el evento original.
7. **Privacidad:** capturar el tráfico del proceso y de sus procesos hijos durante el flujo, incluyendo intentos de conexión. Validar primero la instrumentación con una solicitud de control. Comprobar que no hay envío de notas, categorías ni presupuestos a Cuentas Claras ni a terceros; registrar el tráfico de sincronización hacia el destino elegido por separado. Una prueba con red deshabilitada comprueba funcionamiento offline, pero por sí sola no prueba la ausencia de intentos de conexión.
8. **Evidencia:** registrar resultado, versión, plataformas, datos sintéticos y observaciones para cada caso. No marcar un caso como exitoso si no se ejecutó; conservar la evidencia de la auditoría de red sin secretos ni datos personales.
