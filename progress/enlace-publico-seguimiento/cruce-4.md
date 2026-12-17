# Revisión cruzada — vista pública (19, parte 4)

Solo lectura del código; no se modificó ningún archivo fuera de este informe. Comparado contra `specs/enlace-publico-seguimiento/requirements.md` (R7, R10, R15–R18), `docs/visual-direction.md` y `docs/referencia/capturas/15-enlace-publico.webp`.

## Hallazgos

### H1 · `Aplicacion` descarga y monta Clerk incluso en `/s/<token>` — gravedad alta (R18)

- **Dónde:** `web/src/lib/auth/aplicacion.tsx:59-85` (montado desde `web/src/main.tsx:21`), que corre antes del router y de `web/src/routes/__root.tsx:14-22`.
- **Cómo se reproduce:** Al abrir `/s/<token>` en la app real (sin el stub de Playwright), `<Aplicacion>` ejecuta `cargarClerk()` y monta `<ConClerk>` (`ClerkProvider`) de forma incondicional. Si `VITE_CLERK_PUBLISHABLE_KEY` falta o Clerk no responde en 10 s (p. ej. red restringida), `/s/<token>` muestra `<FallaDeClerk />` en lugar de la vista pública.
- **Requisito:** R18 («La guarda raíz admite `/s/<token>` sin sesión y no consulta Clerk ni `/api/v2/fase` en esa ruta»).
- **Nota:** `e2e/enlace-publico.spec.ts` usa `clerk-stub.tsx`, por lo que la prueba pasa aunque Clerk sí se cargue en producción.

### H2 · `VistaPublica` omite «la Cita en lugar de la ETA» (R10) y `lugar_carga` sin horarios (R7), y en 390 px la tabla se recorta — gravedad media (R7, R10, R17)

- **Dónde:** `web/src/lib/ui/VistaPublica.tsx:78,128-130,149-156` y capturas `progress/enlace-publico-seguimiento/enlace-publico-{1440,390}.png`.
- **Cómo se reproduce:**
  1. En `VistaPublica.tsx:128-130`, la fila de `{viaje.folio} · {viaje.economico}` no muestra `Cita <hora>` a la derecha cuando `tramo.horarios?.cita_carga` está presente (en `15-enlace-publico.webp` aparece `ETA 13:25` en ese lugar, y R10 pide «la Cita en lugar de la ETA»).
  2. Cuando `mostrar_horarios = false` (`VistaPublica.tsx:149-156`), la lista de tramos solo muestra `Tramo {tramo.tramo_numero}: {rutaDe(tramo)}` (`origen → destino`), omitiendo `lugar_carga` que pide R7 («ruta por tramo (origen, lugar de carga, destino, `tramo_numero`)»).
  3. En `VistaPublica.tsx:78`, `estadoViaje` recibe siempre `viaje.tramos[0]` aunque el viaje tenga varios tramos y el tramo activo sea otro.
  4. En `enlace-publico-390.png`, la tabla `Programado vs. real` queda cortada a la derecha dentro de su tarjeta (las columnas `Real` y `Diferencia` salen recortadas a 390 px).

### H3 · Pulsar «Reintentar» en 429 o error no muestra carga y dispara peticiones inmediatas que agotan el límite — gravedad media (R9, R16)

- **Dónde:** `web/src/lib/ui/VistaPublica.tsx:56-66,94-116` y `web/src/lib/api/publico.ts:53,72-78`.
- **Cómo se reproduce:**
  1. Ante `429` (`resultado.estado === "limite"`), el botón «Reintentar» (`VistaPublica.tsx:98`) está habilitado desde el segundo 0: pulsar varias veces seguidas dispara nuevos `GET /api/v2/s/{token}` de inmediato y vuelve a chocar con el límite.
  2. Al pulsar «Reintentar» (en `limite` o `error`), `useEffect` no reinicia `resultado` a `{ estado: "cargando" }`, por lo que no hay `Esqueleto` ni feedback de carga mientras la nueva petición viaja.
  3. `TOKEN_DE_ENLACE` (`publico.ts:53`) nunca se usa en `obtenerSeguimiento` ni en `VistaPublica`: abrir `/s/abc` o pulsar «Reintentar» con un token mal formado siempre envía la petición al servidor.

### H4 · La guarda de `__root.tsx` exenta todo prefijo `/s/` — gravedad baja (R18)

- **Dónde:** `web/src/routes/__root.tsx:17` (`!location.pathname.startsWith("/s/")`).
- **Cómo se reproduce:** Rutas como `/s/` o `/s/a/b` pasan la guarda sin sesión (aunque no coincidan con `/s/$token` y no monten pantallas privadas; `/s/x/../inicio` lo normaliza el navegador a `/inicio`, que sí redirige a `/entrar`). Conviene restringir a `/^\/s\/[^/]+$/`.

### H5 · `web/src/routes/s.$token.test.tsx` sin prefijo `-` genera advertencia en TanStack Router — gravedad baja

- **Dónde:** `web/src/routes/s.$token.test.tsx`.
- **Cómo se reproduce:** Al correr Vitest o Playwright (`vite.e2e.config.ts`), el plugin de TanStack Router emite `Warning: Route file ".../s.$token.test.tsx" does not export a Route`. Renombrar a `-s.$token.test.tsx` (como `_monitoreo/-bitacora.test.tsx`).

## Puntos comprobados sin hallazgo

- **Sin sesión, sin `Authorization` ni `/api/v2/fase` en `/s/<token>` (R18):** `publico.ts:78-82` usa `fetch` directo con `credentials: "omit"` sin cabecera `Authorization`; `e2e/enlace-publico.spec.ts:40-81` comprueba que solo sale `GET /api/v2/s/<token>` sin `Authorization`.
- **Sin token en título, `Referer` ni consola (R9, R18):** `VistaPublica.tsx:86-88` fija `<title>Seguimiento del viaje</title>`, `<meta name="robots" content="noindex, nofollow" />` y `<meta name="referrer" content="no-referrer" />`; no hay enlaces salientes con el token.
- **Estados 404, 429 y caída de red:** `VistaPublica.tsx:90-116` muestra `Esqueleto`, `Vacio` («Este enlace venció o no está disponible.»), `Aviso` de 429 con segundos de `Retry-After` y `Aviso` de error de red.
- **Accesibilidad:** `e2e/enlace-publico.spec.ts:83-87` pasa `axe` y desborde de página en los anchos de referencia (`1440` y `390` px).

## Pruebas ejecutadas (solo lectura)

- `pnpm --dir web test src/lib/api/publico.test.ts`: **1 archivo, 2 pruebas aprobadas**.
- `E2E_PUERTO=4180 pnpm --dir web test:e2e e2e/enlace-publico.spec.ts`: **18 aprobadas, 2 omitidas** (las capturas solo en `1440` y `390`).
