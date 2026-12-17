---
feature: "enlace-publico-seguimiento"
status: approved        # draft | approved
tags: [harness, spec]
---

# Requisitos — [[enlace-publico-seguimiento]]

> Notación EARS. Cada requisito tiene id único R<n>, inmutable una vez aprobado.
> Ver [[design]] para las decisiones técnicas y [[../../docs/architecture|architecture]]
> para las reglas de arquitectura que la implementación debe respetar.
> Usa el vocabulario y las reglas de [[../../docs/product|product]] (§5 y §6, con las
> decisiones del humano del 2026-12-15) y los tokens, componentes, estados y
> prohibiciones de [[../../docs/visual-direction|visual-direction]] (§3 a §9) con el
> detalle de [[../../docs/DISENO|DISENO]] (diálogo, interruptor, casilla y toast).
> Referencia de estructura (no código para copiar): `docs/referencia/capturas/08-compartir-seguimiento.webp`
> (el diálogo) y `15-enlace-publico.webp` (la vista pública), y el prototipo de
> `docs/referencia/prototipo/web/` (`share()` y `publicTrip()` en `app.js`). Si el
> prototipo y `visual-direction` no coinciden, manda `visual-direction`.
> Contexto: `feature_list.json` (id 19), `docs/product.md` §4 T5 (compartir el
> seguimiento), [[../migracion-auth-roles/requirements|migracion-auth-roles]]
> (extractor `Usuario`, guardas, doble factor), [[../migracion-lectura-viajes/requirements|migracion-lectura-viajes]]
> con su [[../migracion-lectura-viajes/design|design]] (qué datos del viaje da la API:
> folio, tramos con programados y reales, unidad, incidencias), la capacidad de
> escritura nativa de [[../migracion-convivencia-lectura/requirements|migracion-convivencia-lectura]] (id 11, dueña),
> los recibos de idempotencia y `bitacora_eventos` de
> [[../migracion-escritura-monitoreo/requirements|migracion-escritura-monitoreo]] (id 13, dueño),
> y el reparto de `progress/orden-api.md` y `progress/pantallas-componentes.md` (el `Dialogo` es de
> `pantalla-inicio`, 7; esta feature crea `Interruptor` y reusa `Casilla` y `Toast` de
> `migracion-escritura-monitoreo` (13), que reusan `motor-reglas` y `mensajes-viaje`;
> esta feature coloca el botón «Compartir» en el detalle del viaje y en Mis viajes
> reusando el espacio `acciones` de `ResumenMisViajes`, sin reabrir 9 ni 10; `mapa-en-vivo` 20 lo coloca en `FichaUnidad` — Enmienda técnica del 2026-12-16, aprobada por el leader con la aprobación general del humano del 2026-12-16).

Esta feature crea el enlace público de seguimiento de un viaje: lo generan monitoreo
(`admin`, `monitorista`) y el `cliente_editor` (función nueva, solo de viajes de sus
clientes y con las mismas opciones; decisión del humano del 2026-12-15); el
`cliente_lector` recibe 403. El enlace lleva un token aleatorio de 32 bytes,
vencimiento, permisos y revocación, con límite de peticiones. Quien abre el enlace no
tiene cuenta: ve el folio (nunca el `id` interno) y, por defecto, ningún dato del
operador. El mapa y la ETA son de `mapa-en-vivo` (20), que todavía no existe:
[[design]] dice qué ve quien abre el enlace mientras tanto, sin datos de mentira, y
cómo se agrega el mapa después.

## Términos

- **Enlace:** la fila que une un viaje con un token público, sus permisos
  (`mostrar_mapa`, `mostrar_horarios`, `mostrar_operador`), su vencimiento y su
  revocación. Vive solo en PostgreSQL, desde que se crea (ver [[design]]).
- **Token:** 32 bytes aleatorios del generador del sistema, en URL como base64url
  sin relleno (43 caracteres `[A-Za-z0-9_-]`). En base solo se guarda su huella.
- **Permisos:** `mostrar_mapa` (ruta y posiciones, cuando exista el mapa),
  `mostrar_horarios` (programado contra real por tramo) y `mostrar_operador`
  (nombre del operador; apagado por defecto).
- **Vigencia:** 24 horas, 7 días o 30 días desde la creación; por defecto 24 horas.
- **Enlace activo:** un enlace no revocado cuyo vencimiento no pasó.
- **Vista pública:** la ruta `web/src/routes/s.$token.tsx`, sin sesión.
- **Monitoreo:** `admin` y `monitorista`. **Roles cliente:** `cliente_editor` y
  `cliente_lector`. **Creador:** el usuario que generó el enlace.

