# 4. Bases de datos

Cuentas Claras separa el almacenamiento del libro personal en el dispositivo del almacenamiento de identidad y datos compartidos del servidor. Los repositorios encapsulan el acceso y permiten que los casos de uso dependan de puertos, mientras las transacciones, claves y restricciones preservan integridad. Esta separación concentra cada responsabilidad en su subsistema y reduce el acoplamiento entre la operación personal y la disponibilidad del servidor ([ADR-005](../adr/005-local-first-event-sourcing.md), [ADR-016](../adr/016-separacion-local-compartido.md) y [ADR-018](../adr/018-base-datos-postgresql-migraciones.md)).

La siguiente descripción corresponde al esquema creado desde cero con las 21 migraciones locales y la revisión inicial de Alembic de la revisión `e4f0efc`. Para contrastar se aplicaron las migraciones en bases SQLite temporales aisladas y se inspeccionaron columnas, claves e índices. Una base preexistente puede diferir: la migración Alembic inicial crea tablas ausentes y no altera automáticamente todas las ya existentes. No se inspeccionó una base de producción.

**Lectura de las tablas:** PK es clave primaria; FK, clave foránea declarada; U, unicidad; NN, no nulo. `TEXT`, `INTEGER`, `VARCHAR`, `DATE`, `DATETIME` y `BOOLEAN` indican tipos declarados; SQLite usa afinidad de tipos. Los índices automáticos de PK y unicidad se expresan como restricciones, no se enumeran por su nombre interno. Se incluyen los campos de cada tabla para hacer visibles las claves y los tipos.

## 4.1. Base local SQLite

El registro `eventos` es el libro de hechos. Las tablas de cuentas, movimientos, categorías, tasas y presupuestos actúan como proyecciones o datos de consulta. Otras tablas guardan perfiles, decisiones y sincronización operativa. Los montos enteros de cuenta, movimiento, ajuste, presupuesto y partes pendientes usan escala 10⁸; `tasas.valor` se conserva como texto decimal. Las fechas declaradas como `TEXT` se interpretan según su formato en los repositorios.

