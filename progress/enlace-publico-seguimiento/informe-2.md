# Informe — enlace público en la API (19, parte 2)

Commit: `5d9dafb feat(enlace): vista pública con límite por IP (R7-R9)`
(solo los 16 archivos de esta parte, por nombre).

## Archivos

- Nuevos: `api/src/limite.rs`, `api/src/db/seguimiento_publico.rs`,
  `api/src/casos/seguimiento_publico/{mod,ver_publico}.rs`,
  `api/src/routes/seguimiento_publico.rs`, `api/tests/enlaces_publico.rs`,
  `api/tests/enlaces_limite.rs`.
- Modificados (necesarios para registrar y servir la ruta; ver «Desviaciones»):
  `api/src/lib.rs` (`pub mod limite`), `api/src/error.rs` (variantes
  `EnlaceNoDisponible` y `Limite` con `Retry-After`), `api/src/main.rs`
  (`into_make_service_with_connect_info` para la IP de conexión),
  `api/src/db/mod.rs`, `api/src/casos/mod.rs`, `api/src/routes/mod.rs`
  (módulo + merge de la ruta pública), `api/src/routes/openapi.rs` (path
  público), `docs/conventions.md` (dos códigos y la variable;
  `docs/conventions.md` ya documentaba `Limite` sin implementarlo),
  `.env.example` (`API_PROXIES_DE_CONFIANZA` vacía por omisión).

## R-ids y su prueba

| R | Prueba (`archivo::nombre`) | Commit |
|---|---|---|
| R7 | `enlaces_publico.rs::r7_vista_filtrada_por_permisos_y_lista_cerrada` (sin permisos no sale operador ni ningún horario; con permisos sale todo y ninguna clave fuera de la lista cerrada: sin `id`, `cliente_id`, `unidad_id`, placas, teléfonos, equipos, `operador_monitoreo`, correos, incidencias, mapa ni ETA) | 5d9dafb |
| R8 | `enlaces_publico.rs::r8_los_cuatro_casos_dan_el_mismo_404` (formato malo, inexistente, revocado y vencido devuelven el mismo cuerpo byte a byte; el formato se valida antes de tocar la base) | 5d9dafb |
| R9 | `limite.rs` (unitarias `r9_*`: 120/min, ventana deslizante, IPv6 por /64, IPv4 mapeada, tope de direcciones con desalojo), `enlaces_limite.rs::r9_a_las_121_peticiones_responde_429_con_retry_after`, `r9_xff_falsa_sin_proxy_no_cambia_la_direccion`, `r9_xff_con_proxy_confiable_manda_el_cliente`, `r9_xff_malformada_cuenta_por_la_conexion`; `enlaces_publico.rs::r9_cabeceras_en_200_y_404_y_sin_bitacora` (`X-Robots-Tag: noindex, nofollow`, `Cache-Control: no-store`, `Referrer-Policy` también en 404/429, y cero filas nuevas en `bitacora_eventos`) | 5d9dafb |
| R10 (lado API) | Sin campos de mapa/ETA en el DTO (la lista cerrada de R7 lo afirma); el interino visual es de la parte 4 | 5d9dafb |

## Decisiones y límites

- **El límite no crece sin tope.** Ventana deslizante de 120 peticiones por
  minuto por clave; las denegadas no se cuentan. La tabla guarda como máximo
  10 000 claves: al llenarse poda las vencidas y desaloja la de visita más
  antigua. Las IPv6 cuentan por su red /64 (dos direcciones de la misma /64
  comparten límite; probado) y una IPv4 mapeada cuenta como su IPv4.
- **`X-Forwarded-For` solo desde proxies de confianza.** Sin proxy declarado
  (`API_PROXIES_DE_CONFIANZA` vacía por omisión) manda la IP de la conexión y
  la cabecera se ignora. Con proxy: se toma la dirección más a la derecha que
  no sea de confianza (probado con cadena de dos proxies y con la primera
  dirección falsificada variando); si la cabecera está mal formada se ignora
  entera y cuenta la conexión (probado); las entradas inválidas de la
  variable se ignoran al leerla.
- **El 404 es uno solo.** Formato inválido (no son 43 caracteres base64url)
  se rechaza antes de tocar la base; inexistente, revocado, vencido y viaje
  en papelera no devuelven fila de la función. Los cuatro cuerpos son el
  mismo JSON. La búsqueda es por huella sha256 indexada; no hay comparación
  de texto recibo que filtrar tiempo.
- **El token no va a las trazas.** No hay `TraceLayer` en la app (verificado:
  solo las capas de `routes/mod.rs` y `cabeceras::aplicar`); la ruta no
  registra token, huella ni IP en `tracing`, y las lecturas anónimas no
  tocan `bitacora_eventos` (probado por conteo antes/después).
- **Contrato de la función pendiente de la parte 1.** La migración `0016`
  aún no existe en esta rama ni en ninguna otra (comprobado con
  `git ls-tree` por rama). Mi capa db llama a
  `tracker_enlace_publico(p_huella text)` como `tracker_servicio` y espera
  exactamente estas columnas: `folio text`, `economico text`, `estado text`,
  `con_retraso boolean`, `mostrar_operador boolean`, `mostrar_horarios
  boolean`, `operador_nombre text`, `tramos jsonb` (con los horarios ya como
  texto RFC 3339 en la zona de la transacción). La parte 1 debe crear la
  tabla y la función con esa forma, o avisar al integrar para ajustar solo
  `api/src/db/seguimiento_publico.rs`. Mis pruebas crean tabla y función
  locales en su base (solo si no existen) con esa misma forma.

## Desviaciones del reparto

El reparto asignaba `error.rs`, `routes/mod.rs` y `openapi.rs` a la parte 1 y
no listaba `lib.rs` ni `main.rs` para nadie; sin esos cinco toques de una
línea la ruta no se registra, no tiene IP de conexión y no puede emitir el
404 de R8 ni el 429 con `Retry-After` de R9, así que los hice mínimos y
quedan en este informe. `openapi.json`/`tipos.ts` no se regeneraron (son de
la parte 1 al integrar; la anotación utoipa de la ruta pública ya está).

## Comandos corridos (resultado real)

- `cargo test --lib limite` (con `DATABASE_URL=...:5437/tracker`) → 9 pruebas
  del límite en verde.
- `cargo test --test enlaces_limite` → 4/4; `--test enlaces_publico` → 3/3
  (ambas con `LEGACY_ADMIN_DATABASE_URL` del entorno de pruebas para el
  escenario; la de límite no lo necesita).
- `cargo test --lib` → 74/74.
- `cargo clippy --all-targets` → sin avisos.
- `bash scripts/format` sobre los archivos tocados → aplicado y `--check` en
  verde.

## Lo que falta

- **La migración `0016` y la función real de la parte 1** con la forma de
  arriba; al integrarse, `enlaces_publico.rs` deja de crear tabla/función
  locales (ya las respeta si existen) y hay que regenerar el contrato web.
- **R10 en la web** (interino sin mapa y `meta noindex` de `s.$token.tsx`):
  es de la parte 4.
- La fila de `docs/security.md` para la ruta pública ya trae su texto en el
  design («Entradas externas»); la parte 1 la redacta al publicar el
  contrato, con el mismo texto de límite y proxies de aquí.