## Requisitos funcionales

### Crear, ver, actualizar y revocar (con sesión)

- **R1**: WHEN un usuario de monitoreo o un `cliente_editor` pide `POST /api/v2/viajes/{id}/enlaces` con cabecera `Idempotency-Key` (UUID, recibos de `migracion-escritura-monitoreo`, 13) y cuerpo `{ mostrar_mapa, mostrar_horarios, mostrar_operador, vigencia }` THE SYSTEM SHALL: validar que el viaje existe y no está en la papelera (si no, 404 `no_encontrado`, el mismo que un viaje de otro cliente); validar permisos y vigencia (R5); aplicar idempotencia por `(actor, Idempotency-Key)` de modo que un reintento tras pérdida de respuesta devuelva el mismo enlace ya creado sin rotar el token (una rotación deliberada usa otra clave; la misma clave con otra huella da 409 `conflicto` y nunca recupera un token revocado); generar un token nuevo de 32 bytes, guardarlo con su huella, registrar el evento en `bitacora_eventos` (13, sin el token) y responder 201 con `{ "enlace": { "url", "mostrar_mapa", "mostrar_horarios", "mostrar_operador", "vence_el" } }`, donde `url` es la ruta relativa `/s/<token>` que la web completa con `location.origin` (sin variable de dominio; Enmienda técnica del 2026-12-16, aprobada por el leader con la aprobación general del humano del 2026-12-16). IF la capacidad de escritura nativa (`migracion-convivencia-lectura`, 11) está apagada THEN THE SYSTEM SHALL responder 503 `solo_lectura` (ver [[design]]).
- **R2**: WHEN un usuario con permiso de crear pide `GET /api/v2/viajes/{id}/enlaces` THE SYSTEM SHALL responder 200 con el enlace activo de ese viaje (`url`, permisos y `vence_el`) o 404 `no_encontrado` si no hay ninguno. Un viaje de otro cliente responde 404, nunca 403, para no confirmar que existe.
- **R3**: WHEN un usuario con permiso de crear pide `PATCH /api/v2/viajes/{id}/enlaces` con cabecera `Idempotency-Key` (sin `If-Match`, reusando el extractor de altas de `migracion-administracion`, 14; Enmienda técnica del 2026-12-16, aprobada por el leader con la aprobación general del humano del 2026-12-16) y permisos o vigencia nuevos THE SYSTEM SHALL actualizar el enlace activo conservando los valores previos de los permisos y vigencia omitidos (R5; el token y la creación no cambian), registrar el evento en `bitacora_eventos` (13, sin el token) y responder 200 con el enlace. Sin enlace activo responde 404 `no_encontrado`. IF la capacidad de escritura nativa (`migracion-convivencia-lectura`, 11) está apagada THEN THE SYSTEM SHALL responder 503 `solo_lectura`.
- **R4**: WHEN un usuario con permiso de crear pide `DELETE /api/v2/viajes/{id}/enlaces` THE SYSTEM SHALL revocar el enlace activo, registrar el evento en `bitacora_eventos` (13, sin el token) y responder 204. Desde ese momento el token responde 404 en la vista pública (R8). Sin enlace activo responde 404 `no_encontrado`. IF la capacidad de escritura nativa (`migracion-convivencia-lectura`, 11) está apagada THEN THE SYSTEM SHALL responder 503 `solo_lectura`. Con la unidad o el cliente del viaje inactivos el enlace no abre y este `DELETE` responde 404: es un límite aceptado, y al reactivarlos el enlace vuelve a servir si no venció (enmienda técnica del leader tras la revisión, 2026-12-16).
- **R5**: IF el cuerpo de crear o actualizar trae permisos que no son booleanos o una vigencia distinta de `24h`, `7d` o `30d` THEN THE SYSTEM SHALL responder 400 `datos_invalidos` que nombra el parámetro y su regla («Revisa «vigencia»: usa 24h, 7d o 30d.»), sin crear ni cambiar nada. En `POST` (crear), los permisos omitidos valen `mostrar_mapa: true`, `mostrar_horarios: true`, `mostrar_operador: false` y la vigencia omitida vale `24h`. En `PATCH` (actualizar), los permisos y vigencia omitidos conservan el valor que ya tenía el enlace activo. Un `PATCH` con una vigencia que, contada desde la creación, ya pasó responde el mismo 400 sobre `vigencia` y no cambia nada. Los espacios alrededor del valor se quitan antes de validar, como en las demás escrituras. (enmienda técnica del leader, 2026-12-16).
- **R6**: WHILE un `cliente_editor` crea, lee, actualiza o revoca un enlace THE SYSTEM SHALL filtrar por los clientes del usuario: un viaje de otro cliente responde 404 `no_encontrado` (R1–R4) y RLS lo refuerza como segunda barrera. Un `cliente_lector` recibe 403 `sin_permiso` en las cuatro rutas.

