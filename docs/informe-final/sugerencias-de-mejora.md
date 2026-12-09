# 6. Sugerencias para mejorar el proyecto

Las propuestas se priorizan según su efecto en seguridad, integridad, cumplimiento de requisitos y mantenibilidad. Se distingue la deuda técnica registrada de las limitaciones observadas, las verificaciones pendientes y las funciones futuras.

## Producto y experiencia de usuario

**Prioridad media — explicar estados y conflictos.** Conviene presentar de forma consistente las causas de una sincronización incompleta, los eventos rechazados y las categorías duplicadas, junto con las acciones disponibles. Esto facilitaría resolver incidencias sin ocultar historial. La prioridad es media porque complementa mecanismos existentes y requiere validar los flujos con personas usuarias.

**Prioridad baja — ampliar los informes.** La exportación de informes filtrados y un balance consolidado por persona son funcionalidades futuras fuera del alcance de la Entrega 10. Podrían facilitar el análisis de gastos y liquidaciones después de cerrar los informes exigidos.

## Arquitectura y mantenibilidad

**Prioridad media — completar los dobles y contratos de puertos.** La [ADR-009](../adr/009-pruebas-repositorio-memoria.md) identifica que RepositorioMemoria es un stub y que la fusión aún está pendiente. Implementar el repositorio de eventos en memoria y ampliar las pruebas de contrato permitiría probar casos de uso con menor dependencia de infraestructura. Ya existen pruebas con SQLite y contratos de transporte, por lo que su prioridad es media.

**Prioridad media — automatizar las reglas de dependencia.** Los manifiestos mantienen separada la infraestructura del núcleo Rust, pero Cargo no impide que un cambio futuro agregue una dependencia indebida. Una comprobación explícita en CI, complementaria a import-linter en Python, reduciría regresiones y reforzaría la [ADR-004](../adr/004-arquitectura-hexagonal.md).

## Seguridad y privacidad

**Prioridad alta — proteger la sesión en Android mediante el keystore.** La deuda registrada en [deuda-tecnica.md](../deuda-tecnica.md) indica que el token se guarda en un archivo privado con permisos restringidos. Sustituirlo por almacenamiento respaldado por el keystore y probar lectura, restauración y eliminación reduciría su exposición. La prioridad es alta por tratarse de una credencial.

**Prioridad alta — auditar tráfico y manejo de secretos.** La prueba existente observa servicios frontend aislados, no todos los procesos. Capturar tráfico e intentos de conexión de la aplicación y sus procesos hijos durante el flujo personal y la sincronización, validando primero la instrumentación con una solicitud de control, permitiría comprobar los destinos. Deben usarse datos sintéticos y registros sin credenciales. Es una verificación pendiente por su relación con privacidad.

## Pruebas y aseguramiento de calidad

**Prioridad alta — medir rendimiento.** La existencia de pruebas con 50.000 movimientos no demuestra que se cumplan los tiempos exigidos. Conviene ejecutar y registrar la sugerencia local y el informe anual con el volumen requerido, especificando dispositivo, versión y resultado. Así se pueden identificar cuellos de botella y contrastar los objetivos de aceptación.

**Prioridad alta — completar verificaciones de extremo a extremo.** Deben documentarse la sincronización entre dos instalaciones con bases aisladas, ambos órdenes, repetición y conflictos, junto con la auditoría de red y los casos de respaldo. También corresponde comprobar los instaladores en equipos limpios y la conservación del libro al actualizar. Son requisitos pendientes de evidencia completa; las pruebas de repositorio y la ejecución sin Wi-Fi no acreditan toda la demostración.

**Prioridad media — acordar y probar empates de redondeo.** La implementación de patrimonio usa round_dp y la versión local de la biblioteca aplica redondeo al par en los puntos medios. Conviene registrar la política aceptada y añadir casos de empate positivos y negativos. Esto aclara un comportamiento financiero; la prioridad es media porque ya existen pruebas de tasa inversa y suma antes del redondeo.

## Gestión de configuración y reproducibilidad

**Prioridad alta — unificar la instalación de dependencias.** Tauri ejecuta pnpm, mientras CI instala con npm, y los archivos lock JavaScript examinados no contienen la misma resolución de gráficas. El Cargo.lock disponible en el entorno de revisión no está versionado. Definir un flujo reproducible por componente, alinear el lock con CI y decidir una política para Cargo permitiría reconstruir con dependencias conocidas. La prioridad es alta porque afecta compilaciones, pruebas y artefactos.

**Prioridad alta — verificar los artefactos de entrega.** La configuración de Tauri no demuestra que los instaladores estén publicados ni funcionen. Conviene registrar commit, etiqueta, sumas de verificación, licencia y avisos de terceros, y comprobar instalación y actualización en cada plataforma requerida. Esto proporciona trazabilidad entre código y producto y responde a criterios de aceptación de la Entrega 10.

## Organización y proceso de desarrollo

**Prioridad media — mantener una matriz de trazabilidad y evidencia.** Asociar cada requisito con su caso de uso, decisión, prueba y resultado ayudaría a distinguir implementación y validación ejecutada. Registrar versión, entorno y limitaciones facilitaría la revisión y la presentación final.

**Prioridad media — acordar contratos e integración antes de combinar cambios.** La evolución y reversión de componentes de sincronización muestra la utilidad de definir fronteras y criterios de integración antes de modificar módulos comunes. Cambios pequeños, revisión de PR y actualización de las ADR reducen el costo de resolver incompatibilidades y conservan su contexto histórico.
