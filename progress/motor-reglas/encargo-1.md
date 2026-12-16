# Encargo: migración, motor y contrato (18, parte 1)

Reglas: `encargo-comun.md`. Archivos y orden: `reparto.md`. Puedes hacer commit de tus archivos, en español, con los R-ids y la línea `Co-Authored-By` de este repositorio. Informe: `informe-1.md`, con la tabla R-id → prueba → commit.

## Qué publicas primero

Migración `0019_motor_reglas.sql` entera y contrato completo de las rutas nuevas, con manejadores provisionales. Frenan a las partes 2, 3 y 4: sin tu contrato no cambian sus tipos locales por los generados. Al terminar lo tuyo escribe `contrato-listo.md` en esta carpeta (qué rutas y tipos salieron en `tipos.ts`, el parámetro `en_riesgo` y cualquier desvío respecto de la spec).

Supuesto de base: tu rama parte de `main` con la 12, la 14, la 19 y la 23 ya fusionadas (orden de `progress/orden-api.md`). Si falta alguna —en especial el escritor de eventos con regla de la 23—, **para y dilo en tu informe**: no crees un segundo escritor ni copies una feature entera.

## Piezas que se reusan (ruta y rama)

- Fase (11, en `main`): `api/src/db/fase.rs:12` (`CLAVE_FASE`), `:58` (`confirmar_escritura`, lado compartido + relee capacidad); `tracker_servicio` y su lectura de capacidad (`api/src/db/estado_copia.rs`). El job relee la capacidad con el pool, fuera de transacción de usuario, igual que el detector de la 12 (`feat/migracion-notificaciones:api/src/casos/notificaciones/detectar_planificaciones.rs`, con su spawn en `main.rs:273-279`).
- Patrón de job tolerante: `api/src/alertas.rs` (vigía de Sentry arrancado en `api/src/main.rs:268`) y el intervalo con `MissedTickBehavior::Skip` de la 12. Error de base en una pasada → `tracing::warn!` y sigue el servidor (R4).
- `db::eventos::registrar` de la 13 está en `main:api/src/db/eventos.rs:51`, pero **no te sirve para el evento de una regla** (abajo). El escritor con regla (`actor_id` nulo, `regla_proponente`, solo `tracker_servicio`) lo crea la 23: `feat/migracion-notificaciones` no lo tiene; en tu base debe venir de `mensajes-viaje` (23) fusionada.
- Reloj de pruebas: `RelojFijo` ya existe en `api/tests/comun/clerk.rs:279` (`reloj_en_fecha_ancla` en `:289`); no crees otro ni un `reloj.rs`.
- `AppState` hoy solo trae `pool`, `verificador` y `reloj` (`api/src/routes/mod.rs:36`); el canal SSE es campo nuevo tuyo y los sitios que construyen `AppState` (producción en `api/src/main.rs:273`; pruebas en `api/tests/comun/clerk.rs:298` y `api/tests/salud.rs:35`) lo construyen vacío.

## Trampas del código

- `tokio` en `main:api/Cargo.toml:58` no declara la feature `sync` y `tokio-stream` no es dependencia directa (solo está en `Cargo.lock`, 0.1.19). Añade ambas como directas en esta parte (ya están registradas en `docs/stack.md` §5 por la enmienda); sin declararlas, el canal `broadcast` y el flujo SSE compilan por unificación de features y rompen al cambiar el árbol.
- El módulo de alertas de negocio se cita siempre `crate::db::alertas`: `crate::alertas` es el emisor de Sentry (`api/src/lib.rs`). No lo llames `alertas` a secas en firmas ni comentarios.
- La única parcial en `(regla_id, alcance) WHERE estado = 'activa'` es el dedupe (R5): el job la hace cumplir con `INSERT … ON CONFLICT DO NOTHING` (o su equivalente) dentro de la pasada, nunca con un «comprobar y luego insertar» fuera de la transacción. Dos réplicas no duplican porque además serializa el `pg_try_advisory_lock` de la pasada.
- Las funciones `SECURITY DEFINER` del job son propiedad de un rol sin login ajeno a las tablas, con `search_path` fijo y `EXECUTE` solo a `tracker_servicio`; el patrón a copiar está en `db/migrations/0004_auth_roles.sql` y en las funciones `tracker_prog_*` de la 15 si tu base la trae. Sin sesión, el mismo DML directo debe dar `42501` (también sobre tablas importadas).
- El dominio puro no lleva `sqlx` ni `tokio`: `evaluar` recibe entradas ya leídas (horas, conteos, citas) y devuelve `Disparo` serializable; los límites exactos de R6 se prueban ahí sin base.

