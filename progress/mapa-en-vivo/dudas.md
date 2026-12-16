# Dudas y notas previas — mapa-en-vivo (20)

1. **Ruta de listado de viajes (`design.md:51`):**
   - `design.md` lista `viajes.tsx` entre los archivos web afectados, pero en `main` el archivo real es `web/src/routes/_monitoreo/viajes.index.tsx`.
   - **Recomendación:** el encargo de la parte 4 apunta ya a `web/src/routes/_monitoreo/viajes.index.tsx` sin tocar `design.md`.
2. **Canal SSE de la 18 (`R7`):**
   - El canal SSE pertenece a `motor-reglas` (18), que aún no está en `main`.
   - **Recomendación:** la parte 4 implementa `sseMapa.ts` con respaldo en el sondeo de 30 s (`enmienda 20-C1`) y prueba unitaria con `EventSource` falso; al integrar la 18 solo se conecta la URL exacta del canal si difiere.
3. **Dato externo del proveedor GPS (`requirements.md` línea 93):**
   - Sigue pendiente fuera del repo el nombre, credenciales y formato del proveedor GPS real. No bloquea ninguna de las 4 partes en local: todo se implementa y prueba detrás de `ProveedorGps` con `ProveedorGpsFalso` y receptor HTTP configurable.
4. **No hay contradicciones sin resolver:** las enmiendas `20-C1` a `20-C7` y la migración `0021` ([enmiendas-17-20.md](../preparacion/enmiendas-17-20.md)) ya están incorporadas en `specs/mapa-en-vivo/{requirements,design,tasks}.md`.

## Decisiones del leader (2026-12-16)

Se siguen las recomendaciones 1 a 3. La 20 puede ir en paralelo con la 18; la aceleración por SSE de R7 se conecta cuando la 18 esté en `main`.
- **SSE de R7:** la base es el sondeo de 30 s y basta para cerrar la 20. Entre la 18 y la 20, la que llegue segunda a `main` agrega el evento `posicion` al canal de la 18, solo con ids de unidad y como máximo uno por lote recibido, y el hook `useEventos` invalida las consultas del mapa.
- **Proveedor GPS:** el receptor exige un secreto compartido en una cabecera, leído de una variable de entorno documentada. Sin esa variable no acepta reportes.
