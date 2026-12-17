# Informe: enmiendas técnicas de `enlace-publico-seguimiento` (19)

Worktree: `.claude/worktrees/enlace-19`.

## Archivos editados

- `specs/enlace-publico-seguimiento/requirements.md`
- `specs/enlace-publico-seguimiento/design.md`
- `specs/enlace-publico-seguimiento/tasks.md`
- `progress/enlace-publico-seguimiento/informe-enmiendas.md` (este informe)

## Enmiendas aplicadas (2026-12-16)

Todas marcadas con «Enmienda técnica del 2026-12-16, aprobada por el leader con la aprobación general del humano del 2026-12-16»:

1. `AppError::EnlaceNoDisponible` (404 `no_encontrado` con el mensaje de R8) para la ruta pública (`design.md`).
2. `AppError::Limite` (429 `limite` con `Retry-After`) introducido por la 19 (`design.md`, `tasks.md`).
3. `Idempotency-Key` (sin `If-Match`) en `POST` y `PATCH`, reusando el extractor de altas de `migracion-administracion` (14) (`requirements.md` R3, `design.md`, `tasks.md`).
4. Excepción en `web/src/routes/__root.tsx` para admitir `/s/<token>` sin sesión, sin consultar Clerk ni `/api/v2/fase` (`requirements.md` R18, `design.md`, `tasks.md`).
5. Lectura pública por función `SECURITY DEFINER` acotada (`search_path` fijo, `EXECUTE` solo para `tracker_servicio`) que recibe la huella del token y devuelve solo campos de R7; ningún rol de la API lee `token_hash` directamente (`design.md`, `tasks.md`).
6. `Interruptor` directo sobre `@base-ui/react/switch` (como `Casilla` sobre `checkbox`), sin `shadcn/switch.tsx` (`requirements.md` R13, `design.md`, `tasks.md`).
7. `TablaProgramadoVsReal` acepta un tipo mínimo con los hitos y vuelve opcionales `instrucciones` y `operador_monitoreo`, que la vista pública omite (`design.md`, `tasks.md`).
8. La 19 coloca el botón «Compartir» en el detalle del viaje y en Mis viajes (espacio `acciones` de `ResumenMisViajes`) sin reabrir 9 ni 10 (`requirements.md` encabezado, R14 y Fuera de alcance; `design.md`; `tasks.md`).
9. La API devuelve la ruta relativa `/s/<token>` y la web la completa con `location.origin`, sin variable de dominio (`requirements.md` R1, `design.md`).
10. IP del límite: IP de la conexión; `X-Forwarded-For` solo si viene de un proxy declarado en `API_PROXIES_DE_CONFIANZA` (redes separadas por comas, vacía por omisión), tomando la dirección más a la derecha fuera de los proxies de confianza, documentada en `docs/conventions.md` y `docs/security.md` (`design.md`, `tasks.md`).
11. El subtítulo del diálogo va como contenido en `DialogoCompartir`; `Dialogo` no cambia (`design.md`, `tasks.md`).
12. Al implementar se corrige la frase de `docs/security.md` que dice que toda `/api/v2` pide sesión salvo `salud` (`design.md`, `tasks.md`).
13. Migración numerada como `db/migrations/0016_enlaces.sql` (`design.md`, `tasks.md`).

## Huecos o frases residuales detectadas al releer como implementer

1. **`design.md` L59–60 («Permisos y visibilidad»)**: todavía dice «la ruta pública arma el DTO con `GET /api/v2/viajes/{id}` más tramos (mismos fragmentos de visibilidad de `db/viajes.rs` de lectura)», lo cual podría confundirse con llamar a `db/viajes.rs` bajo `tracker_app` en lugar de usar la función `SECURITY DEFINER` de la enmienda 5.
   - **Propuesta:** sustituir esa frase por «la ruta pública arma el DTO con los datos que devuelve la función `SECURITY DEFINER` (aplicando las mismas reglas de visibilidad que `db/viajes.rs` de lectura)».
2. **`tasks.md` L15 («Antes de R1»)**: dice «no toca … ni `web/src/lib/api/`», mientras que `comprobacion.md` §4 (parte 1) requiere regenerar `web/src/lib/api/{openapi.json,tipos.ts}` tras añadir los DTOs en `utoipa`.
   - **Propuesta:** aclarar «salvo regenerar `web/src/lib/api/{openapi.json,tipos.ts}`» en `tasks.md` L15.
