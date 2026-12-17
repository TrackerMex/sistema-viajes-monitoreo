# Informe corrección — vista pública (19, parte 4)

2026-12-16, según `encargo-correccion-4.md` (hallazgos H1–H5 de `cruce-4.md`). Solo `web/` y este informe; sin commits. No se tocó `api/`, `db/`, `openapi.json` ni `tipos.ts` (el contrato lo regeneró la parte 1 en paralelo; ver «Contrato»).

## Cambios por hallazgo

1. **H1 (R18), grave — `/s/<token>` arranca sin Clerk.** La decisión se tomó en `Aplicacion` (`web/src/lib/auth/aplicacion.tsx`), lo más arriba que monta la app: si la ruta inicial es la pública, se monta `SinClerk` (el router con `SIN_SESION` y `QueryClientProvider`) y el efecto de carga de Clerk ni siquiera se arma (`esPublica` lo corta antes de llamar a `cargar`). Así, sin `VITE_CLERK_PUBLISHABLE_KEY` o con Clerk caído, la persona ve su viaje. Salir de `/s/<token>` hacia otra pantalla recarga la página completa: `SinClerk` se suscribe a `onResolved` y, si la ruta nueva ya no es la pública, hace `window.location.assign(...)` para que el arranque normal (con Clerk) tome el control. Las demás rutas no cambian.
2. **H2 (R7, R10, R17).** A la derecha del folio va ahora la **Cita** (`cita_carga`, con `hora()`) del tramo en curso, si hay horarios. Sin horarios, cada tramo de la lista muestra `origen → lugar de carga → destino`. El encabezado (ruta), la Cita y el tercer argumento de `estadoViaje` salen del **tramo en curso** con la misma regla que Mis viajes (`tramoEnCurso`: en curso → pendiente → último): como el DTO público no trae el estado por tramo, se infiere de los hitos (`descarga_real` → completado, `salida_patio_real` → en curso, si no pendiente) y con ese estado entra también en la tabla. A 390 px la tabla ya no se recorta sin remedio: el contenedor de `TablaProgramadoVsReal` pasó de `overflow-hidden` a `overflow-x-auto` (el mismo desplazamiento interno que usa el detalle del viaje), y el e2e comprueba que la última columna se alcanza desplazando.
3. **H3 (R9, R16).** Ante un 429, «Reintentar» queda **deshabilitado** mientras corre la cuenta atrás («Reintentar en N s») y el aviso dice cuánto falta; al terminar la espera se habilita. Al reintentar (429 o error de red) se ve la carga de inmediato (el resultado vuelve a `cargando` y se pinta el esqueleto), y una guarda en vuelo (`enVuelo`) hace que dos pulsaciones seguidas sean una sola petición. Un token con formato inválido (fuera de `TOKEN_DE_ENLACE`, 43 caracteres base64url) responde `no_encontrado` **sin llamar a la API**, en `obtenerSeguimiento`.
4. **H4 (R18).** La excepción sin sesión vale solo para `/s/` más un segmento: la regla compartida es `/^\/s\/[^/]+$/` en `web/src/lib/ruta-del-enlace.ts`, usada por `__root.tsx` y por `Aplicacion` (una sola definición).
5. **H5.** La prueba de la ruta se renombró a `web/src/routes/-s.$token.test.tsx`; ya no salta la advertencia «does not export a Route» del plugin de TanStack Router.

## Contrato

A mitad de la sesión la parte 1 publicó `contrato-listo.md` (commit `b8d1f0c`) y regeneró `tipos.ts`. Su primer intento pisaba el esquema `Tramo` del detalle con el tramo público, lo que rompía el `typecheck` de toda la web; la parte 1 lo corrigió renombrando a `TramoDelEnlace`/`HorariosDelEnlace`, y el chequeo final quedó limpio. Con el contrato en su sitio, cambié los tipos locales de `publico.ts` por alias de los generados (`VistaDelEnlace`, `TramoDelEnlace`, `HorariosDelEnlace`), conservando los nombres del dominio público; no se editó ningún archivo generado.

## Pruebas (nombres exactos)

Rojo primero: las siete pruebas nuevas o reforzadas fallaban antes del cambio (Cita, lugar de carga, tramo en curso, 429, reintento con carga, token inválido en vista y en cliente, y la entrada sin Clerk).

