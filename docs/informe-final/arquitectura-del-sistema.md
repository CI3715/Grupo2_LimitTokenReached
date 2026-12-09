# 3. Arquitectura del sistema

Cuentas Claras organiza sus responsabilidades en torno a un libro financiero local y un subsistema de colaboración. La interfaz presenta casos de uso al usuario, el núcleo local aplica reglas y conserva la información personal, y el servidor gestiona identidad y datos compartidos. Esta descomposición sigue la orientación de las ADR [004](../adr/004-arquitectura-hexagonal.md), [005](../adr/005-local-first-event-sourcing.md) y [016](../adr/016-separacion-local-compartido.md).

## 3.1. Arquitectura hexagonal y dependencias

El núcleo de la aplicación se divide en `app/crates/dominio` y `app/crates/aplicacion`. El primero define conceptos y reglas, como `EventoLibro` y la evaluación de una fusión. El segundo coordina casos de uso y declara puertos en `aplicacion/src/puertos.rs`, entre ellos `RepositorioEventos`, `RepositorioCuentas`, `ClienteSocial` y `TransporteSincronizacion`. El crate de aplicación depende además de `contrato` y `division`; esta relación concreta forma parte de la implementación.

La infraestructura implementa dichos puertos con SQLite, HTTP, cifrado y transporte de archivos. Los comandos Tauri actúan como frontera de entrada y enlazan esas implementaciones con los casos de uso. Así, las decisiones de almacenamiento y transporte quedan encapsuladas detrás de interfaces, lo que reduce el acoplamiento de la coordinación de negocio con tecnologías externas.

El servidor aplica una separación análoga entre `dominio`, `aplicacion`, `infraestructura` y `app`. Sus contratos de capas están expresados en `servidor/pyproject.toml` para import-linter. Esta regla es un mecanismo de comprobación de dependencias, no una prueba de que todos los aspectos del sistema estén desacoplados.

## 3.2. Organización del repositorio y casos de uso

El repositorio reúne `app/`, `servidor/`, `docs/`, `qa/` y `scripts/`. En `app/src`, Next.js implementa pantallas, servicios y componentes; `app/src-tauri` registra comandos y configura la aplicación nativa. Los crates Rust contienen dominio, aplicación, contratos, división e infraestructura. El servidor agrupa rutas HTTP, modelos y servicios Python; `docs/adr` conserva las decisiones y `qa/` reúne material de verificación. Esta organización facilita versionar contratos y cambios relacionados en un mismo historial, como describe la [ADR-002](../adr/002-organizacion-repositorio.md).

Un caso de uso comienza en una frontera. Por ejemplo, los servicios de `app/src/services/informes.ts` invocan comandos Tauri y `app/src-tauri/src/comandos/informes.rs` conecta esas solicitudes con `app/crates/aplicacion/src/casos_uso/informes.rs`. La interfaz representa los resultados con `app/src/components/informes/ReportCharts.tsx`. El cálculo y la presentación mantienen responsabilidades distintas.

## 3.3. Entidades, fronteras y controles

En términos del modelo de análisis, `EventoLibro` en `app/crates/dominio/src/libro.rs` es un ejemplo de objeto **entidad**: representa un hecho del libro con identidad y contenido. En el servidor, `Usuario`, definido en `servidor/src/cuentas_claras/dominio/usuario.py`, es otra entidad del dominio. En cambio, `GastoDB` y `ParteGastoDB`, de `servidor/src/cuentas_claras/infraestructura/modelos_sociales.py`, son modelos de persistencia SQLAlchemy para gastos compartidos y participaciones; representan tablas y no son las entidades del modelo de análisis.

Las pantallas React, los comandos Tauri y las rutas HTTP son objetos o mecanismos de **frontera**. Reciben solicitudes y transforman datos entre el usuario o la red y la aplicación. Los DTO de `app/crates/contrato` y `servidor/src/cuentas_claras/contrato` expresan datos intercambiados sin exigir que la interfaz conozca la representación de las tablas.

Como **controles**, `sincronizar_cambios::ejecutar` coordina la recepción y aplicación de cambios grupales, mientras que `ServicioRegistroGasto.registrar`, en `servidor/src/cuentas_claras/aplicacion/servicios_gastos_sociales.py`, coordina el registro de un gasto. La clasificación describe la responsabilidad principal de estos elementos; una función concreta puede colaborar con varias responsabilidades técnicas.

