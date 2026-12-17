# Informe corrección web (2ª vuelta) — pantalla-bitacora (24)

2026-12-16, según `encargo-correccion-web-2.md`. Solo `web/` y este informe; sin commits. Pruebas nuevas sin renombrar las existentes (dos aserciones de texto se actualizaron a las etiquetas nuevas: «Estado: Completado → En curso» en el dominio/`BitacoraViaje` y el texto exacto del límite de páginas).

## Cambios

1. **N3 demostrado con el router real.** La sincronización del campo Folio ya no marca el valor recortado como «ya en la URL» al disparar el debounce: guarda lo último enviado en una referencia (`folioPendienteRef`) y solo lo da por sincronizado cuando la URL aterriza con ese valor recortado, conservando el texto exacto del campo (con su espacio) durante toda la espera. Si la URL cambia por otra vía («Atrás», «Limpiar filtros» u otro enlace), el campo sí se actualiza desde la URL.
2. **Listas de ids del mismo tamaño.** Con la misma cantidad y distintos ids, la línea dice «Clientes: 1 → 1 (con cambios)» en vez de «1 → 1» a secas.
3. **Códigos en los valores.** Los estados se leen con su etiqueta («Completado → En curso», «Programado» para `planificado`, «Pendiente», «Cancelado»…) y los nombres de `campos_cambiados` pasan por `etiquetaDeCampo` («Teléfonos, Correos»). Los textos libres (folio, nota, motivo, nombres, origen y destino) no se alteran.
4. **Claves repetidas.** `aplanar` ahora devuelve hojas en orden conservando duplicados y `cambiosDeEvento` empareja por ocurrencia: si dos objetos anidados traen el mismo campo, se muestran las dos líneas.
5. **Texto del límite:** «Hay más de 10 000 páginas. Acota los filtros para ver eventos más antiguos.»

## Pruebas nuevas (nombres exactos)

Rojo primero en todas (dominio: 5 fallos nuevos más las aserciones de etiqueta; ruta: N3 y N4 en rojo):

- `bitacora.test.ts::N2-web2/R8: una lista de ids del mismo tamaño con distintos ids dice «(con cambios)»`
- `bitacora.test.ts::N2-web2/R8: un código de estado se lee con su etiqueta, no con el código interno`
- `bitacora.test.ts::N2-web2/R8: dos objetos anidados con el mismo campo muestran las dos líneas`
- `-bitacora.test.tsx::N3/R10: durante toda la espera el campo nunca pierde lo escrito; limpiar sí lo vacía` — con el router real (`RouteBitacora`, `createMemoryHistory`), timers falsos: teclea «TN », vence el debounce y afirma el valor **durante** la navegación (antes de que la URL aterrice), tras aterrizar, sigue con «48» hasta buscar «TN 48», y «Limpiar filtros» sí vacía el campo. En rojo llegó a perder el espacio (`expected 'TN' to be 'TN '`).
- `-bitacora.test.tsx::N4/R13: el número de páginas no pasa de 10000 y en la última pide acotar los filtros` (actualizada al texto exacto del punto 5)

Las pruebas de la vuelta anterior (B2/B3/B4/N2/N4 ya existentes, sin renombrar) siguen en verde; las aserciones de texto de estado se actualizaron a las etiquetas nuevas.

## Qué rompí para verlas fallar

- **Rojo inicial:** antes de implementar, la corrida de dominio+ruta dio **9 fallos** (las 5 de B2 por las etiquetas nuevas, «(con cambios)», duplicados, N3 y N4) y 21 verdes.
- **B4 (vuelta anterior, revalidado):** quitar todos los `wrap-anywhere` de `BitacoraGeneral.tsx` y correr el e2e B4 a 390 px **falla** (los párrafos quedan en una línea, altura ≤ 44); restaurado el archivo, pasa a 390 y 1440 px. La medición final usa la altura de los párrafos con el texto largo (ver informe anterior).

## Resultados reales

- `pnpm --dir web test` → **71 archivos, 614 pruebas, todas pasan**.
- `pnpm --dir web typecheck` → sin errores. `pnpm --dir web lint` → sin avisos.
- `bash scripts/format --check` sobre lo tocado → «OK formato al día». `git diff --check` sin errores.
- `E2E_PUERTO=4174 pnpm --dir web test:e2e e2e/bitacora.spec.ts` → **20/20 pasan** (35,7 s, los cuatro anchos).
- **Capturas:** Playwright reescribió `bitacora-1440.png` y `bitacora-390.png`. Comparadas a la vista contra las versionadas, no cambiaron de contenido ni de layout; solo difiere la hora del banner («Datos de las 16:50/16:51» frente a «15:14»). Las restauré a su contenido versionado, así que no quedan cambios en esas dos capturas.
- `./init.sh` completo: no corrí (el encargo pide `pnpm --dir web test`; la suite completa la corre quien integra).
