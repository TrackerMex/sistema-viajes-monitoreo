# Mapa en vivo

17 de diciembre de 2026 · `feat/mapa-en-vivo` · código en `d8d8920`

Seguimiento muestra cada unidad en el mapa con su última posición, y el mismo mapa, con kilómetros, avance y ETA, sale en Inicio, Despacho, el detalle del viaje, Mis viajes y el enlace público. Los 13 requisitos tienen prueba y commit en `specs/mapa-en-vivo/traceability.md`.

**En producción aún no se verá nada en movimiento.** Faltan dos cosas que no están en el código: el proveedor de GPS y las coordenadas de los lugares (ver «Abierto»).

## Qué hizo cada parte

| Parte | Requisitos | Entrega | Commits |
|---|---|---|---|
| 1. Datos y receptor | R1–R3 | `0021_mapa_en_vivo.sql`, `POST /api/v2/gps/ingesta` y la purga a 90 días | `340329b`, `8edb85b`, `3d99e24`, `af80b5a`, `e7b80fc` |
| 2. Lecturas de la API | R4–R6, R12 | `GET /seguimiento-vivo`, `GET /viajes/{id}/mapa`, `/ubicaciones` y el mapa de `/s/{token}` | `5a229d8`, `31bebc7`, `eea54a6`, `df1ae06`, `d8d8920` |
| 3 y 4. Web | R7–R13 | Pantalla Seguimiento, `MapaTracker`, `FichaUnidad` y el mapa en las demás vistas | `c04774a`, `3a216f3`, `f801170`, `ca65909`, `d8d8920` |
| Política de contenido | R8, R12 | Permiso solo para OpenFreeMap, también en el worker de MapLibre | `b46edaa` |
| Detalles de la 19 | A a F de su revisión | Foco y encabezados de la página pública; pruebas de `mostrar_mapa` | `65108eb`, `5a229d8` |

El detalle está en `progress/mapa-en-vivo/`: `informe-1.md` e `informe-2.md` (API), los demás informes por parte y las revisiones cruzadas (`cruce-*.md`).

## Decisiones

**Posiciones**

- Sin reporte en 30 minutos la unidad sale «Sin GPS», con el lugar y la hora de su última posición, pero sin ETA ni «Detenido».
- Kilómetros y avance solo salen si la posición es reciente o de ese viaje, y si origen y destino tienen coordenadas. Si no, la pantalla dice «Falta georreferenciar esta ruta personalizada.»
- Una unidad que cambió de cliente no enseña al nuevo lo que reportó con el anterior.
- La ETA es una estimación en línea recta por 1.25, sin servicio de rutas.

**Enlace público**

- Solo enseña posiciones desde que empezó el viaje. Antes del primer horario real no sale ninguna, aunque monitoreo sí la vea.
- No trae velocidad, rumbo, «Detenido», recorrido ni el nombre interno de los lugares.

**Receptor**

- Apagado por omisión. Con `GPS_PROVEEDOR=http` exige un secreto de 32 caracteres o más o no arranca.
- 600 reportes por minuto, y los intentos fallidos (60) gastan otra cuota, para que un tercero no deje sin servicio al proveedor.

## Variables nuevas

`GPS_PROVEEDOR` y `GPS_INGESTA_SECRETO`. Están en `docs/conventions.md`, `.env.example`, `docs/security.md` y `docs/despliegue.md`. `compose.produccion.yml` no se las pasaba al servidor; se corrigió en `e7b80fc`, con una comprobación en `scripts/prueba-imagen`.

## Cambios fuera de la feature

| Archivo | Cambio |
|---|---|
| `routes/envio.rs` (14) | Su lector de JSON se comparte con el receptor y ahora acepta decimales |
| `routes/web.rs`, `routes/cabeceras.rs` | Política de contenido para los mosaicos y el worker |
| `VistaPublica`, `DialogoCompartir` (19) | Detalles de su revisión, y la ETA sigue el reloj de la pantalla |
| `Segmentado` (9) | Acepta opciones de texto y su propio nombre accesible |
| `Tabla` (8) | Columna ETA, con «—» si no hay |
| `MarcoApp` | Un contador en cero ya no se dibuja |
| `examples/medir_lectura.rs` | El campo `gps` de la configuración |
| `docs/verification.md` | Por qué dos corridas de la misma suite en un servidor se estorban, y `--init` en el contenedor |
| `docs/visual-direction.md` | Medidas del mapa y de su lista |

**Pruebas ya aprobadas que cambiaron:**

- Las de Inicio, Despacho, Viajes y Mis viajes prohibían «ETA», «km/h» o «Red en vivo», o esperaban seis columnas, porque eso llegaba con esta feature. Ahora los exigen, y la lista de peticiones de cada pantalla incluye la del mapa.
- `auth_rls.rs` espera seis políticas de alta en `bitacora_eventos` en vez de cinco: la nueva es la de ubicaciones.
- `convivencia_web.rs` espera la política de contenido con OpenFreeMap.

## Comandos y resultados

La corrida completa se hace una sola vez, después de unir `feat/migracion-portal-cliente` (15).

## Sin probar

- **Proveedor real.** Todo se probó con reportes sintéticos.
- **Traefik real.** El receptor y el enlace cuentan por dirección; sin `API_PROXIES_DE_CONFIANZA` todos comparten la del proxy.
- **Mosaicos con la política de producción.** Se vieron una vez con el build real servido por la API en local (`csp-real-1440.png`), no en el servidor. Las capturas de Playwright salen sin mosaicos a propósito: ninguna prueba sale a internet.
- **Volumen con escritura a la vez.** Se midió un millón de posiciones sin reportes entrando.

## Abierto

- **No hay cómo dar de alta un lugar.** R6 solo corrige los que existen y nada los llena. Sin eso, en producción todas las rutas saldrán sin kilómetros ni ETA. Recomiendo una lista de lugares pendientes sacada de los viajes, con alta desde monitoreo, antes de conectar al proveedor.
- **SSE de R7.** Se actualiza cada 30 segundos. El canal en vivo lo agrega la segunda de la 18 y la 20 que llegue a `main`.
- **Posición en (0, 0).** Se guarda, porque la spec solo pide rangos. Conviene rechazarla al conocer al proveedor.
- **Coordenadas de un lugar ajeno.** Un editor de cliente puede verlas si escribe el nombre exacto del lugar en un tramo suyo. No ve de quién es.
- **Paquete principal de la web: 489.91 kB**, con límite de 495. La 16 carga aparte el diálogo de compartir y baja 36 kB al unirse.
- **A 1440 px** la línea de ruta de la ficha puede dejar «rest.» solo en el segundo renglón.
