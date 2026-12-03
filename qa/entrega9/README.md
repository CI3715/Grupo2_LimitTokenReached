# QA Entrega 9: flujo offline, privacidad y sincronización

## Alcance y estado

Las pruebas automatizadas actuales cubren exportación del evento `PresupuestoDefinido`, un perfil local sin autenticación, sincronización por carpeta en ambos órdenes, repetición, cambios concurrentes del mismo mes y conflicto por ID. Utilizan SQLite, serializador y transporte de carpeta reales; el cifrador es un doble de prueba. No prueban la interfaz, el cifrado, la desconexión de red ni el flujo completo de la sección 2.6.

El flujo completo y la auditoría de red no se han ejecutado. Dependen de integrar jerarquía, operaciones de categorías, sugerencias y los controles correspondientes en la aplicación. No confundir una ejecución de `cargo test --offline` (sin descargas de Cargo) con una prueba de que la aplicación no envía tráfico de red.

## Pruebas automatizadas disponibles

Desde `app/`:

```fish
cargo test --offline -p infraestructura --test sincronizacion_presupuestos_e9
```

Registrar commit, fecha, sistema y resultado de cada ejecución. Para comprobar cifrado y transporte por separado se mantienen las suites de la Entrega 8; no se atribuyen sus resultados a este flujo E9.

## Casos para integrar y ejecutar cuando estén disponibles

La referencia es la especificación Entrega 9, secciones 2.5, 2.6 y 3. Usar datos sintéticos, instalaciones con bases aisladas y capturas sin credenciales.

1. **Preparación:** verificar que ambos dispositivos trabajen sin sesión y sin acceso a internet. Preparar moneda base VES, tasa USD/VES de 887,00 del 01/11 y una cuenta con fondos. Registrar las versiones y el estado inicial de cada libro.
2. **Jerarquía y presupuesto:** crear Mercado, Restaurantes y Delivery bajo Alimentación y fijar 60.000,00 Bs para noviembre con umbral de 80%. Confirmar que cada categoría pertenece al padre correcto.
3. **Sugerencias:** comprobar `mercado`, `farmacia` y `regalo para ana`; registrar el motivo o la ausencia de sugerencia. Cambiar una sugerencia, confirmar el gasto y comprobar que la elección influye en una búsqueda posterior. La sugerencia no debe registrar un movimiento sin confirmación.
4. **Gastos y avisos:** registrar 20.000 Bs, 30 USD, 5.000 Bs y 9.000 Bs en las fechas y subcategorías del ejemplo. Comparar los acumulados 20.000, 46.610, 51.610 y 60.610 Bs; comprobar el aviso de umbral y el de exceso de 610 Bs, sin bloquear los registros.
5. **Tasa histórica y archivo:** añadir la tasa de 900,00 del 20/11 y comprobar que el gasto del 10/11 sigue valorado en 26.610 Bs. Intentar eliminar Delivery con historial, comprobar el rechazo, archivarla y verificar que desaparece de selección y sugerencias, pero sigue en el informe de noviembre.
6. **Sincronización y conflictos:** con dos libros aislados, crear cambios sin conexión; sincronizar mediante una carpeta compartida en ambos órdenes partiendo de las mismas bases iniciales. Repetir la sincronización y comparar eventos y proyecciones. Para dos categorías hermanas con el mismo nombre creadas separadamente, comprobar que ambas se conservan y se señalan en la interfaz. Comprobar que una colisión de ID con contenido distinto se informa sin borrar el evento original.
7. **Privacidad:** capturar el tráfico del proceso y de sus procesos hijos durante el flujo, incluyendo intentos de conexión. Validar primero la instrumentación con una solicitud de control. Comprobar que no hay envío de notas, categorías ni presupuestos a Cuentas Claras ni a terceros; registrar el tráfico de sincronización hacia el destino elegido por separado. Una prueba con red deshabilitada comprueba funcionamiento offline, pero por sí sola no prueba la ausencia de intentos de conexión.
8. **Evidencia:** registrar resultado, versión, plataformas, datos sintéticos y observaciones para cada caso. No marcar un caso como exitoso si no se ejecutó; conservar la evidencia de la auditoría de red sin secretos ni datos personales.
