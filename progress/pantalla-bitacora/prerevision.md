# Prerevisión de la 24 · pantalla-bitacora

Worktree `.claude/worktrees/bitacora-24`, 2026-12-16. Solo lectura: no cambié código, pruebas ni specs.
Alcance: los cambios sin commit (`git status`, `git diff` y los archivos nuevos) contra
`specs/pantalla-bitacora/{requirements,design}.md`, `docs/security.md`,
`docs/visual-direction.md` y `CHECKPOINTS.md`. No repito los cinco puntos de
`encargo-web-3.md`, que tracker-agy está cambiando ahora: `bitacora.tsx`,
`BitacoraGeneral.tsx`, `bitacora.ts` y sus dos pruebas.

## R1–R15

| Req | Veredicto | Prueba que lo cubre y fallaría al romperlo |
|---|---|---|
| R1 | Cumple. 401 sin token, 403 `doble_factor_requerido`, 403 `sin_permiso` a los dos roles cliente sin leer `bitacora_eventos`, 405 con `Allow: GET`, `no-store` y JSON. Un rol cliente con parámetros inválidos recibe 400 (ver Observaciones). | `r1_metodos_y_cabeceras`, `r1_r3_roles_rls_y_fallo_de_consulta` (renombra la tabla: si el rol no se rechazara antes, daría 500) y `r1_el_caso_rechaza_a_clientes_antes_de_abrir_la_transaccion` (pool cerrada): sí fallarían. |
| R2 | Cumple; el mensaje de `tipo` tiene el defecto menor de la tabla. | `r2_parametros_invalidos_antes_de_la_base` y `r2_r3_limites_validos_y_base_cerrada` con la base cerrada: cualquier parámetro no validado daría 503 en vez de 400. |
| R3 | Cumple: 503 `base_no_disponible` con la conexión cerrada, 500 `error_interno` con la tabla renombrada, sin SQL, tablas ni trazas en el cuerpo. | `r1_r3_roles_rls_y_fallo_de_consulta` y `r2_r3_limites_validos_y_base_cerrada`: sí. |
| R4 | Cumple: filtros combinados, orden `instante DESC, id DESC`, desempate por id, día local de Ciudad de México en el cambio de fecha, `folio` literal con `%`/`_`/`\` y sin distinguir mayúsculas ni acentos, eventos administrativos con `viaje_id`/`folio`/`cliente_id` nulos, e igual respuesta para admin y monitorista. | `r4_eventos_administrativos_filtros_facetas_y_paginas` (igualdad completa admin vs monitorista, límite 23/25 h, comodines, paginación) y `r4_facetas_acotadas_y_ultimo_nombre_por_actor`: sí. No hay prueba de `desde` solo, `hasta` solo ni de que `tipo` distinga mayúsculas (hoy es exacto, como dice `docs/api-v2.md`). |
| R5 | Fuera de los cinco archivos en curso: `web/src/lib/navegacion.ts` agrega «Bitácora» (`BookOpen`) solo a monitoreo y nunca a cliente; la guarda de grupo ya existe en `_monitoreo.tsx`. La Consulta tipada vive en los archivos en curso. | `MarcoApp.test.tsx` (34 pruebas con las de estilos) y el e2e (el enlace lleva `aria-current=page`); sí. |
| R6–R13 | En curso, no los reviso (encargo-web-3). El e2e sí pasó a 1440 y 390 para encabezado/tabla/conteo, foco de Folio con URL y «Limpiar filtros», vacío con filtros y teclado. Los estados esqueleto/error, el escape y el texto largo dependen de las pruebas unitarias en curso. | Ver abajo la corrida del e2e. |
| R14 | Cumple: cinco índices (`instante`, `cliente_id`, `actor_id`, `accion`, `folio` parcial con `INCLUDE`), justificados en `db/migrations/README.md` con EXPLAIN, el script reproducible y las mediciones del informe. | `r14_indices_de_orden_filtros_y_folio` (pg_indexes) y `r14_migracion_incluida_solo_crea_indices_de_eventos`: sí. Además ejecuté el script del README en `tracker_dev_24` y los cinco índices fueron elegidos, sin `Sort`. |
| R15 | Cumple en capturas (1440 y 390 existen), desborde horizontal (1440 y 390), objetivos 44 × 44 y tokens/componentes (pruebas de estilos). Hallazgo menor: la corrida de axe desactiva una regla real. | El test de axe falla si se reactiva `label-content-name-mismatch`; el resto sí pasaría al romperse. |

## Hallazgos comprobados

| Archivo:línea | Qué falla | Cómo se reproduce | Gravedad |
|---|---|---|---|
| `web/e2e/bitacora.spec.ts:133-136` | La prueba dice «axe completo» pero desactiva `label-content-name-mismatch` (WCAG 2.5.3, nivel A) sin explicación. Con la regla activa, axe señala el botón del buscador global: `web/src/lib/ui/BuscadorViajes.tsx:53-70` tiene `aria-label="Buscar viaje, unidad…"` y un texto visible que incluye el atajo «Ctrl K / ⌘K» (`kbd`, líneas 64-69) que no está en el nombre accesible. | Copié el spec a `/tmp`, quité `.disableRules([...])` y corrí `pnpm exec playwright test --config <tmp> --grep "sin violaciones"`: violación `label-content-name-mismatch` sobre `button[aria-label="Buscar viaje, unidad…"]`. La sección de la tabla pasa axe sin violaciones. | menor (componente compartido y anterior a esta feature; R15 solo exige contraste AA, que sí pasa) |
| `api/src/routes/bitacora.rs:121-127` con `api/src/routes/parametros.rs:151-155` | `tipo` se valida como texto genérico (máximo 100) y el tope de 80 se aplica después: (a) un `tipo` de 101 caracteres responde «debe tener de 1 a 100 caracteres» aunque el contrato dice 80; (b) un `tipo` de 81 a 100 junto a otro parámetro inválido posterior nombra al posterior. Sigue siendo 400 sin consultar la base. | `GET /api/v2/bitacora?tipo=<101 caracteres>` y `GET /api/v2/bitacora?tipo=<81 caracteres>&limite=0` con sesión de monitoreo. | menor |

## Observaciones (no las conté como fallas)

- `api/src/routes/bitacora.rs:107-137`: un rol cliente con parámetros inválidos recibe 400 antes que el 403 de R1; con parámetros válidos sí recibe 403 y nunca se consulta `bitacora_eventos`. Es el mismo orden que `/api/v2/viajes` (`api/src/routes/viajes.rs:550-556`) y el que documenta `docs/api-v2.md` («Primero se verifica la sesión, luego los parámetros y después el acceso»). Si se quiere el 403 literal de R1, hay que rechazar el rol antes de validar la URL.
- `web/e2e/bitacora.spec.ts:108-119`: el test de 44 × 44 solo recorre `button` y `link`. Medí aparte `input`, `select`, `textarea`, `[role=combobox]`, `button` y `a` a 1440 y 390: todos cumplen 44 × 44 salvo el enlace `sr-only` «Ir al contenido» (32 × 1, se revela al enfocar). No es falla; es cobertura.
- `specs/pantalla-bitacora/traceability.md` y `tasks.md` siguen completos en «pendiente» porque aún no hay commits. C4/C5 se cierran antes de la revisión formal, no es un hallazgo de código.
- `progress/pantalla-bitacora/informe-medicion.md` §4.1 propone `INCLUDE (actor_nombre)` para la faceta de usuarios (80 ms con 100 000 eventos). No lo cuento contra R14 (la faceta no es un filtro de R4 y el índice sí se usa para `actor`), pero conviene decidirlo antes de producción.

## Sospechas sin confirmar

Ninguna más allá de lo anterior: cada hallazgo de la tabla lo reproduje.

## Lo que no pude verificar

- Los milisegundos del README y del informe de medición (la base `tracker_medicion_24` ya no existe). Reproduje la **elección de los cinco índices** con el script del README en `tracker_dev_24`, no los tiempos.
- La equivalencia estructural con `docs/referencia/capturas/11-bitacora.webp`: las capturas existen y el e2e comprueba la estructura, pero la comparación visual es juicio del reviewer.
- Los cinco archivos web en curso (`encargo-web-3.md`), por indicación del encargo.

## Comprobado con

- `cargo test --test bitacora_global` → 10/10 con `DATABASE_URL` de `tracker_dev_24`.
- `cargo test --test lectura_openapi --test esquema_indices` → 9/9; `cargo test --lib` → 59/59.
- `cargo clippy --all-targets -- -D warnings` y `cargo fmt --check` → limpios.
- `cargo run -- openapi` comparado con `web/src/lib/api/openapi.json` → diff vacío.
- `pnpm test` de `src/lib/api/tipos.test.ts`, `src/lib/ui/MarcoApp.test.tsx`, `src/lib/ui/BitacoraViaje.test.tsx`, `src/styles/{valores-sueltos,tokens}.test.ts` y `src/lib/ui/limites-shadcn.test.ts` → pasan; `pnpm typecheck` y `pnpm lint` → limpios; `oxfmt --check` de los archivos web tocados fuera de los cinco → correcto.
- e2e con una copia del spec en `/tmp` (`E2E_PUERTO=4183`, 1440 y 390): estructura, foco/URL/limpiar, teclado y 44 × 44 pasan; sección de la tabla y desborde pasan; la página completa solo falla al reactivar `label-content-name-mismatch`.
