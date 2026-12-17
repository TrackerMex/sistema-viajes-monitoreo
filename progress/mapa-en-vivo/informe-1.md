# Parte 1: posiciones, receptor y purga (R1 a R3)

17 de diciembre de 2026 · PostgreSQL en 5437, base `tracker_dev_20`

Terminada. El receptor queda apagado hasta que haya proveedor de GPS. La migración la hizo esta parte; el receptor y la purga los escribió `tracker-oc3` y los corrigió `tracker-sq2` (informes 6, 7, 8 y 10), y aquí se revisaron y se unieron.

| R-id | Pruebas | Commits |
|---|---|---|
| R1 | `mapa_ingesta.rs::r1_*` (5) | `340329b`, `5a229d8` |
| R2 | `mapa_gps.rs::r2_*`, `mapa_funciones.rs::r2_*` (4), `domain/gps.rs::pruebas` | `8edb85b`, `5a229d8`, `3d99e24`, `af80b5a`, `e7b80fc` |
| R3 | `mapa_gps.rs::r3_*`, `mapa_funciones.rs::r3_purgar_en_el_borde_de_90_dias_y_por_lotes` | `8edb85b`, `5a229d8`, `3d99e24`, `af80b5a` |

Los nombres completos están en `specs/mapa-en-vivo/traceability.md`.

## Qué hace

- **`0021_mapa_en_vivo.sql`.** `ubicaciones` y `posiciones_gps` con sus índices y RLS, y las funciones que usan el receptor, la purga y el enlace. Todas terminan su `search_path` en `pg_temp` y solo las ejecuta el rol que las necesita.
- **Una unidad que cambia de cliente** no enseña al nuevo lo que reportó con el anterior: cada posición guarda el cliente que tenía la unidad al recibirla.
- **Receptor** (`POST /api/v2/gps/ingesta`). Pide un secreto, acepta 64 KiB de JSON y guarda una vez cada reporte repetido. Una unidad desconocida y una ambigua reciben la misma respuesta.
- **Purga.** Cada hora, por lotes de 1000, lo que pase de 90 días. No bloquea lecturas y no corren dos a la vez.

## Diferencias con la spec

- `r1_*` está en `mapa_ingesta.rs`, no en `mapa_en_vivo.rs`, que es donde lo ponía el diseño.
- El índice único `(unidad_id, ts DESC)` sirve a la vez para no duplicar y para buscar la última posición; el diseño pedía dos. Se agregó otro, `(unidad_id, cliente_id, ts DESC)`, porque la última posición se busca por unidad y cliente.
- El límite de peticiones responde `limite_excedido`, como pide el contrato previo. El enlace público de la 19 responde `limite`.

## Sin comprobar

- Un proveedor real: ni su formato ni su frecuencia. `ProveedorGpsHttp` no consulta nada; los reportes solo entran por el receptor.
- El receptor detrás del Traefik de producción. Sin `API_PROXIES_DE_CONFIANZA`, todos comparten la cuota del proxy.
- Un reporte en (0, 0), que muchos equipos mandan al perder señal, se guarda: la spec solo pide rangos. Recomiendo rechazarlo cuando se conozca al proveedor.
