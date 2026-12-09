# ADR-018: PostgreSQL y migraciones del servidor

**Fecha:** 2026-12-08  
**Estado:** Aceptado  
**Decisores:** Grupo 2, Secc. 1 – LimitTokenReached  
**Etiquetas:** infraestructura, servidor, PostgreSQL, migraciones

## Contexto

El servidor admite `DATABASE_URL` y el alojamiento desplegado usa una base
externa. El esquema se crea actualmente al arrancar con `create_all`, lo que no
versiona cambios ni permite aplicar alteraciones incrementales. La aplicación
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

- Los despliegues externos prueban el mismo motor que usan en producción.
- Los equipos pueden continuar desarrollando localmente sin instalar
  PostgreSQL.
- Las migraciones requieren revisión y validación de compatibilidad antes del
  despliegue; no se ejecutan pruebas destructivas contra bases desplegadas.