- `web/src/lib/auth/aplicacion-enlace.test.tsx::correccion-4/H1: en /s/<token> no se llama cargarClerk y la vista carga solo su ruta` (entrada real `Aplicacion` con router en memoria, sin el doble de `@clerk/react`: falla si `cargarClerk` se llama; solo sale `GET /api/v2/s/<token>`, ni Clerk ni `/api/v2/fase`)
- `web/src/lib/auth/aplicacion-enlace.test.tsx::correccion-4/H1: sin VITE_CLERK_PUBLISHABLE_KEY la vista pública aparece igual`
- `web/src/lib/auth/aplicacion-enlace.test.tsx::correccion-4/H4: la regla compartida solo exime /s/ más un segmento`
- `web/src/routes/-s.$token.test.tsx::R7/R10: con horarios muestra folio, económico, estado, el Vacio del mapa y la tabla programado vs. real` (suma la Cita a la derecha del folio)
- `web/src/routes/-s.$token.test.tsx::R7: sin permiso de horarios no hay tabla y el operador no se muestra` (suma el lugar de carga por tramo)
- `web/src/routes/-s.$token.test.tsx::correccion-4/H2: ruta, Cita y estado salen del tramo en curso, no del primero`
- `web/src/routes/-s.$token.test.tsx::correccion-4/H3: ante un 429 «Reintentar» se habilita al terminar la espera y dice cuánto falta` (temporizadores falsos: deshabilitado con 42, sigue con 22 a mitad, habilitado al acabar; el clic forzado no suma peticiones)
- `web/src/routes/-s.$token.test.tsx::correccion-4/H3: al reintentar tras un error de red se ve la carga y dos pulsaciones son una petición`
- `web/src/routes/-s.$token.test.tsx::correccion-4/H3: un token con formato inválido muestra el aviso del 404 sin llamar a la API`
- `web/src/lib/api/publico.test.ts::correccion-4/H3: un token con formato inválido es «no_encontrado» sin llamar a la API`
- `web/src/salida-del-build.test.ts::correccion-4/H1: index.html (el que sirve /s/<token>) no referencia el chunk de Clerk` (build: el HTML de entrada no pide el paquete de Clerk y ningún trozo del principal contiene módulos `@clerk/`)
- `web/e2e/enlace-publico.spec.ts::R7/R10/R18: la vista pública carga solo su ruta, sin sesión ni Authorization` (suma: Cita visible, cero peticiones a `con-clerk`/`@clerk`, última columna de la tabla alcanzable al desplazar a 390 px)
- `web/e2e/enlace-publico.spec.ts::R9/R16: el 429 dice cuánto esperar y «Reintentar» se habilita al terminar la espera`
- `web/e2e/enlace-publico.spec.ts::correccion-4/H3: un token con formato inválido muestra el aviso del 404 sin llamar a la API`
- `web/e2e/enlace-publico.spec.ts::R17: capturas de la vista pública a 1440 y 390 px`

## Resultados reales

- `pnpm vitest run src/lib/auth src/routes/-s.$token.test.tsx src/lib/api/publico.test.ts src/lib/ui/TablaProgramadoVsReal.test.tsx` → **19 archivos, 87 pruebas, todas pasan**. Tras el cambio a los tipos generados: `src/lib/api/publico.test.ts src/routes/-s.$token.test.tsx src/lib/auth/aplicacion-enlace.test.tsx src/lib/auth/carga-de-clerk.test.tsx` → **4 archivos, 21 pruebas**; y `src/lib/auth` + `src/salida-del-build.test.ts` → **17 archivos, 78 pruebas**.
- `pnpm vitest run src/salida-del-build.test.ts` → **9/9 pasan**, incluido R32: el límite de 500 000 bytes no se tocó y esta vez el principal está dentro (a diferencia de `informe-4.md`, donde pesaba 510 686).
- `pnpm typecheck` → sin errores. `pnpm lint` → sin avisos.
- `E2E_PUERTO=4180 pnpm --dir web test:e2e e2e/enlace-publico.spec.ts` → **22 pasan, 2 omitidas** (las de captura, solo a 1440/390 por diseño de la prueba).
- `bash scripts/format --check` sobre lo tocado → «OK formato al día». `git diff --check` sin errores.

## Capturas

- `progress/enlace-publico-seguimiento/enlace-publico-1440.png` y `enlace-publico-390.png` (regeneradas por el e2e en esta vuelta: se ven la Cita junto al folio y, a 390 px, la tabla desplazable dentro de su tarjeta).
