# Encargo: revisión cruzada de la API de mensajes (23) — solo lectura

Worktree `mensajes-23`. No edites código ni hagas commit, y no corras suites: otro agente está integrando aquí. Busca defectos reales, no estilo.

Compara `specs/mensajes-viaje/requirements.md` (R1–R9) y `design.md` con `db/migrations/0018_mensajes_viaje.sql`, `api/src/casos/mensajes/`, `api/src/db/mensajes*.rs`, `api/src/domain/mensajes.rs`, sus rutas y sus pruebas. Lee antes `progress/mensajes-viaje/informe-1.md`.

1. **Aislamiento:** ¿un cliente puede leer, deducir o contar mensajes de otro, o ver un aviso al operador, un teléfono o el nombre de alguien que no debe?
2. **Permisos:** RLS, `SECURITY DEFINER`, `search_path` con `pg_temp` al final, `EXECUTE` mínimo, rol o acceso perdido a media petición.
3. **Repeticiones y carreras:** misma clave con otro cuerpo, dos pestañas, marcas de leído que retroceden, mensaje que llega mientras se marca todo.
4. **Teléfonos:** qué números mexicanos reales fallan (01, 044, 045, +52 1, con extensión, varios en un campo).
5. **Errores:** casos que den 500 cuando la spec pide 400, 403, 404, 405, 409, 413, 415 o 503.
6. **Pruebas que pasarían aunque el código estuviera mal.**

Entrega `progress/mensajes-viaje/cruce-api.md`: por hallazgo, gravedad, archivo y línea, cómo se reproduce y qué dice la spec. Si algo lo supones sin comprobarlo, dilo.
