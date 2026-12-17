# Informe — última corrección de la campana (12)

Solo `web/`, sin commits. B6 no se tocó (`web/e2e/bitacora.spec.ts` intacto).
La corrida del e2e regeneró las capturas `campana-1440.png` y
`campana-390.png` de esta carpeta (quedan modificadas en el árbol).

## Qué se cambió

Todo en `web/src/lib/api/notificaciones.ts` salvo las pruebas:

- **B7 (R14):** la acción fallida (`ultimaAccionFallidaRef`) se olvida en
  cuanto su error deja de mostrarse: nuevo `errorDeAccionVisible` (el error
  de acción sin tapar por el éxito posterior) y un efecto que limpia el ref
  cuando deja de ser visible, sea cual sea la causa (sondeo bueno posterior
  —vía `exitoEn > errorDeAccionEn`—, otra acción —`hayErrorDeAccion` pasa a
  falso al resetear/pending—, cerrar/reabrir el panel —el hook sigue
  montado y manda la misma visibilidad—, cambio de sesión —el efecto por
  `idSesion` que ya existía, y además la visibilidad). «Reintentar» ya solo
  repite lo que el error que se ve dice: si la acción fallida se olvidó,
  solo refetch; si sigue visible, repite esa marca.
- **B8 (R15):** la sesión se fija al pulsar en el contexto de `onMutate`
  (`return { idSesion }`) y cada `onSuccess` compara ese contexto contra la
  sesión de su cierre; si la cuenta cambió mientras la marca estaba
  pendiente, no escribe caché ni vistos ni avisa. **Guardas quitadas:**
  - La guarda de sesión vieja de los dos `onSuccess` (comparaba contra
    `vistosPorCliente…idSesion` con la prop de cierre): inútil tras el
    redibujo, porque TanStack cambia el `onSuccess` pendiente por el de la
    sesión nueva. Queda sustituida por la del contexto.
  - `cancelQueries` de los dos `onMutate`: repetida (el `onSuccess` ya
    cancela lo en curso y escribe la respuesta); sin ella las 44 pruebas
    de la campana siguen en verde en la copia (ver mutaciones), así que
    se quitó. Lo que queda con prueba que falla sin eso:
    `activoRef` en los dos `onSuccess` (pruebas B5 de la app real, con la
    espera corregida abajo), el contexto de sesión (prueba B5 del hook,
    reforzada con la caché de la sesión activa), el `cancelQueries` de
    `onSuccess` en las dos mutaciones (corr 1 para lote; N11 para todas)
    y el `cancelRefetch: false` del reflector de foco (B4 ya lo cubría).
- **N10:** el `tag` del aviso nativo incluye los ids avisados:
  `planificaciones-${nuevas.map((n) => n.id).join("-")}`. Un segundo lote
  oculto vuelve a avisar y dos pestañas muestran el mismo aviso por lote.
- **N12:** corregido el comentario de `vistosPorCliente`: hay un solo
  `QueryClient` para toda la aplicación y la entrada guarda el `idSesion`
  por eso.

## Pruebas (nombres exactos)

Nuevas o reforzadas, todas en los archivos de la campana:

- `web/src/lib/ui/CampanaNotificaciones.test.tsx::R14/B7: con un lote nuevo llegado tras el fallo, reintentar no vuelve a marcar todas`
  — los cuatro pasos del informe con la app completa: «Marcar todas» → 500;
  sondeo bueno con el lote «Recién llegado» (el error desaparece); sondeo
  malo (vuelve el error genérico); «Reintentar» → no hay segundo
  `POST /marcar-todas`, sí un nuevo GET, sin toast de éxito y el contador
  queda en 2 sin leer.
- `web/src/lib/ui/CampanaNotificaciones.test.tsx::R14/B7: con un solo lote, reintentar tampoco repite el marcar todas fallido`
  — lo mismo con un solo lote (sin «Recién llegado»).
- `web/src/lib/ui/CampanaNotificaciones.test.tsx::R15/B5: cambiar a cliente_editor con la marca pendiente no navega ni repinta la sesión anterior`
  y `::R15/B5: cerrar sesión con la marca pendiente no navega ni repinta la sesión anterior`
  — reforzadas: tras `responderMarca()` se espera 250 ms a que la respuesta
  tardía se procese de verdad antes de afirmar cero claves (antes
  `waitFor` pasaba antes de que cayese). Sin la guarda `activoRef` ahora
  sí fallan (ver mutaciones).
