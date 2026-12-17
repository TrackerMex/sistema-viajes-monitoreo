# Reglas comunes — `mapa-en-vivo` (20)

Lee esto antes de tu encargo (`encargo-1.md` .. `encargo-4.md`).

1. **Rama y worktree:** trabaja solo dentro de tu worktree asignado. **Sin `git commit`, `push`, `stash`, `reset` ni `checkout`.**
2. **Solo tus archivos:** no toques archivos asignados a otra parte ni specs (`specs/mapa-en-vivo/`).
3. **Disciplina TDD:** escribe primero la prueba roja para cada requisito, verifica que falla por la razón correcta y luego implementa lo mínimo para pasarla.
4. **Secretos y entorno:** nunca leas `.env` ni claves reales. Toda variable de entorno nueva se documenta en `docs/conventions.md` y `.env.example` sin valores reales.
5. **Dependencias:** en JS/TS usa siempre `pnpm` (`maplibre-gl` fijada a `6.22.0`). En Rust usa solo crates ya aprobados.
6. **Formato y calidad:** aplica `bash scripts/format` y comprueba `bash scripts/format --check` al terminar. No dejes `console.log`, `TODO` ni código muerto.
7. **Base de datos y Docker:** no recrees los contenedores de `compose.dev.yml` si otro agente trabaja en paralelo; usa las bases de prueba de `sqlx::test`.
8. **Enchufe futuro con SSE (18):** la 18 va en paralelo. La 20 arranca con sondeo de 30 s en TanStack Query; deja un único punto de invalidación (`useActualizacionMapa`) para conectar el SSE después sin tocar pantallas.

## Trampas transversales (obligatorias)

- **RLS y `SECURITY DEFINER`:** toda función `SECURITY DEFINER` fija `SET search_path = pg_catalog, public, pg_temp` (`pg_temp` al final) y revoca `EXECUTE` de `PUBLIC`. Perder el rol o fallar una guarda devuelve `403`, nunca `500`; todo rechazo de extractor sale en JSON como `{ "error": { "code": "...", "message": "..." } }`.
- **Aislamiento estricto:** un cliente nunca ve la posición GPS de otro cliente, ni siquiera contada ni deducida en totales o errores.
- **Presupuesto del paquete principal (web):** el límite es `500 000` bytes y la base actual ronda `492 378` B (`src/salida-del-build.test.ts`). `maplibre-gl` y su CSS **deben** cargarse aparte (chunks de ruta o `React.lazy` / `import()` dinámico), nunca en el paquete principal.
- **Tiles en pruebas:** ninguna prueba unitaria ni Playwright llama al servidor real de OpenFreeMap. Intercepta o simula las peticiones de estilo y tiles en local.

## Decisiones del leader (2026-12-16)

- **Proveedor apagado por omisión.** Sin `GPS_INGESTA_SECRETO` el receptor no acepta reportes y sin proveedor configurado no hay posiciones. El proveedor falso solo existe en pruebas y desarrollo: producción nunca puede mostrar posiciones simuladas.
- **Unidad ambigua.** El número económico puede repetirse entre clientes. Si el identificador no corresponde a una sola unidad activa, el reporte se rechaza y se registra sin datos de ningún cliente; nunca se toma la primera. La respuesta al proveedor no dice a quién pertenece la unidad.
- **Última posición.** Es la de `ts` más reciente, no la última en llegar. Un reporte atrasado entra al historial sin mover la unidad hacia atrás.
- **Trayecto real.** Solo posiciones de la ventana del viaje, aunque la unidad haya hecho otro viaje antes para el mismo cliente, y con un máximo de puntos en la respuesta.
- **Enlace público con lo mínimo.** Posición, hora del reporte, ETA, kilómetros restantes, avance y paradas. Sin velocidad, rumbo, `detenido` ni trayecto recorrido: quien recibe el enlace no los necesita. Solo con `mostrar_mapa` y el viaje en curso. El contrato público usa un tipo propio, no el de monitoreo con campos vacíos.
- **Orden.** La parte 1 publica primero la migración 0021 aplicada; la parte 2 publica el contrato en cuanto compile, antes de terminar los casos. Las partes 3 y 4 arrancan con `contrato-previo.md`.
