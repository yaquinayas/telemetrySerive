# Decisiones técnicas

## 2026-09-30: consultas administrativas de sesiones de telemetría

- Se exponen rutas de solo lectura bajo `/admin/telemetry_sessions` para separar las consultas del panel de los comandos usados por los clientes de telemetría.
- El listado admite filtros opcionales por `teacher_id`, `status`, `started_from` y `started_to`.
- La paginación usa `page=1` y `page_size=20` por defecto; `page_size` está limitado a 100.
- Los resultados se ordenan por `started_at DESC, id DESC` para mantener un orden estable.
- Los datos del docente se obtienen mediante `INNER JOIN teachers`; se retorna `teacher_id` y `teacher_email`.
- La consulta administrativa usa un puerto de lectura separado y no modifica el agregado ni el repositorio de escritura de sesiones.
- No se modifica el esquema de base de datos porque `teachers(id, email)` y los índices de filtrado ya existen en el esquema suministrado.

## 2026-09-30: documentación para integración del panel administrativo

- El contrato de consulta y sus ejemplos se documentan en `teleRequireAdmin.txt`.
- La documentación de integración se mantiene actualizada con los requisitos de autorización vigentes.

## 2026-09-30: autorización de consultas administrativas

- Las rutas `/admin/telemetry_sessions` validan tokens JWT firmados con RS256 antes de ejecutar sus handlers.
- La clave pública se carga desde la ruta configurada en `JWT_PUBLIC_PEM_PATH`; el servicio falla al iniciar si no puede cargarla.
- El permiso requerido se obtiene de `ADMIN_PERMISSION_ID` y se compara de forma exacta contra los valores del claim `perms`.
- Una autenticación ausente, inválida o expirada retorna HTTP 401; un usuario autenticado sin el permiso retorna HTTP 403.
- La autorización se aplica únicamente a las rutas administrativas documentadas en `teleRequireAdmin.txt`.
- Los archivos PEM locales no se versionan; la ejecución del servicio siempre carga la clave pública externa indicada por `JWT_PUBLIC_PEM_PATH`.

## 2026-09-30: consulta administrativa de línea de tiempo

- Se expone `GET /admin/telemetry_sessions/{session_id}/timeline` para consultar los registros de `telemetry_timeline_entries` asociados a una sesión.
- La línea de tiempo se mantiene separada del detalle general para evitar respuestas no acotadas.
- Los eventos se ordenan del más reciente al más antiguo mediante `occurred_at DESC, id DESC`.
- La consulta admite filtros opcionales por `event_type`, `occurred_from` y `occurred_to`, con paginación de máximo 100 registros.
- Si la sesión no existe se retorna HTTP 404; una sesión sin eventos retorna HTTP 200 con `items` vacío.
- El endpoint usa la misma autorización administrativa configurada para las demás rutas `/admin/telemetry_sessions`.

## 2026-09-30: idempotencia de batches de telemetría

- `POST /telemetry_sessions/{session_id}/events/batch` requiere un `batch_id` UUID generado por el cliente antes del primer envío.
- Los reintentos deben conservar el mismo `batch_id` y el mismo contenido de eventos.
- El backend registra cada `batch_id` con el identificador de sesión y una huella SHA-256 del contenido.
- El registro del batch y todos sus eventos se ejecuta en una única transacción; ante cualquier fallo no se conserva un batch parcial.
- El primer procesamiento retorna el estado `processed`; un reintento idéntico no inserta eventos y retorna `already_processed`.
- Reutilizar un `batch_id` con otra sesión o contenido retorna HTTP 409 para evitar aceptar silenciosamente datos inconsistentes.
- La unicidad de `telemetry_event_batches.batch_id` es la garantía ante solicitudes concurrentes.

## 2026-09-30: documentación para integración de la extensión

- El contrato de envío batch, sus campos, respuestas y reglas de reintento se documentan en `teleRequireExt.txt`.
- La extensión conserva localmente cada batch hasta recibir `processed` o `already_processed`.
- Un conflicto HTTP 409 no se resuelve generando automáticamente otro `batch_id`, porque esa acción podría duplicar eventos.