| Tabla y propósito                                                           | Campos y tipos                                                                                                                                                                                                                                        | Claves, restricciones y relaciones                                                                                                                                                                                                                                                                                   |
| --------------------------------------------------------------------------- | ----------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- | -------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| `ajuste` — Proyección de correcciones                                       | `id` TEXT, `movimiento_original_id` TEXT NN, `cuenta_id` TEXT NN, `tipo_original` TEXT NN, `variacion_monto` INTEGER NN, `fecha` TEXT, `orden` INTEGER NN                                                                                             | PK id; FK `cuenta_id` → `cuenta.id`; FK `movimiento_original_id` → `movimiento.id`; índice `idx_ajuste_original_orden` (movimiento_original_id, orden); índice `idx_ajuste_cuenta_fecha` (cuenta_id, fecha); incluye CHECK en migración.                                                                             |
| `categoria` — Catálogo y jerarquía proyectada                               | `id` TEXT, `nombre` TEXT NN, `padre_id` TEXT, `archivada` INTEGER NN, `tipo` TEXT NN, `creada_en` TEXT NN                                                                                                                                             | PK id; FK `padre_id` → `categoria.id`; índice `idx_categoria_tipo_padre_archivada_nombre` (tipo, padre_id, archivada, lower(trim(nombre))); incluye CHECK en migración.                                                                                                                                              |
| `categoria_por_grupo` — Categoría elegida por perfil y grupo                | `perfil_id` TEXT NN, `grupo_id` TEXT NN, `categoria_id` TEXT NN, `actualizada_en` TEXT NN                                                                                                                                                             | PK perfil_id, grupo_id; FK `categoria_id` → `categoria.id`; FK `perfil_id` → `perfiles_locales.id`.                                                                                                                                                                                                                  |
| `categoria_propietario` — Asignación de categoría a perfil                  | `categoria_id` TEXT, `perfil_id` TEXT NN                                                                                                                                                                                                              | PK categoria_id; FK `perfil_id` → `perfiles_locales.id`.                                                                                                                                                                                                                                                             |
| `cola_gastos_grupo` — Cola de gastos pendientes de envío                    | `idempotency_key` TEXT, `perfil_id` TEXT NN, `grupo_id` TEXT NN, `moneda` TEXT NN, `datos_json` TEXT NN, `estado` TEXT NN, `motivo` TEXT, `orden` INTEGER NN, `creado_en` TEXT NN                                                                     | PK idempotency_key; FK `perfil_id` → `perfiles_locales.id`; índice `idx_cola_gastos_perfil_orden` (perfil_id, orden); incluye CHECK en migración.                                                                                                                                                                    |
| `cuenta` — Proyección de cuentas y saldo                                    | `id` TEXT, `nombre` TEXT NN, `tipo` TEXT NN, `moneda_codigo` TEXT NN, `saldo` INTEGER NN, `creada_en` TEXT NN, `activa` INTEGER NN                                                                                                                    | PK id; FK `moneda_codigo` → `moneda.codigo`; incluye CHECK en migración.                                                                                                                                                                                                                                             |
| `cuenta_por_grupo` — Cuenta elegida por perfil y grupo                      | `perfil_id` TEXT NN, `grupo_id` TEXT NN, `cuenta_id` TEXT NN, `moneda` TEXT NN, `actualizada_en` TEXT NN                                                                                                                                              | PK perfil_id, grupo_id; FK `cuenta_id` → `cuenta.id`; FK `perfil_id` → `perfiles_locales.id`.                                                                                                                                                                                                                        |
| `cuenta_propietario` — Asignación de cuenta a perfil                        | `cuenta_id` TEXT, `perfil_id` TEXT NN                                                                                                                                                                                                                 | PK cuenta_id; FK `perfil_id` → `perfiles_locales.id`.                                                                                                                                                                                                                                                                |
| `decisiones_migracion_perfil` — Resultado de migración de cuentas de perfil | `perfil_id` TEXT, `resultado` TEXT NN                                                                                                                                                                                                                 | PK perfil_id; FK `perfil_id` → `perfiles_locales.id`; incluye CHECK en migración.                                                                                                                                                                                                                                    |
| `evento_perfil` — Asignación de evento a perfil                             | `evento_id` TEXT, `perfil_id` TEXT NN                                                                                                                                                                                                                 | PK evento_id; FK `perfil_id` → `perfiles_locales.id`.                                                                                                                                                                                                                                                                |
| `eventos` — Registro inmutable del libro                                    | `seq` INTEGER, `id` TEXT NN, `tipo` TEXT NN, `registrado_en` TEXT NN, `dispositivo` TEXT NN, `datos` TEXT NN                                                                                                                                          | PK seq; índice `idx_eventos_orden_determinista` (registrado_en, dispositivo, id); U id; incluye CHECK en migración.                                                                                                                                                                                                  |
| `eventos_grupo_aplicados` — Registro de eventos sociales aplicados          | `id_evento` TEXT, `movimiento_id` TEXT NN, `aplicado_en` TEXT NN                                                                                                                                                                                      | PK id_evento; FK `movimiento_id` → `movimiento.id`.                                                                                                                                                                                                                                                                  |
| `meta` — Metadatos generales del dispositivo y perfil                       | `clave` TEXT, `valor` TEXT NN                                                                                                                                                                                                                         | PK clave.                                                                                                                                                                                                                                                                                                            |
| `moneda` — Catálogo de monedas                                              | `codigo` TEXT, `nombre` TEXT NN, `simbolo` TEXT NN, `decimales` INTEGER NN                                                                                                                                                                            | PK codigo; incluye CHECK en migración.                                                                                                                                                                                                                                                                               |
| `movimiento` — Proyección de ingresos y gastos                              | `id` TEXT, `cuenta_id` TEXT NN, `tipo` TEXT NN, `monto` INTEGER NN, `fecha` TEXT NN, `categoria_id` TEXT NN, `nota` TEXT                                                                                                                              | PK id; FK `categoria_id` → `categoria.id`; FK `cuenta_id` → `cuenta.id`; índice `idx_movimiento_cuenta_fecha` (cuenta_id, fecha); incluye CHECK en migración.                                                                                                                                                        |
| `movimiento_grupo` — Vínculo entre movimiento local y gasto compartido      | `movimiento_id` TEXT, `id_evento` TEXT NN, `grupo_id` TEXT NN, `gasto_id` TEXT NN, `concepto_grupo` TEXT NN, `moneda` TEXT NN                                                                                                                         | PK movimiento_id; FK `movimiento_id` → `movimiento.id`; U id_evento.                                                                                                                                                                                                                                                 |
| `partes_grupo_pendientes` — Partes recibidas a la espera de aplicación      | `perfil_id` TEXT NN, `id_evento` TEXT NN, `grupo_id` TEXT NN, `gasto_id` TEXT NN, `concepto` TEXT NN, `fecha` TEXT NN, `moneda` TEXT NN, `monto_parte` INTEGER NN, `incluye_redondeo` INTEGER NN, `posicion_cursor` INTEGER NN, `recibido_en` TEXT NN | PK perfil_id, id_evento; FK `perfil_id` → `perfiles_locales.id`; índice `idx_partes_grupo_pendientes_perfil` (perfil_id, grupo_id, posicion_cursor); incluye CHECK en migración.                                                                                                                                     |
| `perfiles_locales` — Perfiles e identidad local                             | `id` TEXT, `usuario_auth_id` TEXT, `creado_en` TEXT NN, `correo` TEXT, `nombre_usuario` TEXT, `nombre_visible` TEXT, `fecha_alta` TEXT, `hash_contrasena` TEXT, `actualizado_en` TEXT                                                                 | PK id; índice único `idx_perfiles_locales_correo` (lower(correo)) WHERE correo IS NOT NULL; U usuario_auth_id.                                                                                                                                                                                                       |
| `presupuesto_evento` — Proyección de definiciones y bajas de presupuesto    | `evento_id` TEXT, `perfil_id` TEXT NN, `categoria_id` TEXT NN, `mes` TEXT NN, `accion` TEXT NN, `limite` INTEGER, `umbral_porcentaje` INTEGER, `moneda_base` TEXT, `registrado_en` TEXT NN, `dispositivo` TEXT NN                                     | PK evento_id; FK `moneda_base` → `moneda.codigo`; FK `categoria_id` → `categoria.id`; FK `perfil_id` → `perfiles_locales.id`; FK `evento_id` → `eventos.id`; índice `idx_presupuesto_evento_perfil_categoria_mes` (perfil_id, categoria_id, mes, registrado_en, dispositivo, evento_id); incluye CHECK en migración. |
| `revision_cuentas_default` — Estado de revisión de cuentas del perfil       | `perfil_id` TEXT, `revisada_en` TEXT NN, `resultado` TEXT NN                                                                                                                                                                                          | PK perfil_id; FK `perfil_id` → `perfiles_locales.id`; incluye CHECK en migración.                                                                                                                                                                                                                                    |
| `sincronizacion_grupo_meta` — Cursores y metadatos de sincronización        | `clave` TEXT, `valor` TEXT NN                                                                                                                                                                                                                         | PK clave.                                                                                                                                                                                                                                                                                                            |
| `tasas` — Historial proyectado de tasas                                     | `tasa_id` INTEGER NN, `moneda_entrada` TEXT NN, `moneda_salida` TEXT NN, `valor` TEXT NN, `fecha` TEXT NN, `fuente` TEXT NN, `eliminada` INTEGER NN                                                                                                   | PK tasa_id; FK `moneda_salida` → `moneda.codigo`; FK `moneda_entrada` → `moneda.codigo`; índice `idx_tasas_par_fecha` (moneda_entrada, moneda_salida, fecha); incluye CHECK en migración.                                                                                                                            |