### Vista pública (sin sesión)

- **R7**: WHEN alguien abre `GET /api/v2/s/{token}` con un token con formato válido de un enlace activo THE SYSTEM SHALL responder 200 con el viaje filtrado por sus permisos y nada más: `folio`, `economico` (sin placas), ruta por tramo (origen, lugar de carga, destino, `tramo_numero`), `estado` con su `con_retraso`, y según permisos: el nombre del operador solo con `mostrar_operador`, y los programados, reales y diferencias por tramo solo con `mostrar_horarios`. Nunca devuelve el `id` interno, `cliente_id`, `unidad_id`, placas, teléfonos, equipos, `operador_monitoreo`, correos ni incidencias con datos internos. La respuesta trae además, siempre, `mostrar_mapa` (el permiso, para que la página sepa si ese espacio existe) y `tramo_en_curso` (el número del tramo en curso según su estado real, con la misma regla de Mis viajes), porque sin horarios la página no puede deducirlo (enmienda técnica del leader tras la revisión, 2026-12-16).
- **R8**: IF el token no tiene el formato de Términos, no existe, está revocado o venció THEN THE SYSTEM SHALL responder 404 con el mismo cuerpo en todos los casos (`{"error":{"code":"no_encontrado","message":"Este enlace venció o no está disponible."}}`), sin decir cuál de los cuatro pasó. La comparación del token usa tiempo constante. También un token que no es texto UTF-8 válido da ese mismo 404 (enmienda técnica del leader tras la revisión, 2026-12-16).
- **R9**: WHILE se sirve la vista pública THE SYSTEM SHALL: no indexarla (`X-Robots-Tag: noindex` en la API pública y `<meta name="robots" content="noindex">` en `s.$token.tsx`, fuera del mapa del sitio); limitarla a 120 peticiones por minuto por IP (pasado el límite, 429 `limite` con `Retry-After` y mensaje «Espera un minuto y vuelve a intentarlo.»); y no registrar ningún acceso en la bitácora (las lecturas anónimas no dejan rastro de quién miró). Toda petición a la ruta cuenta para el límite, también las de un token con formato inválido. El HTML de `/s/*` y la API pública responden `Referrer-Policy: no-referrer` en el servidor completo, desde la primera respuesta, para que el token no viaje en el `Referer` de los recursos; `X-Robots-Tag: noindex` va en las dos. `Retry-After` se redondea hacia arriba: pasado ese tiempo, la siguiente petición entra (enmienda técnica del leader tras la revisión, 2026-12-16).
- **R10**: WHILE `mapa-en-vivo` no existe THE SYSTEM SHALL mostrar en la vista pública la ruta, el folio, el económico, el chip de estado y, con `mostrar_horarios`, la tabla de programado contra real por tramo (reusa el compuesto de `pantalla-detalle-viaje`, 9); la Cita en lugar de la ETA; y en el lugar del mapa el `Vacio` de `pantalla-inicio` con «El mapa en vivo todavía no está disponible.» WHEN `mapa-en-vivo` exista y el permiso `mostrar_mapa` esté activo THE SYSTEM SHALL mostrar el mapa con la leyenda siempre visible y la ETA. Sin el permiso `mostrar_mapa` la página no dibuja ese espacio ni habla del mapa. El chip nunca dice «Sin GPS»: un viaje en curso sin posición se muestra «En curso», o con su retraso, porque quien recibe el enlace no puede hacer nada con ese dato. En un celular, programado, real y diferencia se ven sin desplazar hacia los lados (enmienda técnica del leader tras la revisión, 2026-12-16).

### Diálogo «Compartir seguimiento» (reusa `Dialogo` de la 7)