## Requisitos y su prueba

Escribe primero la prueba roja de cada requisito (`api/tests/reglas_evaluacion.rs`, `api/tests/reglas_aislamiento.rs` y `api/tests/auth_rls.rs`); estos son los casos que la demuestran y cómo se nota si el requisito se rompe:

- **R4** — Con la capacidad encendida el job evalúa cada 60 s como `tracker_servicio` (sin `SET LOCAL ROLE tracker_app`), toma el lado compartido del bloqueo de fase y relee la capacidad en cada pasada; dos ejecuciones simultáneas no se pisan (sin el `pg_try_advisory_lock`, la segunda omite sin error) y una pasada que falla por la base solo deja traza y sigue al minuto siguiente. Si se rompe: la segunda pasada duplica alertas o el servidor se cae con el error.
- **R5** — Una condición cumplida sin alerta activa para su `alcance` (`viaje:<id>`, `tramo:<id>` o `geo:<geo>`) crea alerta + acción (si la regla la pide) + evento con regla y `actor_id` nulo, en la misma pasada; al correr el job dos veces (o en dos procesos a la vez) no hay segunda alerta ni segunda acción. Si se rompe: aparece un duplicado al repetir la evaluación.
- **R6** — Por regla, debajo/igual/encima del umbral con el reloj fijo: `salida_tarde` (30 min), `retraso_acumulado` (45), `citas_empalmadas` (< 30 entre citas), `monitorista_saturado` (> 40): igual **no** dispara (comparador estricto del design). Si se rompe: dispara en el límite exacto o no dispara un minuto arriba.
- **R7** — Cuando la condición deja de cumplirse, la alerta activa pasa a `resuelta` con `resuelta_por = auto` y su evento, sin borrar historial ni tocar su acción (sigue `pendiente` si lo estaba). Si se rompe: la acción desaparece o la alerta vuelve a disparar sin limpiarse.
- **R8 (lado del job) y R25 (lado del job)** — Con la capacidad apagada el job no corre (cero alertas nuevas aunque la condición se cumpla) y la pasada que empezaba encendida no confirma nada si la fase se apaga a mitad (el relee de `confirmar_escritura` manda). Si se rompe: aparecen alertas en convivencia.
- **R26** — Permisos y RLS de `reglas`, `alertas` y `acciones_propuestas` probados por rol (también `tracker_app` sin filtro y `tracker_servicio` sin sesión): ningún cliente lee ni escribe filas ajenas ni administra reglas; solo `admin` efectivo escribe `reglas`; el DML directo sin sesión da `42501` aun sobre tablas importadas. Si se rompe: un cliente ve alertas de otro o el job escribe con un `UPDATE` de negocio directo.

## No tocar

- `api/src/db/eventos.rs::registrar` (firma de la 13; el escritor con regla es de la 23 y se reusa, no se duplica), `api/src/routes/envio.rs`, el importador, `api/src/clerk/`, `web/` salvo el contrato generado, las specs, `legacy/`.
- El cuerpo de los manejadores de sesión y de `/api/v2/eventos`: dejas los provisionales de `reparto.md` y la parte 2 los sustituye; no implementes aprobar/editar/descartar aquí.
