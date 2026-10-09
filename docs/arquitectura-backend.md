# Arquitectura técnica del servicio de telemetría

## Alcance y método

Este documento describe el estado comprobado del repositorio `TelemetryService` al 1 de octubre de 2026. El sistema es un backend en Rust 2021 con Axum 0.8, Tokio, SQLx y PostgreSQL. Expone una API REST y contiene un puerto de eventos cuya implementación actual no publica en NATS: `NatsEventBus` únicamente registra el evento en la salida estándar. No se observó caché.

La solución sigue una arquitectura hexagonal con separación inspirada en Clean Architecture y una división de comandos y consultas de tipo CQRS ligero. No constituye un microservicio plenamente desacoplado en su estado actual: consume tablas compartidas (`teachers`) y tipos del esquema institucional, y depende de un servicio externo de identidad para emitir tokens.

## 1. Justificación arquitectónica y patrones de diseño

### 1.1 Arquitectura elegida

El núcleo se organiza en cuatro zonas:

1. **Dominio**: agregado `TelemetrySession`, estados, eventos, objetos de valor y contratos de repositorio.
2. **Aplicación**: handlers de comandos y consultas, DTO, mapeadores y puertos de salida.
3. **Adaptadores de entrada**: rutas y handlers HTTP de Axum, contratos JSON y middleware de autorización.
4. **Infraestructura**: repositorios SQLx/PostgreSQL, validación JWT RS256 y adaptadores de mensajería.

La regla de dependencia predominante apunta hacia el interior: infraestructura implementa traits definidos por dominio o aplicación, y la interfaz REST invoca casos de uso. `DependencyContainer` ensambla implementaciones concretas mediante `Arc<dyn Trait>`. Esta estructura es adecuada para telemetría porque separa las reglas del ciclo de vida de una sesión de los mecanismos variables de ingestión, consulta, persistencia y publicación.

Patrones identificados:

| Patrón | Evidencia | Finalidad |
|---|---|---|
| Aggregate Root | `domain/telemetry_session/aggregate.rs` | Centraliza transiciones `ACTIVE` → `COMPLETED`/`CRASHED`, versión y eventos pendientes. |
| Repository | Traits `TelemetrySessionRepository`, `TimelineEntryRepository` y `AdminTelemetrySessionRepository` | Aísla SQLx y PostgreSQL del dominio y de los casos de uso. |
| Command/Query Handler | `application/commands` y `application/queries` | Separa escrituras operacionales de lecturas administrativas. |
| Dependency Injection | `bootstrap/dependency_container.rs` y `AppState` | Compone handlers y adaptadores sin instanciarlos dentro de la lógica de negocio. |
| Data Mapper | Mapeadores de aplicación y persistencia | Traduce agregados, modelos SQL y DTO HTTP. |
| Optimistic Locking | Columna `version` y actualización condicionada por la versión previa | Detecta escrituras concurrentes sobre una sesión. |
| Idempotent Consumer | `telemetry_event_batches.batch_id` más hash SHA-256 | Hace seguro el reintento de lotes idénticos y rechaza reutilización inconsistente. |
| Domain Events | `TelemetrySessionEvent` y puerto `EventBus` | Desacopla cambios de estado de consumidores secundarios; la publicación real está pendiente. |

### 1.2 Requisitos no funcionales

**Escalabilidad.** Axum/Tokio permite concurrencia asíncrona y SQLx usa un pool configurado con hasta diez conexiones por instancia. Las instancias HTTP no mantienen sesión local, por lo que pueden replicarse detrás de un balanceador. Los índices por docente, estado, sesión y atributos de línea de tiempo reducen el costo de consultas selectivas. El límite de 100 elementos protege las consultas administrativas. La escalabilidad de eventos todavía está limitada porque NATS no se usa efectivamente y el guardado batch inserta sus entradas una por una dentro de una transacción.

**Mantenibilidad.** Traits, módulos por caso de uso y DTO explícitos reducen el acoplamiento. La separación CQRS permite evolucionar las proyecciones administrativas sin introducir responsabilidades de lectura en el agregado. Como costo, existen rutas, controladores y estructuras heredadas duplicadas o no conectadas al arranque, lo que aumenta la carga de navegación.

