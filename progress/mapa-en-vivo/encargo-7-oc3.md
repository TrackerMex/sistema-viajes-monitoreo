# Encargo: receptor GPS y retención (20, tracker-oc3)

Eres dueño de **R2 y R3** completos. Otro agente sigue con R5, R12 y el mapa público: no toques `domain/mapa.rs`, `routes/mapa.rs`, `db/` de las lecturas, `casos/mapa/{seguimiento_vivo,viaje_mapa}.rs` ni `casos/seguimiento_publico/`.

Lee R2 y R3, el §del adaptador en design.md, `contrato-previo.md` §5, `contrato-listo.md` y `docs/security.md`.

1. **Dominio:** `api/src/domain/gps.rs` con `ReporteGps` y sus reglas: rangos, finitos, instante hasta 5 minutos adelante y 30 días atrás.
2. **Adaptador:** `api/src/gps/` con el trait `ProveedorGps`, el falso para pruebas y la configuración `GPS_PROVEEDOR` (`apagado`, `http` o `falso`; **apagado por omisión**). `falso` no arranca en producción. No inventes el protocolo de un proveedor real.
3. **Receptor:** `POST /api/v2/gps/ingesta` en `routes/gps.rs`: secreto `GPS_INGESTA_SECRETO` comparado en tiempo constante, 401 si falta o no coincide, cuerpo de 64 KiB, límite de peticiones y `202` también si el reporte se repite. Unidad ambigua y desconocida dan la misma respuesta hacia afuera. El error 22023 de la base es 400, nunca 500. Ni el secreto ni el identificador completo van al registro.
4. **Retención:** tarea que purga por lotes lo anterior a 90 días como `tracker_servicio`, sin bloquear lecturas y sin dos a la vez. No usa la capacidad de escritura ni se detiene en la convivencia.
5. **Documentos:** las dos variables en `docs/conventions.md` y `.env.example`, y el receptor en `docs/security.md`.

En `main.rs`, `routes/mod.rs` y `openapi.rs` cambia solo tus líneas y relee el archivo antes. Base `tracker_dev_20_oc3`, `CARGO_TARGET_DIR=api/target/oc3`, `CARGO_BUILD_JOBS=3`. Prueba roja primero, con su R-id. Seis mutaciones: secreto, rango, instante, repetición, ambigüedad y borde de la purga. Sin commit. Informe: `informe-7.md` y `listo-7.md`.

## Lo que ya había, de parte del agente de la API

No tenía lógica escrita: `domain/gps.rs` es tuyo desde cero y `routes/gps.rs` solo trae el contrato publicado. Conserva
sus nombres (`ReporteDePosicion`, `ReporteAceptado`, `CABECERA_DEL_SECRETO`, `recibir_posicion`, 202) para no cambiar
`openapi.json`; si cambias algo, avisa y lo regenero yo.

- `error.rs` ya tiene `GpsNoAutorizado` (401 `gps_no_autorizado`) y `LimiteDeGps` (429 `limite_excedido`, con `Retry-After`).
- **`AppState` no puede crecer:** se arma en `main`, en varias pruebas y en un ejemplo. Usa el patrón de
  `seguimiento_publico::rutas()` y `rutas_con_limite(...)`, con `Extension`. `router()` ya llama a `gps::rutas()`.
- **Orden que había pensado:** secreto, límite, tipo de contenido, tamaño, forma, dominio y base. Los intentos sin secreto
  cuentan por IP (`LimitePublico`); los buenos, contra un tope global. Así nadie sin secreto le agota el cupo al proveedor.
- **Secreto:** 32 caracteres como mínimo, y con configuración a medias la API no arranca. Para comparar en tiempo constante
  sin guardar el secreto: firma con una llave HMAC aleatoria de `ring` y `ring::hmac::verify`.
- **`ConnectInfo`** falta si la prueba no lo pone; mira `pedir_desde` en `tests/enlaces_publico.rs`.
- **Pruebas:** la función SQL compara con `now()`, así que un `ts` fijo de 2026-12-11 caduca en enero. Usa instantes relativos.
- **Instante:** `domain::estados::instante_valido` ya valida RFC 3339 sin fracción. Un proveedor puede mandar fracción.
- **`compose.produccion.yml`** pasa cada variable a mano: sin las dos líneas, en producción nunca llegan. También van en la
  tabla de `docs/despliegue.md`.
- **(0, 0)** pasa la validación y es lo que manda un GPS sin señal. No lo inventes como regla: anótalo como pendiente del proveedor.
