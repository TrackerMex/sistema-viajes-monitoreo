# Enmiendas técnicas de la spec 18 (motor-reglas) — salida

Encargo: `progress/preparacion/encargo-enmiendas-18.md`. Solo se editaron
`specs/motor-reglas/` y la tabla de versiones de `docs/stack.md` (choque 11);
sin código, sin casillas de aprobación y sin cambiar reglas de negocio. Cada
decisión lleva la nota «enmienda técnica del leader, 2026-12-16» donde quedó
escrita. Verificado con `git show` en la rama 14 (`feat/migracion-administracion`:
layout `admin/` existe; `db::incidencias::alta:142` y `casos::monitoreo::aplicar:264`
reciben la transacción) y en la rama 12 (`feat/migracion-notificaciones`: su
`AppState` aún no tiene canal SSE y `tokio-stream 0.1.19` es solo transitiva en
ambas ramas, `api/Cargo.lock`). Migración prevista: `0019_motor_reglas`
(`specs/motor-reglas/requirements.md:285`, `specs/motor-reglas/design.md:302`).

## Una línea por choque

1. Tabla de reglas con primitivas de `shadcn/table` (no la `Tabla` de viajes de la 8): `specs/motor-reglas/requirements.md:239`, `specs/motor-reglas/design.md:155,181`.
2. Umbral con `Campo` de texto `inputMode="numeric"` y validación de rango, sin cambiar `Campo` (verificado: `Campo` deja pasar los atributos nativos al control, `web/src/lib/ui/Campo.tsx:24,72-80`): `specs/motor-reglas/requirements.md:240`, `specs/motor-reglas/design.md:171,182`.
3. Evento con regla del escritor de la 23 (`actor_id` nulo, `regla_proponente`, solo `tracker_servicio`); la 18 lo reutiliza y lo amplía solo si no admite actor+regla: `specs/motor-reglas/requirements.md:102,149`, `specs/motor-reglas/design.md:87,247`.
4. Aprobar reusa `db::incidencias::alta` y `casos::monitoreo::aplicar` en una sola transacción, no los casos que abren la suya: `specs/motor-reglas/requirements.md:141`, `specs/motor-reglas/design.md:123,334`.
5. Se usa el `RelojFijo` existente (`api/tests/comun/clerk.rs:279,289`), sin crear `reloj.rs`: `specs/motor-reglas/design.md:108,300`.
6. La 5 está cerrada (`done` en `feature_list.json`): la 18 agrega `en_riesgo` como parámetro aditivo con sus pruebas, sin cambiar el resto: `specs/motor-reglas/requirements.md:294`, `specs/motor-reglas/design.md:68`.
7. Orden: la 18 va después de la 12, la 14, la 19 y la 23: `specs/motor-reglas/design.md:151,254`, `specs/motor-reglas/tasks.md:28`.
8. El módulo se escribe siempre `crate::db::alertas` (no el emisor de Sentry, `crate::alertas`): `specs/motor-reglas/requirements.md:308`, `specs/motor-reglas/design.md:55`.
9. El 409 de una acción usa el mensaje sin «viaje» de la 15 (su R9), no el de `AppError::Conflicto` (`api/src/error.rs:124`): `specs/motor-reglas/requirements.md:153,177,182`, `specs/motor-reglas/design.md:138`.
10. El canal SSE vive en `AppState` y en las pruebas se construye vacío: `specs/motor-reglas/requirements.md:310`, `specs/motor-reglas/design.md:209,295`.
11. SSE con `tokio-stream` (feature `sync`) y `tokio` (feature `sync`), versión 0.1.19 ya en `api/Cargo.lock`: `specs/motor-reglas/design.md:211,297`, `docs/stack.md:128`.
12. «En riesgo» se agrega al arreglo `indicadores` de `FilaKpis`: `specs/motor-reglas/design.md:193,315`.

## Lo que quedó sin aplicar o condicionado

- **Choque 12, en parte:** quedó escrita la ubicación (arreglo `indicadores` de
  `FilaKpis`), pero ninguna de las dos specs define de dónde sale el **número**
  del KPI: `KpisDeHoy` (`web/src/lib/api/tipos.ts:841`) no trae un conteo de
  `en_riesgo`. No se inventó la fuente; queda como hueco previo de la spec.
- **Choque 3, condicionado:** la ampliación del escritor de la 23 para eventos
  con actor+regla quedó escrita como condición («si no lo permite, la 18 lo
  amplía»), porque la firma final del escritor la define la implementación de
  la 23, que aún no existe como código en esta rama (su spec ya trae la misma
  enmienda en `specs/mensajes-viaje/requirements.md:65` y `design.md:31,35`).
- **Choque 11, registrado y no ejecutado:** `docs/stack.md:128` registra
  `tokio-stream` 0.1.19 con `sync` como dependencia prevista; el cambio en
  `api/Cargo.toml` es de implementación y este encargo prohibía tocar código.
- **Choques 10 y 11 en la rama 12:** comprobado con `git show` que allí
  `AppState` tampoco tiene canal todavía y `tokio-stream` tampoco es directa;
  las decisiones quedaron escritas como propias de la 18, sin atribuirle a la
  12 una pieza que no tiene.

## Verificación

- `bash scripts/format --check` sobre los cuatro archivos editados → OK.
- `git diff` propio: solo `specs/motor-reglas/{requirements,design,tasks}.md` y
  `docs/stack.md` (los cambios en `specs/mapa-en-vivo/` y `specs/migracion-corte/`
  son del otro agente en paralelo, no de este encargo). `traceability.md` no se
  tocó (la enmienda no crea R-ids) y la casilla de aprobación de
  `requirements.md` quedó intacta.