**Seguridad.** Las rutas administrativas exigen JWT RS256, audiencia `authClients`, emisor `authService`, expiración y permiso configurable. La clave privada nunca reside en este servicio. Las consultas SQL parametrizadas evitan interpolación de valores de usuario. Sin embargo, las rutas de ingestión y consulta no administrativa no tienen middleware de autenticación, CORS acepta cualquier origen y los errores internos pueden exponerse literalmente; estas condiciones definen el límite de seguridad actual, no garantías futuras.

**Desempeño.** El runtime asíncrono, el pool y los índices favorecen cargas concurrentes. JSONB admite contexto y metadatos heterogéneos sin multiplicar tablas. El bloqueo optimista evita bloqueos pesimistas prolongados. El costo asumido es mayor trabajo de serialización, consultas menos tipadas sobre JSONB y escrituras batch lineales.

### 1.3 Trade-offs

| Decisión | Ventaja | Costo o riesgo asumido |
|---|---|---|
| Hexagonal/Clean | Dominio comprobable y adaptadores sustituibles | Más traits, mapeos y ensamblaje para un servicio pequeño. |
| CQRS ligero | Modelos de lectura administrativa optimizados e independientes | Duplicación de DTO y repositorios; no existe una proyección materializada separada. |
| PostgreSQL relacional + JSONB | Integridad referencial y flexibilidad de metadatos | El contrato interno del JSON no queda garantizado por el esquema SQL. |
| JWT asimétrico validado localmente | No requiere consultar al emisor en cada petición | La revocación no es inmediata salvo expiración o mecanismos externos no presentes. |
| Idempotencia por lote | Reintentos seguros frente a pérdida de respuesta | Requiere conservar `batch_id` y contenido exacto en el cliente. |
| Eventos de dominio | Punto de extensión para integración asíncrona | La implementación NATS y el procesador outbox están incompletos; hoy no hay entrega durable. |
| Esquema compartido | Permite relacionar sesiones con docentes existentes | Acopla despliegue y evolución al esquema externo. |

## 2. Dominio y estructura del código

### 2.1 Árbol anotado

```text
TelemetryService/
├── src/
│   ├── domain/                         # Modelo y reglas independientes de HTTP/SQL
│   │   ├── auth/                       # Identidad autenticada y permisos
│   │   └── telemetry_session/          # Agregado, estados, eventos y puertos de persistencia
│   ├── application/                    # Orquestación de casos de uso
│   │   ├── commands/                   # start, events, events_batch y complete
│   │   ├── queries/                    # detalle/listados operacionales y administrativos
│   │   ├── dto/ y mappers/             # Contratos internos de salida
│   │   ├── ports/                      # EventBus, repositorio administrativo, reloj y UUID
│   │   └── auth/                       # Puerto TokenValidator
│   ├── interfaces/rest/                # Adaptador HTTP de entrada
│   │   ├── routes/                     # Composición de rutas Axum
│   │   ├── handlers/                   # Conversión HTTP ↔ comandos/consultas
│   │   ├── requests/ y responses/      # Contratos JSON
│   │   ├── middlewares/                # Autorización administrativa y piezas de observabilidad
│   │   └── state/                      # Dependencias compartidas por Axum
│   ├── infrastructure/                 # Adaptadores externos
│   │   ├── auth/                       # Validador JWT RS256
│   │   ├── persistence/postgres/       # Modelos, mapeadores, repositorios y migraciones
│   │   ├── messaging/                  # NATS, in-memory y esqueleto outbox
│   │   └── observability/              # Componentes aún no integrados al arranque principal
│   ├── bootstrap/                      # Contenedor de dependencias y módulos de arranque
│   ├── shared/                         # Primitivas de dominio y observabilidad transversal
│   ├── tests/                          # Fixtures y pruebas de contrato/integración
│   └── main.rs                         # Composition root ejecutado
├── Dockerfile                          # Imagen multi-stage
├── docker-compose.yml                  # PostgreSQL, NATS y servicio
├── bd.sql / bdVersionCGP.sql           # Esquemas de referencia externos a las migraciones SQLx
└── desiciones.md                       # Registro de decisiones técnicas
```

### 2.2 Abstracciones principales

**Agregado `TelemetrySession`.** Contiene identidad de sesión, docente, definición de telemetría, origen, contexto, estado, tiempos, duración y versión. `start` crea una sesión activa y registra un evento de dominio; `complete` impide completar dos veces, calcula duración e incrementa la versión. `crash` existe en el dominio, pero no tiene endpoint conectado.

