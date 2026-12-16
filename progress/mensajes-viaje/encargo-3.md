# Encargo: campana de mensajes (23, parte 3)

Reglas: `encargo-comun.md`. Archivos y orden: `reparto.md`. Informe: `informe-3.md`, con capturas a 1440 y 390 px y la tabla R-id → prueba.

Empiezas con tipos locales que copian la forma de R7 de la spec (`{ conversaciones, no_leidos, solo_lectura }`, con cada conversación trayendo al menos `viaje_id`, `folio`, `cliente`, `ultimo_mensaje` (`id`, `autor_nombre`, `origen`, `cuerpo`, `created_at`) y `no_leidos` —la lista exacta la fija la parte 1 en `contrato-listo.md` y pintas solo eso—) y API simulada; cuando la parte 1 publique `contrato-listo.md`, cambias a los tipos generados. Playwright con `E2E_PUERTO=4182`, con tus respuestas en tu propia prueba (`page.route`), sin tocar `web/e2e/api-sintetica.ts`.

## Qué construyes

- `CampanaMensajes`: campana **solo de mensajes** para el portal de cliente, montada en el marco del grupo cliente. Sondeo cada 30 s en primer plano, nunca SSE. Al abrir un aviso navega al viaje y marca la conversación como leída (`POST .../marcar-leida`). En solo lectura sigue mostrando lo no leído pero las marcas se deshabilitan con su mensaje (R12).
- En monitoreo, la misma campana de mensajes vive **dentro** del panel que ya trae la 12: segunda sección «Mensajes» junto a «Planificaciones», conservando el comportamiento y las pruebas existentes de planificaciones (R12). Al abrir un aviso de mensajes navega al viaje y marca como leída solo esa conversación.

## Piezas que se reusan (ruta y rama)

- Panel de la 12: `CampanaNotificaciones` (`feat/migracion-notificaciones:web/src/lib/ui/CampanaNotificaciones.tsx`, con su prueba gemela) — es el archivo que extiendes con la sección «Mensajes»; su sondeo de planificaciones usa `INTERVALO_SONDEO_MS = 30_000` (`feat/migracion-notificaciones:web/src/lib/api/notificaciones.ts:14,170`).
- Slot del marco: la rama 12 ya trae `campana?: ReactNode` en `MarcoApp` (`feat/migracion-notificaciones:web/src/lib/ui/MarcoApp.tsx:40`) y lo pasa solo para el grupo monitoreo desde `web/src/lib/auth/marco.tsx` (rama 12, líneas 75-77). En `main` ese slot **no** existe todavía: si tu base no trae la 12 fusionada, agregas la prop a `MarcoApp.tsx` (tuya solo en ese caso) y el paso **solo por el grupo cliente** en `marco.tsx` —sin la 12 tampoco agregas la prop para monitoreo: la sección «Mensajes» de monitoreo queda anotada (ver abajo) y no creas `CampanaNotificaciones.tsx` ni su prueba—.
- `useFase`/fase para `solo_lectura` ya viene en la respuesta de R7; no pidas la fase por tu cuenta para la campana.

## Trampas

- El cliente **nunca** toca el flujo SSE interno de monitoreo (eso es de la 18): tu campana de cliente es solo sondeo de `GET /api/v2/notificaciones/mensajes`. Si alguien propone `useEventos` aquí, está fuera de la spec (R12).
- «Otra parte» la decide el servidor (R7), no la UI: no filtres mensajes por origen en el cliente para calcular no leídos; pinta `no_leidos` y las conversaciones tal como llegan.
- Marcar al abrir: navega primero y marca después (o en paralelo sin bloquear la navegación); si la marca falla (p. ej. `solo_lectura`), la conversación sigue visible como no leída en el siguiente sondeo, sin romper la navegación.
- El contador se reinicia al cambiar de sesión/cuenta como en la campana de la 12 (mismo patrón `idSesion`): las queries de mensajes llevan la sesión en la clave, para que un cambio de cuenta no herede no leídos ajenos.
- No rompas las pruebas de la 12: `CampanaNotificaciones.test.tsx` debe seguir en verde con tu sección agregada; si una aserción de la 12 contaba hijos o textos del panel, ajústala solo en lo que la nueva sección cambia y deja el motivo en tu informe.

Si tu base **no** trae fusionada la 12 (compruébalo: existe `web/src/lib/ui/CampanaNotificaciones.tsx` y la prop `campana` en `MarcoApp`), entrega la campana de cliente completa y deja la sección «Mensajes» de monitoreo anotada en tu informe para cuando la 12 se fusione. No copies la feature 12 entera ni su migración.

## Requisitos y su prueba

- **R12** (`CampanaMensajes.test.tsx`, `notificaciones-mensajes.test.tsx`, sección nueva en `CampanaNotificaciones.test.tsx`, `web/e2e/mensajes-campana.spec.ts`): cliente ve solo mensajes con su conteo, sondea cada 30 s en primer plano (con timers falsos se afirma el intervalo y que en segundo plano no dispara), al abrir un aviso navega al viaje y marca leída, y en solo lectura las marcas se deshabilitan con el aviso correspondiente mostrando el mensaje de las marcas; monitoreo ve las dos secciones («Planificaciones» sigue comportándose como en la 12 y «Mensajes» muestra los suyos; en monitoreo, la sección «Mensajes» también sondea cada 30 s en primer plano y nunca abre un canal SSE). Si se rompe: el cliente ve planificaciones o usa SSE, abrir un aviso no marca leído, o la sección nueva rompe el panel de la 12.
- **R13 (tu parte)** (las mismas pruebas y el e2e a 1440/390): cargando con `Esqueleto`, vacío sin avisos, error con «Reintentar» conservando lo ya mostrado, textos largos partidos sin truncar, controles ≥ 44 × 44, foco visible y axe completo, sin desbordamiento. Si se rompe: un error de sondeo vacía la campana o un control baja de 44 px.

## No tocar

- `web/src/lib/ui/ConversacionViaje.tsx`, `DialogoAvisoOperador.tsx` y las rutas de detalle/Mis viajes (parte 2), `web/src/routes/_cliente.tsx` y `_monitoreo.tsx` (la campana entra por `marco.tsx`, como en la 12), la API y el contrato (parte 1).
- El comportamiento de planificaciones de la 12 salvo agregar la sección: ni su sondeo, ni su marcado, ni su `403` para clientes cambian.
