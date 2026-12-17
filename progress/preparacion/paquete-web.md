# Qué pesa en el paquete principal de la web (unión `todo-union` @a7be938)

Método: copia de `web/` en la carpeta temporal (sin `node_modules`, enlazado al del worktree,
sin tocar el árbol), construcción de producción ahí con un script propio sobre la salida de
Rollup (`renderedLength` por módulo), y el paquete principal calculado como manda
`web/src/salida-del-build.test.ts:195-211` (chunk de entrada más sus imports estáticos, sin
repetir). Mi medición de la base: **492 378 bytes** (`index` 491 788 + `rolldown-runtime` 590;
el encargo citaba 491 740, diferencia menor de árbol/medición). Los bytes «estimados» por
módulo reparten el total en proporción al `renderedLength`; los ahorros de candidatos son
medidos reconstruyendo la copia con cada cambio, en bytes reales del paquete principal.

## Los 20 módulos más pesados del paquete principal (base)

| # | Módulo | Renderizado | ≈ Minificado | Por qué entra al arranque |
|---|---|---|---:|---|
| 1 | `react-dom/cjs/react-dom-client.production.js` | 531 276 | 219 714 | `src/main.tsx:3` (`createRoot`). Ineludible. |
| 2 | `tailwind-merge/dist/bundle-mjs.mjs` | 62 544 | 25 866 | `src/lib/utils.ts` (`cn()` con `extendTailwindMerge`); `cn` lo usan `Boton`, `Tarjeta`, `shadcn/button`, etc., varios en el principal. |
| 3 | `@tanstack/router-core/dist/esm/load-client.js` | 36 266 | 14 998 | `src/router.ts` + `routeTree.gen.ts` + `__root.tsx` (entrada). |
| 4 | `@tanstack/router-core/dist/esm/router.js` | 34 238 | 14 159 | Ídem. |
| 5 | `@base-ui/react/floating-ui-react/components/FloatingFocusManager.mjs` | 21 372 | 8 839 | Lo arrastra el primitivo Dialog de Base UI vía `src/lib/ui/Dialogo.tsx` (compartido por muchos chunks diferidos y subido al de entrada). |
| 6 | `@tanstack/router-core/dist/esm/new-process-route-tree.js` | 17 889 | 7 398 | Router (entrada). |
| 7 | `react/cjs/react.production.js` | 16 099 | 6 658 | `src/main.tsx`. |
| 8 | `@base-ui/react/floating-ui-react/hooks/useDismiss.mjs` | 15 921 | 6 584 | Dialog (ver #5). |
| 9 | `@base-ui/react/toast/root/ToastRoot.mjs` | 13 389 | 5 537 | `src/lib/ui/Toast.tsx` (`Confirmaciones` se monta en los layouts `_monitoreo.tsx:4` y `_cliente.tsx:4`). |
| 10 | `@tanstack/query-core/.../queryObserver.js` | 13 283 | 5 493 | `src/main.tsx` (`QueryClient`) y `aplicacion`. |
| 11 | `openapi-fetch/dist/index.mjs` | 12 722 | 5 261 | `src/lib/auth/api.ts` (cliente tipado de toda la app). |
| 12 | `@tanstack/query-core/.../query.js` | 11 131 | 4 603 | Query (arriba). |
| 13 | `@tanstack/react-router/dist/esm/link.js` | 10 611 | 4 388 | `EnlaceBoton`, `Link` de rutas shell. |
| 14 | `@base-ui/react/utils/popups/popupStoreUtils.mjs` | 10 134 | 4 191 | Dialog/Toast (Base UI). |
| 15 | `@tanstack/history/dist/esm/index.js` | 10 118 | 4 184 | Router (entrada). |
| 16 | `@base-ui/react/toast/store.mjs` | 9 775 | 4 043 | `Toast.tsx` (manager). |
| 17 | `scheduler/cjs/scheduler.production.js` | 9 176 | 3 795 | React DOM. |
| 18 | `@tanstack/query-core/.../queryClient.js` | 8 636 | 3 571 | Query (arriba). |
| 19 | `@base-ui/utils/useScrollLock.mjs` | 7 400 | 3 060 | Dialog (Base UI). |
| 20 | `@base-ui/react/floating-ui-react/utils/tabbable.mjs` | 6 541 | 2 705 | Dialog (Base UI). |

Por paquete (estimado minificado): `react-dom` ≈222 851; `@base-ui/react` ≈73 087 +
`@base-ui/utils` ≈13 571; `@tanstack/router-core` ≈48 010 + `@tanstack/react-router` ≈16 449 +
`@tanstack/history` ≈4 184; `@tanstack/query-core` ≈26 607; `tailwind-merge` ≈25 866;
nuestro `src/` ≈25 344 (el módulo propio más grande es `src/lib/dominio/fechas.ts`, ≈2 127);
`react` ≈7 308; `lucide-react` ≈5 405; `openapi-fetch` ≈5 261.

Ya fuera del principal (medido en la misma construcción): la campana de notificaciones vive en
el chunk diferido del marco (`marco-*.js`, 122 751 bytes; ningún módulo suyo aparece en el
principal), `DialogoCompartir` va en su propio chunk (13 509), y `zod`/TanStack Form van en
chunks de ruta (`planificar-*.js` 179 173). Es decir: lo que sugiere el encargo para la campana,
los diálogos de ruta y los formularios **ya está diferido**; lo que queda en el principal de
esas familias es el `Dialogo` genérico y la vista del `Toast`, compartidos por casi todo.

## Candidatos medidos (uno por uno en la copia, y combinados)

| # | Cambio exacto | Principal tras el cambio | Ahorro | Riesgo |
|---|---|---:|---:|---|
| X1 | `cn()` sin `tailwind-merge`: en `src/lib/utils.ts` dejar solo `clsx` (`return clsx(entradas)`), sin `extendTailwindMerge`. | 460 996 | **−31 382** | **Medio-alto visual:** dejan de resolverse choques de clases Tailwind (p. ej. `px-2` del componente contra `px-4` del que lo usa): ambas clases quedan y manda el orden en la hoja generada, no la intención. Puede cambiar botones, chips y tarjetas sin romper ninguna prueba. Solo como reserva. |
| X2 | `Dialogo` diferido: mover el contenido actual de `src/lib/ui/Dialogo.tsx` a `DialogoInterno.tsx` (export por defecto) y dejar en `Dialogo.tsx` un envoltorio `React.lazy` con `<Suspense fallback={null}>` que devuelve `null` si `abierto` es `false` (mismas props). | 453 618 | **−38 760** | **Bajo-medio:** la primera apertura espera a que cargue el chunk (parpadeo nulo con `fallback={null}`; el foco inicial se aplica al montar el interno, ya cargado). Sin conexión, el diálogo no abre si el chunk nunca llegó. Mitigación opcional: prefetch al montar botones que abren diálogo frecuente. Las pruebas deben esperar al diálogo en vez de asumirlo síncrono. |
| X3 | Vista del `Toast` diferida: mover el componente `Toast` (portal/viewport) de `src/lib/ui/Toast.tsx` a `ToastVista.tsx` y cargarlo con `React.lazy` + `Suspense fallback={null}` dentro de `Confirmaciones`; el proveedor y el manager quedan en el principal. | 481 322 | **−11 056** | **Bajo:** la primera confirmación se encola en el manager y se ve cuando carga la vista (retraso de red); sin conexión puede no verse nunca. Mitigación: prefetch en `requestIdleCallback` tras montar (sigue fuera del paquete principal medido). |
| X1+X2 | Ambas. | 422 266 | −70 112 | Suma de riesgos X1 y X2. |
| X2+X3 | Ambas (sin tocar `cn`). | **431 922** | **−60 456** | Suma de riesgos X2 y X3, ambos bajos. |
| X1+X2+X3 | Las tres. | 400 600 | −91 778 | El máximo medido; incluye el riesgo visual de X1. |

No merecen la pena: `fechas.ts` ≈2 127 y los módulos propios del principal ≈25 344 en total
(diferirlos rompería el arranque de la sesión); `openapi-fetch` ≈5 261 es el cliente de toda la
app; la campana completa y los diálogos de ruta ya están fuera (0 bytes del principal), y para
la campana de mensajes de la 23 basta seguir el patrón actual —importarla desde `marco.tsx`, que
ya cae en el chunk diferido del marco— para que tampoco pese en el principal.

## Recomendación: conjunto mínimo bajo 440 000 con el menor riesgo

**X2 + X3 = 431 922 bytes** (margen de 8 078 bajo el objetivo; 60 456 menos que la base).
Son los dos cambios de menor riesgo (ninguno toca estilos ni comportamiento visible salvo una
primera carga diferida) y no dependen de que la 15 conserve o no su `tailwind-merge`.

Condiciones para que siga bajando de ahí con la 23, la 16, la 18 y la 20:

- Que ninguna feature nueva importe nada pesado desde `main.tsx`, `router.ts`,
  `routes/__root.tsx`, los layouts `_monitoreo.tsx`/`_cliente.tsx` o `lib/auth/*` que hoy están
  en el principal: todo componente nuevo va en su ruta (chunk diferido por el plugin de router)
  o detrás de un `React.lazy` como X2/X3.
- La campana de mensajes de la 23 entra por `marco.tsx`, que ya vive en el chunk diferido del
  marco: costo en el principal ≈ 0 si no se importa desde ningún módulo del principal.
- Si en el futuro el margen de 8 078 no alcanza, X1 (`cn` sin `tailwind-merge`, −31 382 medido)
  deja el principal en ≈400 600 con X2+X3, asumiendo el riesgo visual descrito y pasándolo por
  las capturas de todas las pantallas antes de aplicarlo.

## Decisión del leader (2026-12-16)

No se cambia nada todavía. Lo nuevo de la 23, la 16, la 18 y la 20 entra en el archivo de su ruta o en el del marco, que no cuentan para el límite. Si una feature pasa de 495 000 bytes en el principal, aplica **X2** (el diálogo se carga al abrirlo, 38 760 bytes menos) en su propia rama, con sus pruebas. X3 es la siguiente. X1 no se usa: puede cambiar el aspecto de los componentes sin que falle ninguna prueba.
