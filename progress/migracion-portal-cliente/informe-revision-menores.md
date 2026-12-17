# Informe de correcciones menores — `migracion-portal-cliente`

Trabajo realizado exclusivamente dentro de `/home/pakotako/Escritorio/bitacora y planificador/.claude/worktrees/portal-15`, sin tocar `FormularioViaje.tsx`, `planificar.tsx`, `DatosGenerales.tsx` ni `ResumenViaje.tsx`.

## 1. Buscador de ruta frecuente — lista accesible y anuncio (`R63`, `C11`)

- **Cambio:**
  - `web/src/routes/_cliente/-planificar/BuscadorRutaFrecuente.tsx`: se movieron los avisos de carga, error y sin coincidencias fuera de `<ul>` usando `<output className="block ...">`, se añadió `<output className="sr-only">` con el conteo dentro de `<div aria-live="polite" className="contents">`, y `<ul aria-label="Rutas guardadas">` solo se monta cuando `rutasVisibles.length > 0`.
- **Pruebas:**
  - `web/src/routes/_cliente/-planificar/BuscadorRutaFrecuente.test.tsx::R63/C11: la lista no contiene <p> dentro de <ul> y anuncia los resultados con y sin coincidencias`
  - `web/e2e/planificar.spec.ts::R63/C11: buscador de rutas con lista abierta pasa axe con resultados y sin resultados`

## 2. Acciones de edición en `mis-viajes.tsx` según estado de la API (`R61`, `R62`)

- **Regla verificada en la API:**
  - `api/src/casos/viajes/agregar_tramo.rs` y `api/src/casos/viajes/corregir_programacion.rs` solo permiten ambas operaciones cuando `viaje.estado` es `"planificado"` o `"en_curso"`.
- **Cambio:**
  - `web/src/routes/_cliente/mis-viajes.tsx`: se añadió `viajeAbierto = viaje?.estado === "planificado" || viaje?.estado === "en_curso"`, condicionando `puedeAgregarTramo` y `algunoCorregible` a `viajeAbierto` además de las reglas existentes de rol y tramos.
- **Pruebas:**
  - `web/src/lib/ui/misViajes.test.tsx::R61/R62: en estado «planificado», Agregar tramo y Corregir programación = true`
  - `web/src/lib/ui/misViajes.test.tsx::R61/R62: en estado «en_curso», Agregar tramo y Corregir programación = true`
  - `web/src/lib/ui/misViajes.test.tsx::R61/R62: en estado «completado», Agregar tramo y Corregir programación = false`
  - `web/src/lib/ui/misViajes.test.tsx::R61/R62: en estado «cancelado», Agregar tramo y Corregir programación = false`

## 3. Recarga tras conflicto 409 en diálogos de catálogos (`R66`, `R67`)

- **Cambio:**
  - `web/src/lib/ui/portal/DialogoCatalogo.tsx`: se añadió la prop opcional `alRecargar?: () => void`; al pulsar «Recargar datos» y completarse `operacion.actualizar()`, si existe `alRecargar` se invoca en lugar de cerrar el diálogo (manteniendo el cierre en `DialogoBaja`).
  - `web/src/lib/ui/portal/DialogoUnidad.tsx`, `web/src/lib/ui/portal/DialogoContacto.tsx` y `web/src/lib/ui/portal/DialogoOperador.tsx`: pasan `alRecargar` y reconcilian contra `base` en un `useEffect` para conservar los campos editados por el usuario, refrescar desde el servidor solo los campos sin cambios y actualizar `base` (y `version` para `If-Match`).
- **Pruebas:**
  - `web/src/lib/ui/portal/PantallaUnidades.test.tsx::R66: diálogos de unidad y operador > N2/R66: si la fila cambió a otra cosa, no se adopta en silencio: conflicto con «Recargar datos»`
  - `web/src/lib/ui/portal/PantallaUnidades.test.tsx::R66: diálogos de unidad y operador > un conflicto ofrece recargar; si la recarga falla, conserva lo capturado`
  - `web/src/lib/ui/portal/PantallaContactos.test.tsx::R67: tras un 409, «Recargar datos» conserva lo escrito y refresca solo lo que no se tocó`