- **R11**: WHEN el usuario abre «Compartir seguimiento» en el detalle o en Mis viajes THE SYSTEM SHALL mostrar el `Dialogo` de `pantalla-inicio` (7) con: título «Compartir seguimiento», subtítulo «<folio> · <origen> → <destino>», el enlace con el botón «Copiar» (44 × 44, nombre «Copiar enlace»), tres `Interruptor` con su etiqueta («Mapa de la ruta», «Horarios programados y reales», «Nombre del operador»), un `Campo` de selección «Vigencia del enlace» (`24 horas`, `7 días`, `30 días`), el aviso informativo «No se envían correos ni mensajes. Comparte el enlace por tu cuenta.» y las acciones «Cancelar» (texto), «Vista previa» (borde) y «Crear enlace» (principal; «Guardar cambios» cuando ya hay enlace, más «Desactivar enlace» destructivo). Sin sección de destinatarios: el prototipo la trae para la demo, la app real no envía nada. La opción «Sin cambio» dice la fecha y la hora en que vence (enmienda técnica del leader tras la revisión, 2026-12-16).
- **R12**: WHEN se crea, actualiza, copia o desactiva un enlace THE SYSTEM SHALL confirmar con el `Toast` (reusado de `migracion-escritura-monitoreo`, 13: `negro`, `CircleCheck`, `role="status"`): «Enlace creado. Cópialo y compártelo por tu cuenta.», «Cambios guardados en el enlace.», «Enlace copiado.» o «Enlace desactivado.» IF copiar falla (portapapeles denegado) THEN THE SYSTEM SHALL seleccionar el texto del enlace y mostrar «No se pudo copiar. Selecciónalo y usa Ctrl C.».
- **R13**: THE SYSTEM SHALL ofrecer `Interruptor` (sobre el `switch` de Base UI, como `Casilla` sobre `checkbox`, sin `shadcn/switch.tsx`; Enmienda técnica del 2026-12-16, aprobada por el leader con la aprobación general del humano del 2026-12-16): apagado con borde `borde-control`, encendido en `acento`, objetivo de 44 × 44 con su etiqueta y foco visible de 2 px en `acento`. Lo crea esta feature; lo reusa `motor-reglas` (18). La `Casilla` (sobre el `checkbox`) y el `Toast` (sobre el `toast` de Base UI, sin `sonner`) los crea `migracion-escritura-monitoreo` (13) y esta feature los reusa; también los reusan `motor-reglas` (18) y `mensajes-viaje` (23).
- **R14**: WHILE cualquier pantalla huésped muestra «Compartir seguimiento» (detalle del viaje, Mis viajes en el espacio `acciones` de `ResumenMisViajes`, o ficha de unidad de `mapa-en-vivo` 20) THE SYSTEM SHALL abrir este diálogo con el viaje en curso: esta feature entrega el diálogo, el botón con su nombre único («Compartir seguimiento», nunca «Compartir ETA»), el gancho que carga y guarda el enlace y la colocación del botón en el detalle del viaje y en Mis viajes sin reabrir 9 ni 10 (Enmienda técnica del 2026-12-16, aprobada por el leader con la aprobación general del humano del 2026-12-16). El botón no se dibuja sin enlace posible: viaje en la papelera o, para un `cliente_editor`, viaje de otro cliente.

### Estados, accesibilidad y verificación visual

- **R15**: WHILE se usa el diálogo o la vista pública con teclado, lector de pantalla o `prefers-reduced-motion` THE SYSTEM SHALL: llevar el foco visible de 2 px en `acento` en el orden del documento, con `Esc` que cierra el diálogo y devuelve el foco al botón que lo abrió; exigir 44 × 44 en botones, interruptores, casilla, selección y marcadores; anunciar cada estado con texto e ícono (nunca solo con color); y quitar el movimiento con `prefers-reduced-motion`.
- **R16**: IF el diálogo falla (la creación, el guardado o la copia fallan; la sesión vence) THEN THE SYSTEM SHALL mostrar qué pasó y cómo seguir junto a donde ocurrió («No se pudo crear el enlace. Vuelve a intentarlo.» con «Reintentar»; ante 401, «Tu sesión venció. Vuelve a entrar.»), con `role="alert"`; un error nunca va solo en un toast. IF la vista pública no tiene viaje (R8) THEN THE SYSTEM SHALL mostrar el `Vacio` con «Este enlace venció o no está disponible.» sin prometer otro. IF al guardar o desactivar la API responde que ese enlace ya no existe o cambió THEN THE SYSTEM SHALL decir «Ese enlace ya no está activo.», volver a consultar y dejar de ofrecer la URL anterior (enmienda técnica del leader tras la revisión, 2026-12-16).
- **R17**: WHEN corre la prueba de Playwright (infraestructura de la 7, con axe) THE SYSTEM SHALL comprobar la estructura contra `08-compartir-seguimiento.webp` y `15-enlace-publico.webp` sin comparar píxeles: el diálogo existe con sus regiones (título, enlace con «Copiar», tres permisos, vigencia, aviso, tres acciones) y sin destinatarios; la vista pública existe sin sesión con sus regiones y sin `id`, placas, teléfonos ni operador salvo permiso; el contraste es AA con axe, no hay desbordamiento horizontal y cada objetivo mide 44 × 44. Las capturas quedan como artefacto para el reviewer (C11).
- **R18**: WHILE la web llama a `/api/v2` con sesión THE SYSTEM SHALL usar el cliente `openapi-fetch` tipado de `migracion-lectura-viajes` (con el Bearer de Clerk y un solo cierre de sesión ante 401); la vista pública usa su propio cliente sin sesión contra `GET /api/v2/s/{token}` y nunca envía el token de Clerk. La guarda raíz admite `/s/<token>` sin sesión y no consulta Clerk ni `/api/v2/fase` en esa ruta (Enmienda técnica del 2026-12-16, aprobada por el leader con la aprobación general del humano del 2026-12-16).
- **R19**: WHEN un viaje con enlace activo se envía a la papelera (`migracion-escritura-monitoreo`, 13) THE SYSTEM SHALL revocar su enlace activo en la misma transacción, registrar el evento en `bitacora_eventos` (13, sin el token) y responder 404 en la vista pública (R8) desde ese momento. Al restaurar el viaje el enlace no revive: para compartirlo hay que crear uno nuevo (R1).