Las relaciones `cuenta_propietario.cuenta_id` → `cuenta.id`, `categoria_propietario.categoria_id` → `categoria.id` y `evento_perfil.evento_id` → `eventos.id` son **lógicas**, utilizadas por los repositorios, pero no están declaradas como FK en estas tablas. Los identificadores de grupo y gasto en tablas locales identifican recursos remotos, sin FK hacia la base del servidor. `eventos` tiene un identificador único y triggers que rechazan UPDATE y DELETE. `presupuesto_evento` restringe acción y datos de definición o eliminación. Los índices concretos y las restricciones completas están en `app/crates/infraestructura/migrations/`.

### Diagrama entidad-relación local

El diagrama muestra únicamente FK declaradas. Cuando varias FK unen el mismo par de tablas, cada etiqueta identifica la columna. La cardinalidad indica que cada fila hija puede referir a una fila padre; no implica obligatoriedad para el lado padre. `moneda_base` y `categoria.padre_id` son anulables.

```mermaid
erDiagram
    ajuste {
        text id PK
    }
    categoria {
        text id PK
    }
    categoria_por_grupo {
        text perfil_id PK
        text grupo_id PK
    }
    categoria_propietario {
        text categoria_id PK
    }
    cola_gastos_grupo {
        text idempotency_key PK
    }
    cuenta {
        text id PK
    }
    cuenta_por_grupo {
        text perfil_id PK
        text grupo_id PK
    }
    cuenta_propietario {
        text cuenta_id PK
    }
    decisiones_migracion_perfil {
        text perfil_id PK
    }
    evento_perfil {
        text evento_id PK
    }
    eventos {
        integer seq PK
    }
    eventos_grupo_aplicados {
        text id_evento PK
    }
    meta {
        text clave PK
    }
    moneda {
        text codigo PK
    }
    movimiento {
        text id PK
    }
    movimiento_grupo {
        text movimiento_id PK
    }
    partes_grupo_pendientes {
        text perfil_id PK
        text id_evento PK
    }
    perfiles_locales {
        text id PK
    }
    presupuesto_evento {
        text evento_id PK
    }
    revision_cuentas_default {
        text perfil_id PK
    }
    sincronizacion_grupo_meta {
        text clave PK
    }
    tasas {
        integer tasa_id PK
    }
    cuenta ||--o{ ajuste : "cuenta_id"
    movimiento ||--o{ ajuste : "movimiento_original_id"
    categoria o|--o{ categoria : "padre_id"
    categoria ||--o{ categoria_por_grupo : "categoria_id"
    perfiles_locales ||--o{ categoria_por_grupo : "perfil_id"
    perfiles_locales ||--o{ categoria_propietario : "perfil_id"
    perfiles_locales ||--o{ cola_gastos_grupo : "perfil_id"
    moneda ||--o{ cuenta : "moneda_codigo"
    cuenta ||--o{ cuenta_por_grupo : "cuenta_id"
    perfiles_locales ||--o{ cuenta_por_grupo : "perfil_id"
    perfiles_locales ||--o{ cuenta_propietario : "perfil_id"
    perfiles_locales o|--o| decisiones_migracion_perfil : "perfil_id"
    perfiles_locales ||--o{ evento_perfil : "perfil_id"
    movimiento ||--o{ eventos_grupo_aplicados : "movimiento_id"
    categoria ||--o{ movimiento : "categoria_id"
    cuenta ||--o{ movimiento : "cuenta_id"
    movimiento o|--o| movimiento_grupo : "movimiento_id"
    perfiles_locales ||--o{ partes_grupo_pendientes : "perfil_id"
    moneda o|--o{ presupuesto_evento : "moneda_base"
    categoria ||--o{ presupuesto_evento : "categoria_id"
    perfiles_locales ||--o{ presupuesto_evento : "perfil_id"
    eventos o|--o| presupuesto_evento : "evento_id"
    perfiles_locales o|--o| revision_cuentas_default : "perfil_id"
    moneda ||--o{ tasas : "moneda_salida"
    moneda ||--o{ tasas : "moneda_entrada"
```

