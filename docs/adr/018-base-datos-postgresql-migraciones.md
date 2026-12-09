# ADR-018: PostgreSQL y migraciones del servidor

**Fecha:** 2026-12-08  
**Estado:** Aceptado  
**Decisores:** Grupo 2, Secc. 1 – LimitTokenReached  
**Etiquetas:** infraestructura, servidor, PostgreSQL, migraciones

## Contexto

Al formular esta decisión se identificó la necesidad de una base externa configurable mediante `DATABASE_URL` y de migraciones versionadas para sustituir la creación inicial mediante `create_all`. La aplicación
de escritorio tiene su propia SQLite para el libro personal y no debe depender
de la base del servidor.

## Decisión

- PostgreSQL es la base de referencia para el servidor desplegado.
- SQLite sigue disponible para desarrollo local del servidor y no sustituye la
  SQLite privada del cliente.
- Alembic versiona el esquema del servidor; cada cambio futuro se agrega como
  una revisión incremental, sin recrear tablas ni borrar datos existentes.
- CI prueba la migración en PostgreSQL.
- Las tablas del servidor contienen solo autenticación y datos compartidos. El
  libro personal local no se migra ni se envía al servidor.

La revisión inicial adopta esquemas existentes de forma no destructiva y crea
los objetos ausentes. No intenta transformar columnas existentes; cualquier
cambio de estructura posterior requiere su propia revisión revisada y probada.

## Consecuencias

- El uso de PostgreSQL en CI permite probar las migraciones con el motor elegido como referencia; no acredita un despliegue de producción.
- Los equipos pueden continuar desarrollando localmente sin instalar
  PostgreSQL.
- Las migraciones requieren revisión y validación de compatibilidad antes del
  despliegue; no se ejecutan pruebas destructivas contra bases desplegadas.

## Actualización de implementación — 2026-12-09

La ADR [015](015-base-de-datos-servidor.md) queda sustituida en la elección del motor de referencia. El arranque actual llama a `aplicar_migraciones` desde `servidor/src/cuentas_claras/app/main.py`; la configuración de Alembic está en `servidor/alembic.ini` y CI ejecuta `upgrade head` contra PostgreSQL 17. No se ha verificado aquí el proveedor ni el estado del servidor desplegado.
