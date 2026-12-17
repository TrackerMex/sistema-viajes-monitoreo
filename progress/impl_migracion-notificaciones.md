# Planificaciones registradas

16 de diciembre de 2026 · `feat/migracion-notificaciones` · versión `041fc96`, unida con la 14 y la 24

## Qué hace

- **Detección.** Una tarea del servidor revisa cada 30 segundos los viajes nuevos que capturaron los clientes y los agrupa por cliente, creador y día de Ciudad de México. Con la escritura nativa apagada no hace nada. Si dos procesos coinciden, el segundo omite su turno.
- **API.** `GET /api/v2/notificaciones/planificaciones` nunca escribe. Las tres marcas (un lote, varios o todos) devuelven la lista actualizada. Solo entra monitoreo con segundo factor, y cada persona guarda solo su propio avance, también por RLS.
- **Web.** La campana aparece en todas las pantallas de monitoreo, junto al aviso del estado de los datos. El panel lleva a Despacho con el cliente y las fechas del lote. Un cliente no la ve ni la consulta.

## Decisiones

- La agrupación de R1 vive en `tracker_detectar_planificaciones` (`SECURITY DEFINER`). `tracker_servicio` solo puede ejecutar la pasada completa: no elige viajes ni escribe las tablas.
- Las marcas y la detección no dejan eventos en `bitacora_eventos`. La spec no los pide y el alta del viaje ya tiene el suyo.
- Marcar cancela la consulta del sondeo en curso. Una respuesta vieja no puede volver a mostrar como nuevo algo ya leído.
- Si el navegador no permite crear el aviso de escritorio (Chrome en Android), queda el aviso dentro de la app.

## Comprobaciones

- PostgreSQL: 19 pruebas de la feature, 1 de paridad con las cuatro fotografías del PHP y 16 de permisos.
- Web: 602 pruebas de Vitest. Playwright completo: 224 a 1440, 1024, 768 y 390 px. Después de esa corrida solo cambiaron pruebas de Vitest.
- La primera verificación completa falló en una prueba de «Mis viajes» por una espera de un segundo con la máquina ocupada. La causa y lo medido están en `informe-espera.md`.

## Para el corte (17)

Después de la carga final, una primera pasada tiene que fijar la referencia antes de abrir las altas de viajes, si no viene importada. Está escrito en la migración.

## Verificación integral

`./init.sh` completo sobre `a7ae1cd`, con la base `tracker_dev_12`: código de salida 0. 508 pruebas de Rust y 602 de la web, todas pasan.

Después, `f46f5d6` cambió la campana y su prueba, sin tocar la API: 605 pruebas de la web y 16 de Playwright de esta pantalla pasan. La verificación completa sobre la versión final es la del revisor.

## Correcciones tras la primera revisión

La base y la API salieron sin hallazgos que bloquearan. La web tuvo cinco, ya resueltos:

- **Aviso tras una copia nueva (B1).** Lo ya visto se guarda por sesión. Antes se perdía al remontar la campana y los viajes nuevos no avisaban.
- **Lotes que llegan al marcar otro (B2).** También avisan, una sola vez.
- **Prueba del sondeo durante una marca (B3).** Ahora exige la segunda consulta y falla si se quita la cancelación.
- **Volver desde otra ventana (B4).** Refresca con una sola consulta.
- **Marca pendiente (B5).** Si la persona cerró el panel, cambió de cuenta o cerró sesión, la respuesta no navega ni escribe en la caché.

También se corrigieron N1 y de N3 a N8. En N1 el margen del detector pasó de 500 a 10 000 ids: un alta de cientos de viajes que confirmaba tarde perdía avisos. N2 se queda igual, porque R11 pide conservar esa política de lectura.

Detalle en [`informe-correccion-api.md`](migracion-notificaciones/informe-correccion-api.md), [`informe-correccion-web.md`](migracion-notificaciones/informe-correccion-web.md) e [`informe-correccion-web-2.md`](migracion-notificaciones/informe-correccion-web-2.md).

## Verificación de la versión unida

`./init.sh` completo sobre `32235b0`, que ya incluye la 14 y la 24: pasaron las 615 pruebas de Rust, las 720 de la web y el lint. Se detuvo en el formato, por el orden de dos líneas de `api/src/db/mod.rs` que dejó la unión. Se corrigió y pasaron por separado formato, clippy, tipos y auditoría. La corrida completa sobre la versión final es la del revisor.

## Segunda vuelta de correcciones

La segunda revisión dejó tres puntos: B6 (una prueba de la Bitácora que choca con la campana, se corrige en la 24), B7 («Reintentar» podía repetir «Marcar todas») y B8 (pruebas que no protegían la caché). B7, B8, N10, N11 y N12 entraron en `356563f`. Detalle y comprobaciones: `progress/migracion-notificaciones/informe-correccion-final.md`. Vitest completo: 724 pasan.

## Tercera vuelta de correcciones

La tercera revisión dejó B9: tras fallar dos acciones distintas con una consulta buena entre medias, el segundo error no se veía. Se corrigió la causa en `51b989b`: el error de una marca vive en un solo estado y lo visible se deriva de él. N13, N14 y N15 entraron en el mismo commit. La rama ya trae la versión final de la 24, con B6. Detalle: `progress/migracion-notificaciones/informe-b9.md`. Vitest completo: 739 pasan. Campana y Bitácora en el navegador: 40 pasan.

## Verificación final

El revisor independiente aprobó `041fc96`: `./init.sh` con código 0, 616 pruebas de Rust y 739 de la web, y Playwright completo con 280. [Revisión](review_migracion-notificaciones.md).

Quedan tres puntos de gravedad baja (N16 a N18). Sin comprobar: el aviso de escritorio en un navegador real y la web con una sesión real de Clerk.

Al unirla con el cierre de la 24 (`8576827`) se repitió todo: `./init.sh` con código 0, 616 pruebas de Rust y 749 de la web, y Playwright completo con 280.