**`TimelineEntry`.** Representa un evento observado durante la sesión: tipo, instante, aplicación, URL, dominio y metadatos opcionales. Los eventos individuales y batch requieren que la sesión exista y esté activa.

**Repositorios.** `TelemetrySessionRepository` maneja el agregado; `TimelineEntryRepository` guarda eventos e implementa la transacción idempotente de lotes; `AdminTelemetrySessionRepository` ofrece lecturas paginadas que unen sesiones con docentes.

**Inyección de dependencias.** `main.rs` crea `PgPool`, `DependencyContainer`, `AppState`, `JwtRs256Validator` y `AdminAuthState`. El contenedor comparte repositorios y handlers mediante `Arc`. No se usa un framework de DI ni localizador global.

**Fronteras incompletas.** `Clock`, `UuidGenerator`, `TransactionManager`, outbox y módulos de observabilidad existen como puertos o esqueletos, pero no participan en el flujo ejecutado. No deben presentarse como capacidades operativas.

## 3. Seguridad y mecanismos de comunicación

### 3.1 Protocolos

- Entrada síncrona: HTTP/1.1 o HTTP/2 según el terminador y JSON sobre REST con Axum.
- Persistencia: protocolo PostgreSQL mediante SQLx.
- Mensajería prevista: NATS; la implementación actual no establece conexión ni publica mensajes.
- No se identificaron WebSockets, gRPC ni caché.

### 3.2 Autenticación y autorización comprobadas

Solo `/admin/telemetry_sessions...` está protegido. El cliente obtiene un access token fuera de este servicio y lo envía como `Authorization: Bearer <JWT>`. El middleware:

1. exige esquema Bearer;
2. verifica firma RS256 con la clave pública de `JWT_PUBLIC_PEM_PATH`;
3. valida `exp`, `sub`, audiencia `authClients` y emisor `authService`, con 60 segundos de tolerancia;
4. convierte `sub` a UUID;
5. exige coincidencia exacta entre `ADMIN_PERMISSION_ID` y un elemento del claim `perms`;
6. retorna 401 si falta, expiró o es inválido; retorna 403 si no contiene el permiso.

El código declara `iat` como claim requerido aunque no lo deserializa, comportamiento válido de `jsonwebtoken` porque la validación opera sobre el payload antes de construir `Claims`.

### 3.3 Sesión y rotación de refresh tokens

Este repositorio **no gestiona sesiones de identidad, no emite access tokens, no recibe refresh tokens y no implementa su rotación**. Esas responsabilidades pertenecen al emisor externo identificado por el claim `iss = authService`. El flujo arquitectónico esperado, sin atribuirlo a este código, es:

1. el cliente se autentica ante `authService` y recibe access token y refresh token;
2. usa el access token contra este backend;
3. ante expiración/401 solicita renovación directamente a `authService`;
4. `authService` valida y rota el refresh token conforme a su propia política, revocando o reemplazando el anterior;
5. el cliente reintenta con el nuevo access token.

La política de almacenamiento, reutilización, revocación, expiración y detección de replay del refresh token no puede inferirse de este repositorio y debe documentarse desde el servicio de identidad.

### 3.4 Errores, transacciones y middlewares

`AppError` serializa `{ "error": "..." }`. El conflicto de reutilización de `batch_id` se traduce a 409; la validación de filtros administrativos a 400; la ausencia de sesión en consultas administrativas a 404; autenticación/autorización a 401/403. Otros errores propagados como `anyhow::Error` retornan 500. Axum genera 400/415/422 para fallos de extracción según el tipo de rechazo. El contrato de errores no está unificado: algunos handlers usan `StatusCode` sin cuerpo y existen middlewares de error/correlación no conectados a `create_routes`.

La operación batch abre una transacción PostgreSQL, intenta registrar el identificador único del lote y, si es nuevo, inserta todos los eventos antes del commit. Un error produce rollback al descartar la transacción. Si el lote ya existe, compara sesión y hash: retorna `already_processed` cuando coinciden y 409 cuando difieren. El alta de sesión, su actualización y la publicación de eventos no comparten transacción ni outbox operativo; puede persistirse un cambio aunque una publicación futura falle.

El router conecta CORS global con cualquier origen y métodos GET, POST, PUT, DELETE y OPTIONS, aunque la API implementada usa GET y POST. `admin_auth` es el único middleware conectado. Los archivos de logging, métricas, tracing y correlación no están aplicados al router principal.

