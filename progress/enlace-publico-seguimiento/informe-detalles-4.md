# Informe detalles — vista pública (19, parte 4)

2026-12-16, según `encargo-detalles-4.md`. Solo `web/` y este informe; sin commits. No se tocó `api/` ni `db/` (los cambios que se ven ahí en `git status` son de la parte 1, en paralelo).

## Cambios

1. **Tabla sin doble desplazamiento.** `TablaProgramadoVsReal.tsx` regresó el contenedor de la tarjeta a `overflow-hidden` (queda igual que en HEAD: esta vuelta no deja diff en ese archivo). El desplazamiento horizontal lo hace solo `shadcn/table.tsx` por dentro (`overflow-x-auto` con foco en el área desplazable), así que ya no hay dos barras ni un foco de más en ninguna pantalla que usa la tabla. La prueba a 390 px sigue llegando a la última columna desplazando ese contenedor interno.
2. **Aviso del 429 como dice R9.** El aviso ahora dice únicamente «Espera un minuto y vuelve a intentarlo.». El tiempo que falta lo dice solo el botón («Reintentar en N s», deshabilitado hasta llegar a 0 y luego «Reintentar»); ya no se repite en el texto ni queda «en 0 segundos» al terminar. Además, la cuenta nace de la misma respuesta: al llegar el 429 se fija `restante` en el mismo lote de actualización que el aviso, y el efecto solo descuenta cada segundo. El botón no se ve habilitado ni un instante entre la respuesta y el inicio de la cuenta.
3. **Diagonal final.** `/s/<token>/` también es la ruta pública: la regla compartida de `web/src/lib/ruta-del-enlace.ts` es ahora `/^\/s\/[^/]+\/?$/` (un segmento, diagonal final opcional). La usan la guarda raíz y el arranque sin Clerk, así que abre la vista sin sesión y sin pedir Clerk; `/s//`, `/s/a/b/` y `/s/` siguen fuera. El router de TanStack casa la ruta con la diagonal y el token llega limpio (lo prueban la unidad de entrada y el navegador).
4. **Estado «Sin GPS» (solo anotado, sin cambiar la regla).** Con el mismo viaje —`en_curso`, sin retraso, tramo en curso con salida de patio real y sin descarga real, y sin ningún último reporte— **Mis viajes muestra «Sin GPS» y la vista pública muestra «Sin GPS»**. Coinciden porque ninguna de las dos pantallas pasa el último reporte a `estadoViaje`, que devuelve `sinGps` para todo viaje en curso cuya edad del reporte no sea menor de 30 minutos (sin reporte, la edad es `NaN` y entra al aviso). Queda comprobado por la prueba citada abajo; la regla no se tocó.

## Pruebas (nombres exactos)

Rojo primero: el contenedor de la tabla, el texto del 429 (aviso y cuenta desde la respuesta) y la diagonal final fallaban antes del cambio; la comparación «Sin GPS» ya pasaba, porque es la caracterización de un comportamiento que no se cambia.

- `web/src/lib/ui/TablaProgramadoVsReal.test.tsx::R9 R17 R18: cabeceras con scope, cifras tabulares y desplazamiento dentro de la hoja` (suma: el contenedor de la tarjeta es `overflow-hidden`, sin `overflow-x-auto`; el desplazamiento interno de shadcn se conserva)
- `web/src/routes/-s.$token.test.tsx::R9/R16: el 429 dice cuánto esperar y el error de red ofrece reintentar` (el aviso es solo la frase de R9 y el botón nace deshabilitado con la cuenta)
- `web/src/routes/-s.$token.test.tsx::correccion-4/H3: ante un 429 «Reintentar» se habilita al terminar la espera y dice cuánto falta` (sin avanzar el reloj el botón ya está deshabilitado en 42; a mitad dice 22; al terminar el aviso sigue diciendo solo la frase, sin «0 segundos»)
- `web/src/lib/auth/aplicacion-enlace.test.tsx::detalles-4/3: con diagonal final (/s/<token>/) abre sin Clerk y sin clave`
- `web/src/lib/auth/aplicacion-enlace.test.tsx::correccion-4/H4: la regla compartida solo exime /s/ más un segmento` (suma la diagonal final y los rechazos `/s//` y `/s/a/b/`)
- `web/src/routes/-s.$token.test.tsx::detalles-4/4: con el mismo viaje en curso y sin retraso, Mis viajes y la vista pública muestran el mismo estado («Sin GPS»)`
- `web/e2e/enlace-publico.spec.ts::detalles-4/3: con diagonal final también abre la vista pública sin sesión ni Clerk`
- `web/e2e/enlace-publico.spec.ts::R7/R10/R18: la vista pública carga solo su ruta, sin sesión ni Authorization` (sigue comprobando a 390 px que la última columna se alcanza desplazando el contenedor interno de la tabla)

## Resultados reales

- `pnpm vitest run src/lib/ui/TablaProgramadoVsReal.test.tsx src/routes/-s.$token.test.tsx src/lib/auth/aplicacion-enlace.test.tsx src/lib/api/publico.test.ts` → **4 archivos, 23 pruebas, todas pasan**.
- `pnpm vitest run src/lib/ui/TablaProgramadoVsReal.test.tsx src/lib/ui/detalleViaje.test.tsx src/lib/ui/ResumenMisViajes.test.tsx src/lib/auth` → **19 archivos, 113 pruebas, todas pasan**.
- `pnpm typecheck` → sin errores. `pnpm lint` → sin avisos.
- `E2E_PUERTO=4180 pnpm --dir web test:e2e e2e/enlace-publico.spec.ts` → **26 pasan, 2 omitidas** (las de captura a 1440/390 por diseño de la prueba; las capturas se regeneraron en esta vuelta).
- `bash scripts/format --check` sobre lo tocado → «OK formato al día». `git diff --check` sin errores.

## Los dos textos de «Sin GPS» (detalle 4)

Del mismo viaje en curso y sin retraso, sin último reporte en ninguna pantalla:

- Mis viajes (`ResumenMisViajes`): chip **«Sin GPS»**.
- Vista pública (`VistaPublica`): chip **«Sin GPS»**.

Ambos salen de `estadoViaje(viaje, tramo, ahora)` sin `ultimoReporte`; la regla queda anotada y sin cambios, como pide el encargo.