## 4.2. Base del servidor

El servidor usa SQLAlchemy y Alembic; `DATABASE_URL` permite seleccionar la base y el entorno de desarrollo contempla SQLite. La ADR 018 establece PostgreSQL como referencia para despliegue, sin que esta revisión confirme una instancia desplegada. Los tipos de la tabla siguiente son los declarados por SQLAlchemy/Alembic; su representación física depende del motor.

| Tabla y propósito                                          | Campos y tipos                                                                                                                                                                                                                                                                                                 | Claves, restricciones y relaciones                                                                                                                                                                                                                                                 |
| ---------------------------------------------------------- | -------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- | ---------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| `amistades` — Solicitudes y relaciones de amistad          | `id` VARCHAR(36) NN, `emisor_id` VARCHAR(36) NN, `destinatario_id` VARCHAR(36) NN, `estado` VARCHAR(16) NN, `creada_en` DATETIME NN                                                                                                                                                                            | PK id; FK `destinatario_id` → `usuarios.id`; FK `emisor_id` → `usuarios.id`; índice `ix_amistades_destinatario_id` (destinatario_id); índice `ix_amistades_emisor_id` (emisor_id); índice `ix_amistades_estado` (estado).                                                          |
| `cursores_cambios` — Posición por usuario                  | `usuario_id` VARCHAR(36) NN, `posicion` INTEGER NN                                                                                                                                                                                                                                                             | PK usuario_id; FK `usuario_id` → `usuarios.id`; U usuario_id.                                                                                                                                                                                                                      |
| `eventos_cambio` — Registro de cambios para sincronización | `id` VARCHAR(36) NN, `usuario_id` VARCHAR(36) NN, `posicion` INTEGER NN, `grupo_id` VARCHAR(36) NN, `gasto_id` VARCHAR(36) NN, `tipo` VARCHAR(64) NN, `concepto` VARCHAR(200) NN, `fecha` DATE NN, `moneda` VARCHAR(3) NN, `monto_centimos` INTEGER NN, `incluye_redondeo` BOOLEAN NN, `creado_en` DATETIME NN | PK id; FK `gasto_id` → `gastos.id`; FK `grupo_id` → `grupos.id`; FK `usuario_id` → `usuarios.id`; U usuario_id, posicion; índice `ix_eventos_cambio_gasto_id` (gasto_id); índice `ix_eventos_cambio_grupo_id` (grupo_id); índice `ix_eventos_cambio_usuario_id` (usuario_id).      |
| `gastos` — Cabecera del gasto grupal                       | `id` VARCHAR(36) NN, `grupo_id` VARCHAR(36) NN, `concepto` VARCHAR(200) NN, `monto_centimos` INTEGER NN, `fecha` DATE NN, `pagador_id` VARCHAR(36) NN, `regla` VARCHAR(16) NN, `creado_en` DATETIME NN                                                                                                         | PK id; FK `grupo_id` → `grupos.id`; FK `pagador_id` → `usuarios.id`; índice `ix_gastos_grupo_id` (grupo_id).                                                                                                                                                                       |
| `grupos` — Definición de grupo y creador                   | `id` VARCHAR(36) NN, `nombre` VARCHAR(120) NN, `descripcion` VARCHAR(1000), `moneda` VARCHAR(3) NN, `actividad` VARCHAR(200), `creador_id` VARCHAR(36) NN, `creado_en` DATETIME NN                                                                                                                             | PK id; FK `creador_id` → `usuarios.id`.                                                                                                                                                                                                                                            |
| `idempotencia_gastos` — Clave y huella de reintentos       | `clave` VARCHAR(36) NN, `usuario_id` VARCHAR(36) NN, `grupo_id` VARCHAR(36) NN, `gasto_id` VARCHAR(36) NN, `huella_datos` VARCHAR(64) NN, `creada_en` DATETIME NN                                                                                                                                              | PK clave; FK `gasto_id` → `gastos.id`; FK `grupo_id` → `grupos.id`; FK `usuario_id` → `usuarios.id`; U clave; índice `ix_idempotencia_gastos_usuario_id` (usuario_id).                                                                                                             |
| `miembros_grupo` — Membresías, roles y estado              | `id` VARCHAR(36) NN, `grupo_id` VARCHAR(36) NN, `usuario_id` VARCHAR(36) NN, `rol` VARCHAR(16) NN, `estado` VARCHAR(16) NN, `invitado_por_id` VARCHAR(36) NN, `creada_en` DATETIME NN                                                                                                                          | PK id; FK `grupo_id` → `grupos.id`; FK `invitado_por_id` → `usuarios.id`; FK `usuario_id` → `usuarios.id`; U grupo_id, usuario_id; índice `ix_miembros_grupo_estado` (estado); índice `ix_miembros_grupo_grupo_id` (grupo_id); índice `ix_miembros_grupo_usuario_id` (usuario_id). |
| `partes_gasto` — Participaciones y residuo                 | `id` VARCHAR(36) NN, `gasto_id` VARCHAR(36) NN, `usuario_id` VARCHAR(36) NN, `monto_centimos` INTEGER NN, `recibio_residuo` BOOLEAN NN                                                                                                                                                                         | PK id; FK `gasto_id` → `gastos.id`; FK `usuario_id` → `usuarios.id`; U gasto_id, usuario_id; índice `ix_partes_gasto_gasto_id` (gasto_id); índice `ix_partes_gasto_usuario_id` (usuario_id).                                                                                       |
| `usuarios` — Identidad y hash de contraseña                | `id` VARCHAR(36) NN, `nombre_usuario` VARCHAR(30) NN, `nombre_visible` VARCHAR(120) NN, `correo` VARCHAR(320) NN, `hash_contrasena` VARCHAR(255) NN, `fecha_alta` DATETIME NN                                                                                                                                  | PK id; U nombre_usuario; U correo.                                                                                                                                                                                                                                                 |
| `alembic_version` — control de migraciones                 | `version_num` VARCHAR(32) NN                                                                                                                                                                                                                                                                                   | PK `version_num`; tabla de Alembic, no modelo de negocio.                                                                                                                                                                                                                          |