## 4. Especificación técnica de datos

### 4.1 Modelo conceptual

```text
Teacher (externo al conjunto de migraciones locales)
  1 ─────────────── 0..* TelemetrySession
                           │
                           ├── 0..* TimelineEntry
                           ├── 0..* TelemetryEventBatch
                           └── 0..* DurationWindow

TelemetryDefinition (referencia lógica/institucional)
  1 ─────────────── 0..* TelemetrySession
```

| Entidad | Identidad y atributos relevantes | Relaciones/invariantes |
|---|---|---|
| `telemetry_sessions` | UUID, `teacher_id`, `telemetry_definition_id`, estado, fuente, tiempos, duración, contexto JSONB, versión | Agregado principal; estado válido `ACTIVE`, `COMPLETED` o `CRASHED`; locking optimista por versión. |
| `telemetry_timeline_entries` | UUID, sesión, instante, tipo, aplicación, URL, dominio, metadata JSONB | Muchos eventos por sesión; borrado en cascada según esquema de referencia. |
| `telemetry_event_batches` | `batch_id`, sesión, hash SHA-256, fecha de procesamiento | `batch_id` globalmente único; garantiza idempotencia y pertenece a una sesión. |
| `telemetry_session_duration_windows` | BIGSERIAL, sesión, inicio y fin | Tabla prevista para ventanas de duración; no es usada por los casos conectados. |
| `outbox_events` | UUID, agregado, tipo, payload, tiempos | Persistencia prevista de eventos; procesador no implementado. |
| `teachers` | UUID y correo, entre otros atributos del esquema institucional | Requerida por las consultas administrativas; no creada por las migraciones locales. |

Existe una divergencia de esquema: las migraciones `0001` y `0005` crean columnas `state`, `session_id` y `entry_type`, mientras los repositorios ejecutados esperan `status`, `telemetry_session_id`, `event_type`, `application_name`, `url`, `domain` y `created_at`, además de enums PostgreSQL. El esquema de referencia `bd.sql`/`bdVersionCGP.sql` se aproxima a los repositorios, pero las migraciones no son autosuficientes para levantar la aplicación.

### 4.2 API REST expuesta

Todos los UUID se representan como texto y los instantes como RFC 3339/ISO 8601 UTC. Salvo donde se indica, las respuestas exitosas actuales usan 200; los handlers no asignan 201 ni 204.

| Método y ruta | Autorización | Entrada principal | Salida 2xx | Errores observables |
|---|---|---|---|---|
| `GET /health` | Pública | Sin cuerpo | `200 {"status":"ok"}` | — |
| `POST /telemetry_sessions/start` | Pública | `{teacher_id, telemetry_definition_id, source, context}` | `200 {session_id, teacher_id, telemetry_definition_id, status}` | 422 extracción; 500 persistencia/publicación. |
| `POST /telemetry_sessions/{session_id}/events` | Pública | `{teacher_id, event_type, occurred_at, application_name, url?, domain?}` | `200 {status, telemetry_session_id, session_id, teacher_id, telemetry_definition_id}` | 422 extracción; 500 si no existe/no está activa/persistencia. `teacher_id` del cuerpo no se usa. |
| `POST /telemetry_sessions/{session_id}/events/batch` | Pública | `{batch_id, teacher_id, events:[{event_type, occurred_at, application_name, url?, domain?, metadata_json?}]}` | `200`, estado `processed` o `already_processed` | 409 reutilización inconsistente o `teacher_id` ajeno a la sesión; 422 extracción; otros casos 500. Admite entrega tardía para sesiones `ACTIVE`, `COMPLETED` o `CRASHED`. |
| `POST /telemetry_sessions/{session_id}/complete` | Pública | `{teacher_id}` | `200 {session_id, teacher_id, telemetry_definition_id, status}` | 422 extracción; 500 si no existe, ya terminó o falla persistencia. `teacher_id` no se usa. |
| `GET /telemetry_sessions/{session_id}` | Pública | Path UUID | `200` con sesión y duración | 404 para cualquier error del handler. |
| `GET /admin/telemetry_sessions` | JWT + permiso | Query opcional: `teacher_id`, `status`, `started_from`, `started_to`, `page=1`, `page_size=20` | `200 {items, page, page_size, total}` | 400 filtros/paginación; 401; 403; 500. |
| `GET /admin/telemetry_sessions/{session_id}` | JWT + permiso | Path UUID | `200` con detalle, docente y contexto | 401; 403; 404; 500. |
| `GET /admin/telemetry_sessions/{session_id}/timeline` | JWT + permiso | Query opcional: `event_type`, `occurred_from`, `occurred_to`, `page=1`, `page_size=20` | `200 {session_id, items, page, page_size, total}` | 400; 401; 403; 404; 500. |

