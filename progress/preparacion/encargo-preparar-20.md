# Encargo: dejar lista la 20 (mapa en vivo) para arrancar hoy

Rol: preparación. **No escribes código ni tocas specs.** Solo creas los archivos de «Entregas» en este worktree. Hazlo con solo lectura en todo lo demás.

## Base real

La 20 partirá de una unión con todo lo hecho. Este worktree (`integracion/todo`) ya trae 7–15, 19 y 24. Lo más reciente de cada feature está en:

- 19, enlace público: `/home/pakotako/Escritorio/bitacora y planificador/.claude/worktrees/enlace-19` (la respuesta pública ya trae `mostrar_mapa` y `tramo_en_curso`).
- 15, portal: `/home/pakotako/Escritorio/bitacora y planificador/.claude/worktrees/portal-15`.
- 23, mensajes: `/home/pakotako/Escritorio/bitacora y planificador/.claude/worktrees/mensajes-23`.
- 16, importar: `/home/pakotako/Escritorio/bitacora y planificador/.claude/worktrees/importar-16` (usa la migración 0017).

La 18 (motor de reglas, SSE) irá **en paralelo** con la 20, no antes. Por eso la 20 arranca con sondeo de 30 s y deja un solo punto donde enchufar el SSE.

## Lee

`specs/mapa-en-vivo/` completa, `progress/preparacion/17-y-20.md` (feature 20), `enmiendas-17-20.md`, `listo-23.md` como modelo de formato, `docs/visual-direction.md`, `docs/DISENO.md` (mapa y ficha), las capturas 04 y 05 de `docs/referencia/capturas/`, `docs/stack.md` §5 y §6, `docs/conventions.md`, `docs/security.md` y `progress/orden-api.md` (la 20 tiene reservada la **0021**).

## Entregas

1. `progress/preparacion/listo-20.md`: dónde está hoy cada pieza que la spec da por hecha (archivo, línea y firma), las contradicciones entre la spec y el código con su corrección exacta, y las decisiones que faltan con tu recomendación. Marca aparte lo que solo puede dar la persona dueña del proyecto: el proveedor de GPS.
2. `progress/mapa-en-vivo/encargo-comun.md` y `encargo-1.md` a `encargo-4.md`, con archivos propios que no se crucen:
   - 1: migración 0021, ingesta GPS, proveedor falso, purga y RLS (R1–R3).
   - 2: ETA, avance, detenido y rutas con contrato OpenAPI (R4–R7).
   - 3: `MapaTracker`, `FichaUnidad` y Seguimiento en vivo (R8–R11, R13).
   - 4: el mapa en Inicio, Despacho, Detalle, Mis viajes y enlace público (R12).

   Cada encargo lleva R-ids, archivos permitidos y prohibidos, orden de trabajo con la prueba roja primero, trampas conocidas, comandos de comprobación y el nombre del informe.
3. `progress/mapa-en-vivo/contrato-previo.md`: la forma exacta en JSON de cada respuesta, para que la web empiece sin esperar a la API.

## Trampas que deben quedar escritas en los encargos

- Funciones `SECURITY DEFINER` con `search_path` fijo y `pg_temp` al final; perder el rol a media petición da 403, no 500; todo rechazo de extractor sale como `{ error: { code, message } }`.
- El receptor de GPS es una entrada externa: autenticación propia, límite de tamaño y de frecuencia, rechazo de fechas futuras o muy viejas, y nunca registrar el secreto. Define el nombre de la variable de entorno, sin valores.
- Aislamiento: un cliente nunca ve la posición de otro, tampoco contada ni deducida. En el enlace público la posición solo sale con `mostrar_mapa` y mientras el viaje está en curso.
- La pantalla nunca dice «Sin GPS» en la vista pública.
- `maplibre-gl` se carga aparte: el paquete principal tiene un límite de 500 000 bytes y ya va en unos 492 000.
- Los marcadores viven fuera del estado de React. Sin WebGL o sin red hay una lista equivalente. Con movimiento reducido no hay animación.
- Las pruebas nunca llaman al servidor real de tiles.

Comprueba cada cita abriendo el archivo. Cumple `AGENTS.md` §4, incluida la de secretos. Sin commit. Da formato con `bash scripts/format` a lo que escribas.