En la base temporal creada desde cero por Alembic, las nueve tablas de negocio y sus nombres de columnas coinciden con los modelos SQLAlchemy inspeccionados. El catálogo temporal de SQLite también muestra las FK, unicidades e índices enumerados. La coincidencia observada no verifica todas las diferencias de tipos y semántica de PostgreSQL ni el estado de una base existente. Alembic crea `alembic_version`, que no es un modelo de negocio. Los valores `default` definidos en modelos pueden ser valores de aplicación y no equivalen necesariamente a defaults del servidor SQL; por ejemplo, el modelo define defaults para `cursores_cambios.posicion` y `eventos_cambio.tipo`, mientras la revisión inicial no declara server defaults. La migración inicial evita recrear tablas existentes y su `downgrade` no está implementado.

### Diagrama entidad-relación del servidor

Se representan las FK de los modelos y de la migración inicial. Los recursos externos al servidor no son tablas de esta base.

```mermaid
erDiagram
    amistades {
        text id PK
    }
    cursores_cambios {
        text usuario_id PK
    }
    eventos_cambio {
        text id PK
    }
    gastos {
        text id PK
    }
    grupos {
        text id PK
    }
    idempotencia_gastos {
        text clave PK
    }
    miembros_grupo {
        text id PK
    }
    partes_gasto {
        text id PK
    }
    usuarios {
        text id PK
    }
    alembic_version {
        text version_num PK
    }
    usuarios ||--o{ amistades : "destinatario_id"
    usuarios ||--o{ amistades : "emisor_id"
    usuarios ||--o| cursores_cambios : "usuario_id"
    gastos ||--o{ eventos_cambio : "gasto_id"
    grupos ||--o{ eventos_cambio : "grupo_id"
    usuarios ||--o{ eventos_cambio : "usuario_id"
    grupos ||--o{ gastos : "grupo_id"
    usuarios ||--o{ gastos : "pagador_id"
    usuarios ||--o{ grupos : "creador_id"
    gastos ||--o{ idempotencia_gastos : "gasto_id"
    grupos ||--o{ idempotencia_gastos : "grupo_id"
    usuarios ||--o{ idempotencia_gastos : "usuario_id"
    grupos ||--o{ miembros_grupo : "grupo_id"
    usuarios ||--o{ miembros_grupo : "invitado_por_id"
    usuarios ||--o{ miembros_grupo : "usuario_id"
    gastos ||--o{ partes_gasto : "gasto_id"
    usuarios ||--o{ partes_gasto : "usuario_id"
```

## 4.3. Integridad y responsabilidades

La actualización de datos relacionados requiere una unidad de trabajo: el servidor agrupa el gasto, sus partes y el registro de sincronización, y el cliente aplica lotes y cursor mediante repositorios transaccionales. Estas operaciones reducen el riesgo de estados parciales, sin sustituir las pruebas de fallo y recuperación. Los adaptadores SQLAlchemy y SQLite encapsulan el acceso frente a los casos de uso, mientras las restricciones declaradas aportan una segunda línea de control de integridad. Las relaciones lógicas sin FK dependen adicionalmente de la lógica de aplicación y deben considerarse al migrar o reconstruir datos.
