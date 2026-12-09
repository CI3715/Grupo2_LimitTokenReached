# ADR-014: Persistencia de cuentas de autenticación en el servidor

- **Estado:** Aceptado
- **Fecha:** 2026-11-08
- **Contexto:** Entrega 5 requiere registrar cuentas y emitir tokens, manteniendo
  la aplicación local-first.

## Decisión

En la Entrega 5 se usó SQLite mediante SQLAlchemy para usuarios de autenticación. La evolución posterior incorpora PostgreSQL como referencia para el servidor desplegado, SQLite para desarrollo y tablas sociales; véanse las ADR [015](015-base-de-datos-servidor.md) y [018](018-base-datos-postgresql-migraciones.md). En el modo SQLite, la ruta del archivo se configura con `DATABASE_PATH` y, si es
relativa, se resuelve desde la raíz del repositorio. La tabla almacena
identificador, nombre de usuario, nombre visible, correo normalizado, hash
Argon2id y fecha de alta. Las restricciones únicas de la base de datos refuerzan
la validación previa de correo y nombre de usuario.

El secreto JWT se lee desde `JWT_SECRET`; nunca se almacena en la base de datos
ni en el cliente. Los tokens vencen a los 60 minutos.

## Límites de privacidad

La base del servidor es distinta del libro SQLite de Tauri. El servidor
no recibe ni persiste cuentas financieras, movimientos, saldos o tasas. SQLite continúa disponible para desarrollo local; la evolución de persistencia está documentada en la ADR 018.

## Actualización de implementación — 2026-12-09

`servidor/src/cuentas_claras/infraestructura/seguridad_auth.py` usa Argon2 y JWT. `app/src-tauri/src/comandos/sesion.rs` usa `keyring` en plataformas no Android; en Android guarda `session.token` en el directorio privado de configuración con permisos 0600. Este archivo no implementa Android Keystore ni cifrado adicional. La persistencia depende además de la configuración de sesión del usuario.
