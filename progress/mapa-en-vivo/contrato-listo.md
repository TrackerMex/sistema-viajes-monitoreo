# Contrato listo — `mapa-en-vivo` (20)

`web/src/lib/api/openapi.json` y `web/src/lib/api/tipos.ts` ya traen las rutas. La lógica ya
está publicada y las formas no cambiaron desde `5a229d8`. El receptor responde 401 mientras `GPS_PROVEEDOR` esté
apagado, que es lo que pasa por omisión.

| Tipo local de `web/src/lib/api/mapa.ts` | Esquema generado |
|---|---|
| `RespuestaSeguimientoVivo` | `SeguimientoEnVivo` |
| `UnidadSeguimientoVivo` | `UnidadEnVivo` |
| `PosicionGpsMapa` | `PosicionGps` |
| `RespuestaMapaViaje` | `MapaDelViaje` |
| `ParadaMapaApi` | `ParadaDelMapa` |
| `MapaPublico` de `VistaPublica.tsx` | `MapaDelEnlace` (ya es `mapa` en `VistaDelEnlace`) |

## Posición vieja

**El servidor manda la última posición con su `ts`, por vieja que sea.** No la cambia por `null` a los 30 minutos: la
pantalla compara `ts` con `actualizado_at` y muestra «Sin GPS» con el lugar donde estuvo. `gps` solo es `null` si:

- la unidad nunca ha reportado desde que es de su cliente actual;
- en `GET /viajes/{id}/mapa`, además, si el viaje no está en curso;
- en el enlace público, además, si la unidad no ha reportado **durante este viaje**. Una posición anterior puede ser
  de otro viaje y no sale. Antes del primer horario real no sale ninguna, aunque monitoreo sí la vea.

Con una posición de más de 30 minutos:

- `detenido` es `false`, nunca `null`. No se sabe si se movió, así que no se afirma; «Sin GPS» va primero;
- `eta` es `null`;
- `km_restantes` y `avance_pct` siguen saliendo si la posición es de este viaje; si es anterior, son `null`.

## Lo que conviene saber

- **Campos `null`.** Los tipos generados los marcan `?: … | null`, como en el resto de la API. El campo siempre viene.
- **Coordenadas.** `traza_real` y `tramo_programado` son pares `[lng, lat]`, pero el generador los escribe como
  `number[][]`. Conviértelos donde los recibas si quieres la tupla.
- **`estado_viaje`** es el enum `EstadoDeViaje`, `null` en `UnidadEnVivo` si la unidad no tiene viaje en curso.
  Los demás campos del viaje también son `null` y `con_retraso` es `false`.
- **`seguimiento-vivo` trae todas las unidades activas** que la persona puede ver, por económico, con o sin viaje y con
  o sin GPS. Si una unidad tiene dos viajes en curso, sale el que empezó después.
- **`operador`** es el de la unidad, con el mismo respaldo que el enlace público: si la unidad no tiene nombre
  escrito, el de su operador asignado.
- **`paradas`** son las del tramo en curso, solo las que tienen coordenadas: origen, lugar de carga y destino.
  `etiqueta` es el texto del viaje.
- **`aviso_ruta` es para mostrarse.** Sale siempre que `geocodificado` es `false`.
- **`tramo_programado`** va de la posición, o del origen si no hay posición, al destino. Está vacío sin georreferenciar
  y en viajes completados o cancelados. No es una ruta por carretera: son dos puntos.
- **`traza_real`** trae 500 puntos como mucho, del más viejo al más nuevo, y solo del intervalo del viaje. También sale
  en viajes completados. Está vacía si el viaje no tiene ninguna hora real.

## Diferencias con `contrato-previo.md`

- `GET /api/v2/s/{token}`: `mapa.paradas` usa `ParadaDelMapa`, el mismo tipo del mapa con sesión. No cambia ningún nombre.
- `PATCH /api/v2/ubicaciones/{id}` exige los cuatro campos y rechaza cualquier otro.
- `POST /api/v2/gps/ingesta` responde siempre 202 al aceptar, también un reporte repetido.
- El 429 del receptor usa `limite_excedido`, como pide el contrato; el del enlace público sigue siendo `limite`.