## 3.4. Contextos y separación de información

El contexto personal comprende cuentas, movimientos, categorías, tasas y presupuestos del perfil local. El contexto compartido comprende usuarios, amistades, grupos, gastos y participaciones gestionados por el servidor. Los casos de uso locales persisten el libro en SQLite sin requerir una sesión para cada operación personal.

La frontera entre ambos contextos aparece cuando el cliente consulta cambios grupales y aplica localmente la participación correspondiente. El puerto `ClienteSocial` y su adaptador HTTP en `app/crates/infraestructura/src/social_http.rs` realizan esa comunicación. El servidor almacena datos necesarios para el reparto compartido; el libro personal, las cuentas y sus saldos locales mantienen una responsabilidad distinta. Esta separación concreta apoya la privacidad prevista por la [ADR-016](../adr/016-separacion-local-compartido.md), sin que la descripción arquitectónica sustituya una auditoría completa de tráfico.

## 3.5. Libro de eventos y reconstrucción

El libro representa cambios mediante eventos con identificador, tipo, fecha, dispositivo y datos canónicos. La función `evaluar_fusion_lote`, en `dominio/src/libro.rs`, compara eventos y distingue duplicados de conflictos de contenido. El repositorio `RepositorioEventosSqlite` guarda y fusiona lotes en SQLite. Su función `reconstruir_en_tx`, en `infraestructura/src/repositorio_eventos_sqlite.rs`, reconstruye proyecciones de entidades como cuentas, movimientos, categorías, tasas y presupuestos dentro de una transacción.

Las proyecciones facilitan consultas sin que la interfaz tenga que interpretar el historial completo. El registro de eventos y la reconstrucción proporcionan trazabilidad y una base para fusionar libros, a cambio de mantener reglas explícitas de orden y proyección. El formato de intercambio está descrito en [formato-exportacion.md](../formato-exportacion.md).

## 3.6. Sincronización grupal y sincronización personal

La sincronización **grupal** usa el servidor. `sincronizar_cambios::ejecutar` solicita lotes mediante `ClienteSocial`, consulta el cursor local, identifica eventos ya aplicados y prepara movimientos o participaciones pendientes. `RepositorioSincronizacion` aplica el plan y el nuevo cursor de forma transaccional. El adaptador HTTP consulta `/cambios`; en el servidor, la ruta correspondiente está en `app/rutas/social.py` y utiliza los modelos de cambios sociales. El propósito es reflejar en el dispositivo la participación del usuario en datos compartidos.

La sincronización **personal** intercambia eventos del libro entre dispositivos a través de una carpeta o un repositorio Git elegido por el usuario. `sincronizar_libro::ejecutar` lee lotes mediante `TransporteSincronizacion`, los descifra y deserializa, fusiona los eventos y publica los que faltan en el destino. `TransporteCarpeta` y `TransporteGit` implementan ese puerto; Git utiliza el ejecutable del sistema y su gestor de credenciales. Los comandos `sincronizar_carpeta_libro` y `sincronizar_git_libro` exponen ambos caminos a la interfaz. El servidor de gastos compartidos no es el destino de ese libro personal.

## 3.7. Patrones y decisiones de diseño

| Patrón                             | Problema y solución implementada                                                                                                                                                                 | Ubicación y beneficio                                                                                                                                 |
| ---------------------------------- | ------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------ | ----------------------------------------------------------------------------------------------------------------------------------------------------- |
| Puertos y adaptadores              | Los casos de uso requieren persistencia, reloj y servicios externos sin codificar una tecnología concreta. Se definen traits y se suministran implementaciones.                                  | `aplicacion/src/puertos.rs` y `infraestructura/src`. Mejora la sustitución de adaptadores y el aislamiento en pruebas.                                |
| Repositorio                        | Las operaciones del dominio necesitan acceder a cuentas y eventos sin construir consultas SQL en cada caso de uso.                                                                               | `RepositorioCuentas` y `RepositorioEventos`, con implementaciones SQLite. Encapsula el acceso y concentra las operaciones de persistencia.            |
| DTO                                | Las fronteras necesitan intercambiar datos estables sin exponer directamente estructuras de persistencia.                                                                                        | `app/crates/contrato` y contratos Python. Facilita validar y adaptar la representación de entrada y salida.                                           |
| Registro de eventos y proyecciones | El historial debe conservar hechos y permitir reconstruir el estado consultable.                                                                                                                 | `EventoLibro`, `RepositorioEventosSqlite` y `reconstruir_en_tx`. Aporta trazabilidad y reconstrucción, con coste de mantener proyectores.             |
| Idempotencia                       | Un reintento o una entrega repetida puede producir duplicados. El sistema compara identificadores y contenido antes de fusionar, y el servidor conserva información de idempotencia para gastos. | `evaluar_fusion_lote` y `IdempotenciaGastoDB`. Reduce efectos duplicados ante reintentos sin convertir una colisión de contenido en duplicado válido. |

