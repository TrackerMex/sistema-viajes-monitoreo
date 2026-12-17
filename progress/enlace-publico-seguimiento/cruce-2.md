# Revisión cruzada — enlace público en la API (19, parte 2)

Commit revisado: `5d9dafb` (`feat(enlace): vista pública con límite por IP (R7-R9)`). Solo lectura; no se modificó código.

## Hallazgos

### H1 · Múltiples cabeceras `X-Forwarded-For` permiten saltar el límite por IP — gravedad alta (R9)

- **Dónde:** `api/src/routes/seguimiento_publico.rs:169-172` (`cabeceras.get("x-forwarded-for")`) y `api/tests/enlaces_limite.rs:103-118`.
- **Cómo se reproduce:** Cuando la conexión entra desde un proxy en `API_PROXIES_DE_CONFIANZA` (p. ej. `10.1.2.3`) y el proxy **añade** una segunda cabecera `X-Forwarded-For: 198.51.100.8` en lugar de fusionarla con la enviada por el cliente (`X-Forwarded-For: 203.0.113.1`), `HeaderMap::get("x-forwarded-for")` devuelve **únicamente la primera cabecera** (la falsa del cliente) e ignora la del proxy. El atacante puede rotar la primera cabecera en cada petición y nunca alcanza el límite de 120/min. La prueba `r9_xff_con_proxy_confiable_manda_el_cliente` solo envía una cabecera con comas, así que sigue en verde.
- **Requisito:** R9 («limitarla a 120 peticiones por minuto por IP»).
- **Corrección sugerida:** leer `cabeceras.get_all("x-forwarded-for")` y recorrer todas las cabeceras/comas en orden, además de añadir un caso en `enlaces_limite.rs` con dos cabeceras `X-Forwarded-For` separadas.

### H2 · Al llenarse la tabla de direcciones (10 000 claves), un ataque con >10 000 prefijos IPv6 `/64` desaloja claves ya bloqueadas y hace un recorrido lineal bajo `Mutex` — gravedad media-baja (R9)

- **Dónde:** `api/src/limite.rs:223-246` (`desalojar`).
- **Cómo se reproduce:** Cuando `visitas.len() >= 10_000` dentro de la misma ventana de 60 s, cada clave nueva ejecuta `retain` + `min_by_key` sobre las 10 000 entradas bajo `Mutex`, y expulsa la entrada de visita más antigua (`cola.back()`) aunque esté agotada (120/120). Con >10 000 prefijos `/64` (trivial en un `/48` IPv6), un atacante puede expulsar sus propios prefijos bloqueados antes de los 60 s.
- **Requisito:** R9 (límite de 120 peticiones/min por IP y acotamiento de memoria).
- **Corrección sugerida:** priorizar el desalojo de entradas no bloqueadas antes que las ya denegadas (o documentar el límite de 10 000 entradas activas por minuto).

### H3 · `405 Method Not Allowed` en `/api/v2/s/{token}` omite la cabecera `Allow: GET` y las pruebas no cubren viaje en papelera ni IPv6 `/64` por HTTP — gravedad baja (R8, R9)

- **Dónde:** `api/src/routes/seguimiento_publico.rs:197`, `api/tests/enlaces_publico.rs:291-328` y `api/tests/enlaces_limite.rs`.
- **Cómo se reproduce:**
  1. Un `POST /api/v2/s/<token>` entra por `method_not_allowed_fallback` (`seguimiento_publico.rs:197`) sin la cabecera `Allow: GET` que sí añade `respuestas::solo_get` en el resto de lecturas.
  2. `enlaces_publico.rs::r8_los_cuatro_casos_dan_el_mismo_404` prueba formato malo, inexistente, revocado y vencido, pero no un viaje en papelera (la función stub de `enlaces_publico.rs:97` sí filtra `v.eliminado_at IS NULL`; falta afirmarlo cuando se integre `0016`).
  3. `enlaces_limite.rs` no tiene prueba HTTP con dos IPv6 del mismo `/64` (solo está en unitarias de `limite.rs:290`).

## Puntos comprobados sin hallazgo

- **Distinción entre vencido/revocado/inexistente/mal formado (R8):** los cuatro casos responden exactamente `404` con `{"error":{"code":"no_encontrado","message":"Este enlace venció o no está disponible."}}`; el formato se valida antes de la base (`seguimiento_publico.rs:181-183`) y los tres casos en base ejecutan la misma búsqueda indexada por `token_hash` sin comparación de secreto en Rust.
- **Lista cerrada de campos y permisos (R7):** `VistaDelEnlace`, `Tramo` y `Horarios` (`seguimiento_publico.rs:31-100`) y `ver_publico.rs:103-160` construyen una proyección cerrada; `r7_vista_filtrada_por_permisos_y_lista_cerrada` verifica todas las claves permitidas y rechaza cualquier clave externa (`id`, `cliente_id`, `unidad_id`, placas, teléfonos, equipos, `operador_monitoreo`, correos, incidencias, mapa, ETA, token).
- **Cabeceras y ausencia de bitácora (R9):** `cabeceras_publicas` (`seguimiento_publico.rs:133-146`) fija `Cache-Control: no-store`, `X-Robots-Tag: noindex, nofollow` y `Referrer-Policy: no-referrer` en 200, 404 y 429; las lecturas anónimas no escriben en `bitacora_eventos`.
- **Trazas, errores 500 y concurrencia:** no hay `TraceLayer` ni registro del token o huella en `tracing` o `AppError`; un fallo de PostgreSQL devuelve `503 base_no_disponible`; peticiones concurrentes al límite serializan bajo `Mutex` en `LimitePublico::registrar`.

## Pruebas ejecutadas (solo lectura, `postgres://tracker:tracker@localhost:5437/tracker`)

- `cargo test --lib limite`: **10 passed** (9 de `limite::pruebas` + 1 de filtro).
- `cargo test --test enlaces_limite`: **4 passed**.
- `cargo test --test enlaces_publico`: **3 passed**.