- `web/src/lib/api/notificaciones.test.tsx::R15/B5 (hook): si la cuenta cambia con la marca pendiente, su respuesta no pisa la caché ni avisa`
  — reforzada: además de la caché de la sesión 1, se aserta la de la sesión
  activa (2), que debe seguir «Cuenta Dos» sin marcar.
- `web/src/lib/api/notificaciones.test.tsx::R14/N11: un sondeo que empezó durante «Marcar todas» no pisa la respuesta al terminar`
  — espejo de corr 1 para «Marcar todas»: sondeo en curso durante el
  marcado, termina primero el POST, el sondeo tardío llega con lo viejo y
  no pisa (`noLeidas` sigue 0).
- `web/src/lib/api/notificaciones.test.tsx::R16/N6+N8: el aviso de escritorio lleva tag y no sale con la pestaña visible; sondear lo mismo no repite el aviso`
  — reforzada (N10): tags `planificaciones-9` y `planificaciones-10` para
  lotes distintos, sin repetir con los mismos datos.
- `web/src/lib/ui/CampanaNotificaciones.test.tsx::N11: el éxito de las otras pantallas lleva el ícono de éxito y el aviso de la campana, el de campana`
  — vía `Confirmaciones`/`useConfirmacion`: aviso sin `esAviso` → ícono de
  éxito (`lucide-circle-check`); con `esAviso` → campana
  (`lucide-bell-ring`), acotado al toast visible.

Las dos primeras y el refuerzo del hook dieron rojo contra el código
anterior al arreglo (B7 repetía el POST; la respuesta tardía pisaba la
caché de la sesión 2; el tag era fijo), como manda el TDD del encargo.

## Mutaciones comprobadas en la copia (`/tmp/opencode/notif12-copia`, ya borrada)

Cada arreglo se quitó uno a uno en la copia y la prueba correspondiente
falló; restaurado el archivo, volvió el verde:

| Mutación | Prueba que cae |
|---|---|
| Quitar el efecto que olvida la acción fallida al dejar de verse el error | Las dos B7 (reintenta el POST no repetido) |
| Quitar `if (!activoRef.current) return;` (ambos `onSuccess`) | Las dos B5 de la app real (la lista reaparece en caché) |
| Quitar la comparación del contexto de sesión (ambos) | B5 (hook): la caché de la sesión 2 pasa a «Transportes del Norte» |
| Quitar `cancelQueries` del `onSuccess` de «Marcar todas» | N11 nueva (`noLeidas` vuelve a 1) |
| Quitar `cancelQueries` del `onSuccess` de lote | R16 (corr 1) preexistente |
| Tag fijo `"planificaciones"` | N6+N8 reforzada |
| Ícono único de campana en `Toast.tsx` | N11 del ícono de éxito |

Y al revés: quitar `cancelQueries` de los dos `onMutate` en la copia dejó
las 44 pruebas en verde, por lo que se quitó del código (guarda repetida).

## Resultados reales

- `pnpm vitest run src/lib/api/notificaciones.test.tsx src/lib/ui/CampanaNotificaciones.test.tsx`:
  **44/44**.
- `pnpm test` (toda la suite web): **724/724 en 81 archivos** (antes 720:
  +2 B7, +1 N11 de sondeo, +1 N11 de ícono).
- `pnpm typecheck`: exit 0. `pnpm lint`: exit 0.
- `E2E_PUERTO=4175 playwright test e2e/notificaciones.spec.ts`: **16/16**
  en los cuatro anchos.
- `bash scripts/format` sobre los tres archivos tocados: aplicado.
- `specs/migracion-notificaciones/traceability.md`: filas R14 y R15
  actualizadas con las pruebas nuevas y «pendiente» en el commit.

Sin tocar: `web/e2e/bitacora.spec.ts` (B6 es de la rama de la Bitácora),
`legacy/`, `api/`. Sigue sin comprobarse el aviso nativo en un navegador
real (sin escritorio en este entorno), igual que en la revisión.
