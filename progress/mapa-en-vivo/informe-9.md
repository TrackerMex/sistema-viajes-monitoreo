# Informe 9 — trazabilidad comprobada de la 20 (tracker-oc3)

Origen: `encargo-9-oc3.md`. Solo lectura sobre el código: se editaron
`specs/mapa-en-vivo/traceability.md`, `specs/mapa-en-vivo/tasks.md` y los
archivos de esta vuelta en `progress/mapa-en-vivo/` (`cobertura.md`,
`informe-9.md`, `listo-9.md`). Sin commit. Ningún código del worktree se
rompió: las mutaciones se hicieron en una copia.

## Método

1. Descompuse R1–R13 en cláusulas (tabla completa en `cobertura.md`) y
   leí el cuerpo de cada prueba citada, no su nombre.
2. Corrí en el worktree las suites unitarias web de esta feature
   (`MapaTracker`, `FichaUnidad`, `-seguimiento`, `SeccionMapaDelViaje`,
   `inicio`: 54 pruebas en verde).
3. Copié el árbol a `/tmp/opencode/mapa20-copia` (sin `target/`,
   `node_modules`, `.git` ni el resto de `legacy/`; solo el seed SQL que
   incluyen las ayudas de prueba). En la copia restauré
   `api/tests/mapa_gps.rs`, `api/src/gps/mod.rs` y `api/src/config.rs`
   desde el commit `8edb85b`, porque el árbol trae pruebas nuevas sin
   implementar de otro agente (ver «Sin prueba efectiva» abajo) que no
   dejaban compilar la copia. Ahí corrí la base en verde
   (`mapa_gps`, `mapa_ingesta`, `mapa_funciones`, `mapa_ubicaciones` y
   las unitarias de `eta`/`gps`) contra `tracker_dev_20_oc3` y ejecuté
   las mutaciones de abajo, cada una revertida en la copia.

## Las diez mutaciones (una numeración)

| # | Qué se rompió (solo en la copia) | Prueba que cayó |
|---|---|---|
| 1 | Política `ver_posiciones` a `USING (true)` | `mapa_ingesta.rs::r1_un_cliente_solo_ve_…` |
| 2 | `tracker_enlace_mapa` sin exigir `mostrar_mapa` | `mapa_funciones.rs::r12_enlace_mapa_matriz_…` |
| 3 | Regla de oro de ubicaciones: guardas del caso y re-chequeo de rol en la transacción a no-op | `mapa_ubicaciones.rs::r6_solo_monitoreo_…_y_perdida_de_rol_y_405` (por la pérdida de rol; quitar solo la guarda del caso no tumbó la prueba, la sostienen la ruta y la RLS) |
| 4 | Secreto GPS: comparación siempre verdadera | `mapa_gps.rs::r2_ingesta_sin_secreto_o_apagado_es_401` |
| 5 | Límite del receptor: `intentarlo` nunca bloquea | `mapa_gps.rs::r2_ingesta_pasado_el_limite_es_429` |
| 6 | Purga: la pasada devuelve 0 sin borrar | `mapa_gps.rs::r3_retencion_purga_…` |
| 7 | Umbral «Sin GPS» de 1800 s a 999 999 s | `domain/eta.rs::r4_borde_antiguedad_…` |
| 8 | `detenido` ignorando la vigencia de la posición | `domain/eta.rs::r4_borde_antiguedad_…` |
| 9 | Latitud admitida hasta 91 en el dominio GPS | `domain/gps.rs::r2_bordes_de_coordenadas_…` |
| 10 | Futuro permitido de 5 minutos a 50 días | `domain/gps.rs::r2_bordes_del_instante` |

Tras revertir la décima, las suites de la copia volvieron a verde (8 de
`mapa_gps` y 13 unitarias `gps`/`eta`).

## Lo débil o sin prueba (no se arregló, por encargo)

Con archivo y línea; el detalle cláusula por cláusula está en
`cobertura.md`:

- **R2/R3 en convivencia sin afirmación explícita.** Ninguna prueba apaga
  la fase y afirma que el receptor/purga siguen (la ingesta de las
  pruebas corre sin habilitarla en sus bases, pero no es una aserción de
  la cláusula). `api/tests/mapa_gps.rs` (suite completa).
- **R2 secreto corto y origen tras proxy:** las pruebas existen en el
  árbol (`r2_un_secreto_corto_impide_arrancar…`,
  `r2_origen_detras_del_proxy…`, `r2_los_fallos_no_gastan_la_cuota…`,
  `r2_cuerpo_json_estricto`, `r2_la_guarda_sql_detiene_nan…`) pero
  **no compilan**: usan `ConfigGpsRuntime::para_pruebas_con_proxies` y
  una longitud mínima de secreto que el código aún no tiene. Es trabajo
  en curso de otro agente; hoy el límite cuenta todos los intentos de un
  origen en una sola ventana y el origen es la IP de la conexión.
- **R3 «sin bloquear lecturas» sin afirmación**: `mapa_gps.rs::r3_retencion…`
  afirma lotes y llave; nadie lee en paralelo durante la purga.
  `r3_una_pasada_cancelada…` está escrita sin implementar.
- **R4 sin prueba de integración SQL→ETA**: `domain/mapa.rs::Medidas::calcular`
  (líneas 47-73: antigüedad con `max(0).floor()`, `es_del_viaje`,
  `detenido.unwrap_or(false)`) no tiene módulo de pruebas; los casos
  `seguimiento_vivo`/`viaje_mapa` que lo consumirían aún responden 500.
- **R5 completo sin prueba de API** y **R12-API**: `casos/mapa/seguimiento_vivo.rs:43`
  y `viaje_mapa.rs:32` siguen en `Err(AppError::Interno)`. En
  `traceability.md` quedaron como «pendiente» a propósito.
- **R6 contenido del evento sin afirmar**: `mapa_ubicaciones.rs:132-142`
  comprueba `accion/entidad/entidad_id`, no `antes`/`despues`.
- **R8 «fuera de React» solo indirecto**: `MapaTracker.test.tsx` afirma
  foco conservado y no-reescritura, no la ausencia de estado.
- **R9 colores de línea**: ningún test afirma el color/punteado de las
  capas recorrido/retraso/programado (la leyenda por estado sí).
- **R10 variante flotante sin afirmar la sombra**: `FichaUnidad.test.tsx`
  pasa `variante="flotante"` y no comprueba `shadow-flotante`.
- **R11 «Más» genérico**: `MarcoApp.test.tsx:301-312` prueba el patrón
  con siete destinos, no que este destino caiga en «Más».
- **R13 capturas sin comparación**: `e2e/seguimiento.spec.ts` guarda
  PNGs pero nunca los compara con las referencias `.webp`; y ningún test
  afirma el `Aviso` con su botón «Reintentar».

## Trazabilidad y tareas

- `traceability.md`: R1–R4, R6–R11 y R13 con sus pruebas reales y el hash
  del commit que las trajo; R5 quedó «pendiente» (API en curso) y R12 con
  la web y el SQL comprobados y la API marcada pendiente.
- `tasks.md`: marcadas las casillas con evidencia (prueba presente y
  suite verde corrida en esta revisión o en la copia). Sin marcar: todo
  R5, y R12 (2)(3) por la API pendiente. Playwright no se re-ejecutó en
  esta vuelta: las casillas de R8–R13 se apoyan en las unitarias verdes
  corridas hoy (54) y en los e2e commiteados con sus capturas.
