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
- La documentación indica expresamente que las rutas aún no tienen autorización por rol administrativo.