## Fuera de alcance

- El mapa, las posiciones GPS y la ETA (`mapa-en-vivo`, 20): R10 dice el interino y R7 ya reserva el permiso `mostrar_mapa`.
- Las reglas y acciones propuestas (`motor-reglas`, 18) y sus diálogos: reusan `Dialogo` de la 7, `Interruptor` de esta feature y `Casilla` y `Toast` de la 13.
- Los mensajes del viaje (`mensajes-viaje`, 23): el aviso «Avisar al cliente» del prototipo y su envío pertenecen a esa feature, no a este diálogo.
- Enviar el enlace por correo o SMS: la app no envía nada; quien genera el enlace lo comparte por su cuenta (R11, R12).
- La bitácora general (`pantalla-bitacora`, 24) y los informes (`migracion-importar-informes`, 16).
- Cambiar la API de lectura: los huecos de [[design]] se proponen a otra feature, no se resuelven aquí.
- El botón «Compartir» en `FichaUnidad` de `mapa-en-vivo` (20): esa feature lo coloca con lo que entrega R14. Esta feature coloca el botón en el detalle del viaje y en Mis viajes (en `acciones` de `ResumenMisViajes`) sin reabrir 9 ni 10 (Enmienda técnica del 2026-12-16, aprobada por el leader con la aprobación general del humano del 2026-12-16).

## Decisiones (2026-12-16)

1. **Decidido el 2026-12-16** (recomendación aceptada): vigencias 24 horas, 7 días y 30 días, con 24 horas por defecto (R5).
2. **Decidido el 2026-12-16** (recomendación aceptada): un enlace activo por viaje (R1–R4). Crear con uno activo lo reemplaza (mismo viaje, token nuevo); guardar cambia permisos y vigencia; desactivar lo revoca y el siguiente crear genera otro token.
3. **Decidido el 2026-12-16** (recomendación aceptada): permisos por defecto mapa y horarios activos, operador apagado (R5, R7). El operador apagado lo exige `product.md` §6; mapa y horarios activos son los del prototipo.
4. **Decidido el 2026-12-16** (recomendación aceptada): revoca quien puede crear (R4): monitoreo cualquiera, `admin` incluido; `cliente_editor` solo en viajes de sus clientes, sin limitarlo al creador.
5. **Decidido el 2026-12-16** (recomendación aceptada): textos «Crear enlace», «Guardar cambios», «Desactivar enlace» y el aviso sin envíos (R11, R12), los textos de R11 y R12.
6. **Decidido el 2026-12-16** (recomendación aceptada): la vista pública omite el nombre del cliente y las placas (R7): folio y económico, sin cliente, sin placas y sin teléfonos.
7. **Decidido el 2026-12-16** (recomendación aceptada): sin sección de destinatarios ni envío desde la app (R11): la app no envía correos ni mensajes; quien genera el enlace lo comparte por su cuenta.
8. **Decidido el 2026-12-16** (recomendación aceptada): al enviar un viaje a la papelera se revoca su enlace activo y, tras restaurar, hay que crear uno nuevo (R19; `migracion-escritura-monitoreo`, 13 R24). Mientras está en papelera responde 404 (R7/R8); al restaurar el enlace no revive (`product.md` §6, «Papelera»).

## Aprobación

- [x] Aprobado por humano (fecha: 2026-12-16) — aprobada por el leader con la aprobación general del humano del 2026-12-16 (AGENTS.md §3): las preguntas quedaron decididas con la recomendación de `progress/preguntas-negocio.md`