Las pruebas de contratos, repositorios y flujos, junto con CI y las ADR, apoyan la gestión de calidad y de configuración. Cada nivel de prueba tiene un alcance: una prueba de un adaptador aislado no demuestra por sí sola el funcionamiento de la aplicación instalada en todas las plataformas.

## 3.8. Diagramas C4

Los diagramas presentan las relaciones principales del código revisado. Las flechas indican solicitudes o intercambio de datos y no implican que exista un despliegue de producción verificado.

### Nivel 1. Contexto

```mermaid
flowchart LR
    Usuario["Persona usuaria"] -->|"Gestiona finanzas y gastos"| Sistema["Cuentas Claras: cliente y servidor"]
    Sistema -->|"Lotes cifrados del libro personal"| Destino["Carpeta compartida o Git privado"]
```

### Nivel 2. Contenedores

```mermaid
flowchart LR
    Usuario["Persona usuaria"] --> UI["Interfaz Next.js / React"]
    subgraph Dispositivo["Dispositivo del usuario"]
        UI -->|"IPC invoke"| Tauri["Comandos Tauri y núcleo Rust"]
        Tauri -->|"Repositorios"| Local[("SQLite local")]
        Tauri -->|"Archivos cifrados"| Carpeta["Carpeta elegida"]
        Tauri -->|"CLI Git"| Git["Repositorio Git elegido"]
    end
    Tauri -->|"HTTP, sesión y cambios"| API["API FastAPI"]
    API -->|"SQLAlchemy"| BD[("Base de datos del servidor")]
```

La base del servidor puede configurarse mediante `DATABASE_URL`; el código contempla SQLite para desarrollo y el CI utiliza PostgreSQL.

### Nivel 3. Componentes de la aplicación cliente

```mermaid
flowchart LR
    Vista["Pantallas y servicios React"] -->|"invoke"| Cmd["Comandos Tauri"]
    Cmd --> Casos["Casos de uso Rust"]
    Casos --> Dominio["Dominio y reglas del libro"]
    Casos --> Puertos["Puertos de aplicación"]
    SQLite["Repositorios SQLite"] -.->|"implementan"| Puertos
    HTTP["Cliente social HTTP"] -.->|"implementa"| Puertos
    Transporte["Transportes carpeta / Git"] -.->|"implementan"| Puertos
    Cifrado["Cifrador y serializador"] -.->|"implementan"| Puertos
    SQLite --> BD[("SQLite local")]
    HTTP --> API["API del servidor"]
    Transporte --> Destino["Carpeta o repositorio Git"]
```

La composición en Tauri conecta las implementaciones concretas con los puertos. Las flechas punteadas indican implementación de interfaces.

### Nivel 3. Componentes del servidor

```mermaid
flowchart LR
    Cliente["Cliente HTTP"] --> Rutas["Rutas FastAPI"]
    Rutas --> Servicio["ServicioRegistroGasto"]
    Servicio --> Reglas["Reglas de gasto compartido"]
    Servicio --> Puerto["RepositorioGastosCompartidos"]
    Repo["RepositorioGastosSqlAlchemy"] -.->|"implementa"| Puerto
    Repo --> Modelos["Modelos SQLAlchemy"]
    Modelos --> BD[("Base de datos del servidor")]
    Rutas --> Social["Ruta de cambios sociales"]
    Social --> Modelos
```

El diagrama muestra el registro de gastos mediante el servicio y el repositorio, y el acceso de las rutas sociales a los modelos de cambios. Estas rutas representan ejemplos de componentes del servidor, no un inventario de todos sus endpoints.