`page_size` debe estar entre 1 y 100; los rangos temporales exigen límite inicial menor o igual al final. El listado de sesiones acepta exclusivamente `ACTIVE`, `COMPLETED` y `CRASHED` sin distinguir mayúsculas en la entrada.

## 5. Configuración y despliegue

### 5.1 Variables de entorno efectivamente leídas

| Variable | Obligatoria | Uso |
|---|---:|---|
| `DATABASE_URL` | Sí | URI PostgreSQL usada para crear el pool. |
| `JWT_PUBLIC_PEM_PATH` | Sí | Ruta legible a la clave pública RSA del emisor. El arranque falla si falta o el PEM es inválido. |
| `ADMIN_PERMISSION_ID` | Sí | Permiso exacto requerido en `perms`; no puede estar vacío. |
| `PORT` | No | Puerto HTTP; precede a `APP_PORT`. Valor por defecto: `8080`. |
| `APP_PORT` | No | Puerto alternativo si no existe `PORT`. |
| `RUST_LOG` | No operativo | La imagen lo define, pero el arranque actual no inicializa un subscriber de tracing. |

`NATS_URL`, `server_port` y `log_level` aparecen en estructuras/TOML no cargados por `main.rs`. Un archivo `.env` puede aportar las variables porque se ejecuta `dotenv()` al inicio; no debe incorporarse a la imagen ni al control de versiones si contiene secretos.

### 5.2 Migraciones

SQLx tiene habilitada la función `migrate`, y existen migraciones numeradas `0001`–`0007`, pero el arranque no invoca `sqlx::migrate!()` ni un migrador externo en Docker Compose. El despliegue debe ejecutar migraciones de forma explícita antes de habilitar tráfico y controlar su versión. En el estado actual, primero debe reconciliarse la divergencia descrita entre migraciones y esquema institucional; este documento no selecciona cuál es la fuente canónica.

### 5.3 Containerización

El `Dockerfile` usa compilación multi-stage: Rust 1.88 sobre Debian Bookworm compila con `cargo build --release --locked`, y la imagen final contiene Debian slim, certificados y `libssl3`. Expone el puerto 8080 y ejecuta un único binario sin privilegios configurados explícitamente.

`docker-compose.yml` declara PostgreSQL 16, NATS 2 y el servicio, espera el healthcheck de PostgreSQL y publica el backend en `localhost:8083`. La definición no es ejecutable de extremo a extremo sin ajustes: no monta la clave pública ni define `JWT_PUBLIC_PEM_PATH` y `ADMIN_PERMISSION_ID`; tampoco aplica migraciones. NATS se inicia, pero el backend no lee `NATS_URL` ni crea un cliente.

Para un despliegue reproducible deben cumplirse, como precondiciones, estas acciones en orden:

1. disponer del esquema PostgreSQL compatible y ejecutar su migración controlada;
2. provisionar la clave pública RSA como archivo de solo lectura;
3. definir `DATABASE_URL`, `JWT_PUBLIC_PEM_PATH` y `ADMIN_PERMISSION_ID`;
4. iniciar el contenedor y comprobar `GET /health`;
5. comprobar una ruta administrativa con token válido, expirado y sin permiso;
6. comprobar idempotencia batch con primer envío, reintento idéntico y conflicto.

## Consideraciones para uso académico

La contribución arquitectónica defendible es la separación del ciclo de vida de sesiones de telemetría respecto de REST y PostgreSQL, complementada por CQRS ligero, locking optimista e idempotencia transaccional de lotes. Las afirmaciones experimentales sobre escalabilidad, latencia, throughput, disponibilidad o seguridad requieren mediciones y pruebas adicionales; no pueden deducirse de la estructura del código. Asimismo, NATS, outbox, trazabilidad distribuida y rotación de refresh tokens deben presentarse como trabajo previsto o dependencias externas, no como capacidades implementadas.
