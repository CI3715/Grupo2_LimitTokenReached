# Contribución individual al proyecto

**Rosa Valentina Ramírez Duque — 20-10527**

## Aportes realizados

Participé en interfaces, contratos, pruebas y documentación de distintas capas del sistema.

En las entregas 1 a 3 inicialicé el frontend con Next.js y TypeScript y desarrollé la interfaz de conexión, la pantalla Mis cuentas y el formulario de creación de cuentas. Incorporé servicios para comandos locales de Tauri y documenté la revisión visual con un adaptador de muestra. También desarrollé el formulario de ingresos y gastos, con selección de categorías, errores del dominio y advertencia de saldo negativo. Para preservar la precisión, representé montos como texto y los comparé mediante BigInt. Añadí pruebas del contrato de comunicación con invocaciones simuladas y de respuestas inesperadas. La interfaz de movimientos fue modificada posteriormente por el equipo. ([PR #6](https://github.com/CI3715/Grupo2_LimitTokenReached/pull/6), [PR #19](https://github.com/CI3715/Grupo2_LimitTokenReached/pull/19), [PR #27](https://github.com/CI3715/Grupo2_LimitTokenReached/pull/27), [PR #48](https://github.com/CI3715/Grupo2_LimitTokenReached/pull/48))

En la entrega 4 elaboré las ADR 012 y 013 sobre eventos de tasas de cambio y patrimonio multimoneda, añadí pruebas de regresión para el repositorio SQLite de monedas y documenté escenarios de aceptación. También corregí pruebas de movimientos y trabajé en el flujo de integración continua, incluido un mecanismo de integración de pull requests condicionado a las verificaciones. ([PR #59](https://github.com/CI3715/Grupo2_LimitTokenReached/pull/59), [PR #61](https://github.com/CI3715/Grupo2_LimitTokenReached/pull/61), [PR #68](https://github.com/CI3715/Grupo2_LimitTokenReached/pull/68))

En las entregas 5 y 6 desarrollé contratos de autenticación en Python, Rust y TypeScript, validaciones de registro y pruebas de serialización. Elaboré pruebas de sesión y autorización para tokens vencidos, firmas inválidas y acceso restringido a grupos. También desarrollé pruebas para flujos de amistad y gastos compartidos, incluida la distribución exacta de montos y el balance cero. El CI registró ejecuciones exitosas en ambas entregas, sin acreditar toda la suite de QA separada. ([PR #69](https://github.com/CI3715/Grupo2_LimitTokenReached/pull/69), [PR #74](https://github.com/CI3715/Grupo2_LimitTokenReached/pull/74))

En la entrega 7 implementé indicadores y controles de sincronización grupal, con ejecución periódica y prevención de intentos simultáneos. Los controles integrados en el PR #111 fueron revertidos posteriormente y los componentes de indicadores se eliminaron en una integración posterior. En la entrega 8 documenté el respaldo cifrado en la ADR 019, la guía de sincronización y la matriz de validación, ajustándolas a la implementación de AES-256-GCM y Argon2id. Contribuí a la especificación del formato de exportación, a pruebas de importación de respaldos antiguos y al tratamiento de errores tipados en la frontera de Tauri. ([PR #93](https://github.com/CI3715/Grupo2_LimitTokenReached/pull/93), [PR #111](https://github.com/CI3715/Grupo2_LimitTokenReached/pull/111), [reversión #112](https://github.com/CI3715/Grupo2_LimitTokenReached/pull/112), [PR #131](https://github.com/CI3715/Grupo2_LimitTokenReached/pull/131), [PR #132](https://github.com/CI3715/Grupo2_LimitTokenReached/pull/132), [PR #133](https://github.com/CI3715/Grupo2_LimitTokenReached/pull/133))

En la entrega 9 actualicé la documentación de los eventos de categorías y presupuestos. Desarrollé pruebas de integración con SQLite para convergencia, importaciones repetidas, conflictos de identificadores y cambios concurrentes. Probé gastos con tasas históricas y categorías archivadas en informes. Las suites documentadas de presupuestos y sincronización pasaron. La prueba de privacidad que implementé observa servicios frontend con IPC simulado. Además, documenté la validación manual del flujo de presupuestos sin conexión. ([PR #140](https://github.com/CI3715/Grupo2_LimitTokenReached/pull/140), [PR #149](https://github.com/CI3715/Grupo2_LimitTokenReached/pull/149), [PR #150](https://github.com/CI3715/Grupo2_LimitTokenReached/pull/150))

En la entrega 10 documenté tecnologías, arquitectura y bases de datos; elaboré diagramas C4 y entidad-relación; y revisé y actualicé las 22 ADR. Preparé desafíos y mejoras, la matriz de trazabilidad y la recopilación de evidencias para la revisión técnica del informe. ([tecnologías y arquitectura](https://github.com/CI3715/Grupo2_LimitTokenReached/commit/db9eea6), [ADR](https://github.com/CI3715/Grupo2_LimitTokenReached/commit/78607d6), [desafíos y mejoras](https://github.com/CI3715/Grupo2_LimitTokenReached/commit/28a0c43), [trazabilidad y evidencias](https://github.com/CI3715/Grupo2_LimitTokenReached/commit/e4f0efc))

## Experiencia y aprendizajes

Comprendí la arquitectura hexagonal y la separación entre entidades, fronteras y controles. Al desarrollar interfaces y contratos aprendí a reducir el acoplamiento entre tecnologías y a distinguir las validaciones de interacción de las reglas del dominio.

Las pruebas me enseñaron a considerar errores, invariantes y efectos secundarios, además de los casos exitosos. También adquirí experiencia en gestión de configuración mediante Git, pull requests, integración continua y registros de decisiones arquitectónicas.

## Qué haría diferente

Establecería antes contratos versionados entre capas y una matriz de trazabilidad entre requisitos, funcionalidades y pruebas. Prepararía los escenarios de aceptación durante cada entrega y registraría por separado las pruebas automatizadas, las validaciones manuales y las demostraciones en instalaciones reales. Procuraría hacer integraciones pequeñas y frecuentes, con responsabilidades acordadas, para reducir conflictos y facilitar la revisión.

[Ver evidencias individuales de Rosa](../../evidencias/Rosa.md).