## 4. Tope de 20 s en mutaciones idempotentes del cliente HTTP (`R50`, Planificar)

- **Estado:** revertido a mano en `web/src/lib/api/cliente.ts` y `web/src/lib/api/cliente.test.ts` (ver sección «Ajustes»). Ese cliente es compartido por monitoreo, administración y subida de archivos, por lo que el tope de Planificar corresponde al formulario de Planificar.

## Verificaciones ejecutadas

- `bash scripts/format && bash scripts/format --check`: OK (`oxfmt`: 573 archivos, `rustfmt`: 244 archivos, `shfmt`: 2 archivos, formato al día).
- `pnpm --dir web typecheck && pnpm --dir web lint`: OK (`tsc --noEmit` sin errores; `oxlint --deny-warnings`: 0 warnings, 0 errors en 283 archivos).
- `pnpm --dir web exec vitest run src/routes/_cliente/-planificar/BuscadorRutaFrecuente.test.tsx src/lib/ui/misViajes.test.tsx src/lib/ui/portal/PantallaUnidades.test.tsx src/lib/ui/portal/PantallaContactos.test.tsx src/lib/api/cliente.test.ts`: 5 archivos pasados, 90 pruebas pasadas (4 en `BuscadorRutaFrecuente.test.tsx`, 36 en `misViajes.test.tsx`, 25 en `PantallaUnidades.test.tsx`, 19 en `PantallaContactos.test.tsx`, 6 en `cliente.test.ts`).
- `E2E_PUERTO=4183 pnpm --dir web test:e2e e2e/planificar.spec.ts e2e/mis-viajes.spec.ts e2e/portal-catalogos.spec.ts`: 57 pasadas, 27 omitidas (por anchos de viewport), 0 fallidas.

## Ajustes

1. **`web/src/lib/api/cliente.ts` y `web/src/lib/api/cliente.test.ts`:** revertidos manualmente al estado del último commit (sin `TOPE_MUTACION_MS`, sin limpieza en `onResponse`/`onError` y sin la prueba de 20 s).
2. **`web/src/lib/ui/portal/DialogoOperador.tsx`:** restaurado `const bloqueadoPrevio = useRef(bloqueado);` (el cambio previo no fue por ningún aviso de lint).
3. **`web/src/routes/_cliente/-planificar/BuscadorRutaFrecuente.tsx` y `BuscadorRutaFrecuente.test.tsx`:** se dejó un único `<output className="sr-only">` siempre montado que anuncia solo el resumen (`"Cargando rutas…"`, `"1 ruta guardada"` / `"N rutas guardadas"`, `"Sin coincidencias."` o `"Error al cargar las rutas guardadas."`), dejando `<ul>` y los `<p>` visibles fuera de toda región viva; la prueba comprueba explícitamente que `lista.closest("[aria-live]")` y `lista.closest("output")` son `null`.

### Verificaciones tras los ajustes

- `bash scripts/format && bash scripts/format --check`: OK (`oxfmt`: 577 archivos, `rustfmt`: 244 archivos, `shfmt`: 2 archivos, formato al día).
- `pnpm --dir web lint`: OK (`oxlint --deny-warnings`: 0 warnings, 0 errors en 287 archivos).
- `pnpm --dir web typecheck`: 0 errores en los archivos modificados; 1 error preexistente ajeno en `web/src/routes/_cliente/-planificar/FormularioViaje.tsx:995` (`alReintentarDisponibilidad` faltante en `<ListaValidaciones>`, archivo que no se debe tocar).
- `pnpm --dir web exec vitest run src/routes/_cliente/-planificar/BuscadorRutaFrecuente.test.tsx src/lib/ui/portal/PantallaUnidades.test.tsx src/lib/api/cliente.test.ts`: 3 archivos pasados, 34 pruebas pasadas (4 en `BuscadorRutaFrecuente.test.tsx`, 25 en `PantallaUnidades.test.tsx`, 5 en `cliente.test.ts`).
- `E2E_PUERTO=4183 pnpm --dir web test:e2e e2e/planificar.spec.ts`: 21 pasadas, 27 omitidas (por anchos de viewport), 0 fallidas.
