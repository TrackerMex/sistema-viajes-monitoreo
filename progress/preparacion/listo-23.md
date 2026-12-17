# Lista actualizada de la 23 (mensajes-viaje) sobre la base real

Fecha: 2026-12-16. Solo lectura en los repos; este es el único archivo escrito.
Árboles contrastados: la raíz principal (`main` @54f0e22, trae la 14 con `0012`, **todavía no**
la 12 ni la 24), el worktree `notificaciones-12` (`feat/migracion-notificaciones` @002eff8, que
ya trae unidas 14 + 24 (`0013_bitacora_global`) + 12 (`0014_notificaciones`), y cuyo contenido
ya se ensayó unido en `integracion/ensayo` @90dd1ad), `enlace-19` (`feat/enlace-publico-seguimiento`,
con `0016_enlaces` y trabajo en curso sin fusionar) y `portal-15` (`0015_portal_cliente`, con
trabajo en curso). Cuando se abra `mensajes-23`, su base será un `main` con 12 y 24 ya unidas —
es decir, el árbol de `notificaciones-12`—, así que las citas de abajo salen de ese árbol salvo
que se diga lo contrario.

## 1. Dónde está hoy cada pieza que el reparto da por hecha

| Pieza | Dónde está hoy (archivo:línea, firma) | Estado |
|---|---|---|
| Sesión y roles | `api/src/routes/auth.rs:45` `impl FromRequestParts<AppState> for Usuario` (401/403/doble factor) | Existe (main y 12). Sin cambios. |
| Fase genérica (11) | `api/src/routes/escritura.rs:12` `pub struct EscrituraNativa<const NOTIFICACIONES: bool = false>`; `api/src/db/fase.rs:58` `pub async fn confirmar_escritura(tx: &mut impl TransaccionDeEscritura)` | Existe. |
| Fase de marcas (12) | `api/src/routes/escritura.rs:15` `pub type EscrituraDeNotificaciones = EscrituraNativa<true>`; `api/src/error.rs:34,92,125` `SoloLecturaNotificaciones` (503, código `solo_lectura`) y `:160-161` el mensaje exacto de R8 («La aplicación está en modo solo lectura durante la convivencia. Las marcas de lectura se habilitarán tras el corte.») | Existe en la rama 12; **no está en el `main` de hoy**. Al arrancar la 23 sobre el futuro `main` estará, sin copiar nada. |
| `solo_lectura` derivado en servidor | `api/src/db/estado_copia.rs:5` `pub async fn para_usuario(...)`, usado en `api/src/casos/notificaciones/listar_planificaciones.rs:28-42` (si la lectura de fase falla, `true`) | Existe (12). La 23 debe copiar este patrón para R7; la spec no lo dice (ver C5). |
| `EnvioDeAlta` (14) | `api/src/routes/envio.rs:24-27` `pub struct EnvioDeAlta { pub clave: String, pub cuerpo: Value }`, impl `FromRequest` en `:36`. El `Envio` completo sigue en `:16-20` (`clave`, `version`, `cuerpo`) | Existe en `main` y en la 12 (la 14 ya está fusionada en ambas). **La copia condicional del reparto ya no aplica.** |
| Recibos (13) | `api/src/db/recibos.rs:17` `Recibo::nuevo(actor, clave, operacion, version, cuerpo)`, `:38 reservar(&self, tx)`, `:49 anterior(&self, tx) -> Option<(i16, String)>`, `:66 para_cliente`, `:74 confirmar` | Existe. Sin cambios. |
| Orden 405 | `api/src/routes/respuestas.rs:16-21` `solo_get` (pone `Allow: GET` y rechaza todo lo demás, incluido HEAD); `method_not_allowed_fallback` + `AppError::MetodoNoPermitido` en `api/src/routes/notificaciones.rs:47` (**sin** cabecera `Allow`); patrón `sin_head` de la 14 en `api/src/routes/administracion.rs:41,46,60` para rutas GET+POST | Existe, pero **ningún patrón actual pone `Allow` en rutas solo-POST ni en GET+POST**: sigue siendo pieza de la 23 (D1 sin cerrar en la spec; ver C4). La 19 ya lo resolvió en su árbol con un handler propio (`routes/enlaces.rs:50-52` en `enlace-19`): `([(header::ALLOW, METODOS)], AppError::MetodoNoPermitido)`. |
| Bitácora: escritor de personas | `api/src/db/eventos.rs:14-23` `pub struct Evento { accion, entidad, entidad_id, viaje_id, tramo_numero, antes, despues, motivo }` (**sin** `regla_proponente`: R9 no puede usarlo); `:55` `pub async fn registrar(tx: &mut TransaccionDeUsuario, operacion: &str, evento: &Evento) -> Result<i64, sqlx::Error>`; `:96 registrar_en_seguimiento` | Existe. Firma intacta: la 23 agrega escritor nuevo, no lo toca. |
| Bitácora: lectura global (24) | `api/src/db/eventos.rs:218` `pagina_global`, `:248` `facetas(tx) -> Result<Facetas, sqlx::Error>`; ruta en `api/src/routes/mod.rs:53` (`GET /api/v2/bitacora`); migración `0013` = solo 5 índices | Existe en la 12 (fusionada en esa rama). Los eventos nuevos de la 23 **aparecerán** en esa pantalla: payload plano y escalar (ver trampa T9). |
| Bitácora: restricciones y políticas | `db/migrations/0007_monitoreo.sql:43-45` `GRANT INSERT` de columnas **sin** `regla_proponente` ni `instante`; `:53-82` política `evento_monitoreo` (solo monitoreo, `accion IN ('nota_agregada','estado_viaje')` para `entidad='viaje'`); `0012:99` `ck_bitacora_eventos_administracion` (solo acota `entidad IN ('cliente','usuario')`) | **No existe** nada para `mensaje_enviado` ni `aviso_operador_whatsapp`: ni política que admita el rol cliente enviando, ni escritor/regla. La migración de la 23 debe agregar política(s) nuevas acotadas a sus acciones (patrón aditivo de 0012 y de `0016_enlaces.sql:120-150` en la 19), no editar las de 0007. |
| Papelera (13) | `api/src/casos/papelera.rs:67` `pub async fn ejecutar(...)` con `Destino::Eliminar{Restaurar}` | Existe. La 23 no la toca: un viaje en papelera ya da 404 por la comprobación de visibilidad de R2/R7; los mensajes quedan huérfanos invisibles (sin FK, patrón de la casa). |
| Notificaciones 12 (API) | `api/src/routes/notificaciones.rs:29` `pub fn rutas()` (GET con `solo_get` en `:33`, dos POST de marca simple/múltiple y `marcar_todas` en `:219,236,257`, fallback 405 en `:47`, `sin_cache`); `api/src/casos/notificaciones/listar_planificaciones.rs:18` `listar_planificaciones(pool, usuario, ahora: SystemTime)`; `marcar_lectura.rs:36` `marcar_lectura(pool, usuario, marca: Marca, ahora)`; `api/src/db/notificaciones.rs:34 listar`, `:67 marcar`; tabla `notificacion_lecturas` con políticas en `0014_notificaciones.sql:3-22`; `api/src/routes/mod.rs:71` `.merge(notificaciones::rutas())` | Existe en la rama 12; **no en el `main` de hoy**. Ojo a la firma con `ahora: SystemTime` inyectado: la 23 no necesita reloj de servidor para R7 (ordena por mensajes), pero sí para `created_at` lo pone la base. |
| Detector (12) | `0014_notificaciones.sql:26` `tracker_detectar_planificaciones(ahora timestamptz)` `SECURITY DEFINER STRICT SET search_path = pg_catalog, public, pg_temp`; `:112` `GRANT EXECUTE ... TO tracker_servicio` | Existe. Es el patrón exacto para el escritor con regla de R9 (función DEFINER, `pg_temp` al final, EXECUTE solo al servicio). |
| Campana web (12) | `web/src/lib/ui/CampanaNotificaciones.tsx:21` `PropsDeCampanaNotificaciones { api, idSesion }`, `:45` `CampanaNotificaciones({ api, idSesion })`; `web/src/lib/api/notificaciones.ts:14` `INTERVALO_SONDEO_MS = 30_000`, `:16 claveNotificaciones(idSesion)`, `:25 obtenerPlanificaciones`, `:37/48/59` marcar, `:112 useNotificacionesPlanificacion`, sondeo con `refetchIntervalInBackground` ligado al permiso de escritorio (`:245-246`) | Existe en la rama 12. La 23 lo **extiende** (sección «Mensajes»), no lo copia: debe reutilizar este hook y sus guardas ya corregidas (sesión en clave, vistos por sesión), ver trampas T2–T7. |
| Slot de campana y marco | `web/src/lib/ui/MarcoApp.tsx:40` `campana?: ReactNode`, dibujado en `:191-194`; `web/src/lib/auth/marco.tsx:75-79` lo pasa **solo** si `grupo === "monitoreo"` (`<CampanaNotificaciones api={auth.api} idSesion={auth.idSesion} />`) y `undefined` para cliente | Existe en la 12. La parte 3 de la 23 solo tiene que pasar la campana de mensajes para el grupo cliente en `marco.tsx` y agregar la sección en `CampanaNotificaciones.tsx`. La prop condicional de `MarcoApp.tsx` del reparto **ya no aplica** (la prop existe). |
| Sesión/fase en web | `web/src/lib/api/fase.ts:92` `useFase(apiExplicita?)` | Existe. Para la campana de mensajes, `solo_lectura` viene en la respuesta de R7 (decisión D2): no pedir la fase aparte. |
| `Campo` multilínea (15) | En `notificaciones-12` y en `main` **no existe** (`web/src/lib/ui/Campo.tsx:30` tipos `texto|fecha|hora`, `:35 busqueda`, `:41 seleccion`; sin `textarea` en `shadcn/`). Existe solo en la rama 15: `portal-15:web/src/lib/ui/Campo.tsx:13` `TipoCampo = ... | "multilinea"`, rama en `:76` | **No está en la base.** Si la 15 no se fusiona antes de abrir la 23, la parte 2 debe crear el área de texto (ver C8 y §3). |
| Componentes web base | `web/src/lib/ui/Dialogo.tsx:15` `Dialogo` (props: `focoInicial?` :10, `devolverFoco` obligatoria :11); `Toast.tsx:9` `useConfirmacion`, `:11 Confirmaciones`; `Avatar.tsx:17` `Avatar({ nombre, tamano?: 32|36, decorativo? })` | Existen (7/13/8 fusionadas). `Dialogo` sin `devolverFoco` no compila: la parte 2 debe pasar el ref del botón que abre (patrón de la 19). |
| Paginación (R2) | `api/src/domain/paginacion.rs:14` `pub struct Paginacion { limite, pagina }`, `:6 LIMITE_POR_OMISION=50`, `:8 LIMITE_MAXIMO=500`, `:10 PAGINA_MAXIMA=10_000`, `Default` 50/1 | Existe. Reusar sin tocar (D3). |
| Funciones de sesión SQL | `db/migrations/0004_auth_roles.sql:195` `tracker_usuario_actual()`, `:238 tracker_es_monitoreo()`, `:246 tracker_clientes_del_usuario()` | Existen. Son la base de las RLS nuevas. |
| Teléfono `wa.me` (R6) | Cadena en `0001_base.sql` (`unidades.operador_id/telefonos`, `operadores.telefonos`); `percent-encoding = "=2.3.2"` dependencia directa en `api/Cargo.toml` | Existe (verificado en `dudas.md` «Sin duda»). La función pura es nueva en `domain/mensajes.rs`. |
| Escritor con regla (R9) | No hay función ni política para `actor_id` nulo con `regla_proponente`: el `GRANT INSERT` de 0007 ni siquiera lista esa columna | **No existe.** Lo crea la parte 1 en su migración (DEFINER + EXECUTE solo `tracker_servicio`, patrón detector 0014). |
| Migraciones en la base futura | `notificaciones-12`: …`0012_administracion`, `0013_bitacora_global`, `0014_notificaciones`. `portal-15` (sin fusionar): `0015_portal_cliente`. `enlace-19` (sin fusionar): `0016_enlaces` (su árbol salta de 0012 a 0016) | El `0018` de la 23 solo está libre si se respeta la reserva 0015/0016/0017 (ver C2). |

Nada de lo de arriba cambió de nombre respecto a lo que citan los encargos de la 23, salvo lo
marcado: `CampanaMensajes` **no** va en `web/src/lib/notificaciones/` (ver C3) y el slot
`campana` de `MarcoApp` es hecho consumado de la 12, no una tarea condicional.

## 2. Contradicciones entre spec, reparto y código actual (con la corrección exacta)

- **C1 · La base supuesta del reparto está desfasada.** `reparto.md:3` dice «la rama parte de
  `main` con la 14 y la 12 ya fusionadas» y ordena según `progress/orden-api.md`
  (14 → 12 → … → 19 → 23 → 18, con la 24 casi al final). Hoy `main` trae la 14 pero no la 12 ni
  la 24; están unidas en `feat/migracion-notificaciones` (merge `03f9753`) y ensayadas en
  `integracion/ensayo`. La 24 se adelantó y ya es `0013`. **Corrección exacta** en
  `reparto.md:3`: «Base: `main` con la 14 (`0012`), la 24 (`0013_bitacora_global`) y la 12
  (`0014_notificaciones`) fusionadas —el árbol de `feat/migracion-notificaciones`—. La 15 y la
  19 pueden no estar; lo que cambia por eso está marcado como condicional en cada parte.» Y en
  `progress/orden-api.md`, sacar a la 24 de la cola: «24 va con la 12 (0013), antes de la 15».
- **C2 · El número `0018` está dado por hecho contra la regla de la casa.**
  `design.md:53` y `reparto.md:7` fijan `0018_mensajes_viaje.sql`, pero `orden-api.md:37-39`
  manda: «El número se asigna al implementar: el siguiente libre en `main` en ese momento. Las
  specs no fijan números». Con 0015 (15), 0016 (19) y 0017 (16 previstos en sus specs), el 0018
  solo queda libre si las tres reservan su número. **Corrección exacta** en `design.md:53`:
  «Migración de esta feature en `db/migrations/` con el siguiente número libre tras la 0016
  (previsiblemente `0018_mensajes_viaje.sql` si la 16 toma la `0017`; la parte 1 lo comprueba
  con `ls db/migrations/` al empezar y renombra si choca, actualizando esta cita)». Y fijar la
  reserva por escrito (0015=15, 0016=19, 0017=16, 0018=23, 0019=18) en `orden-api.md` para que
  ninguna rama tome el número de otra por llegar primero.
- **C3 · `design.md` cita una estructura web que la 12 ya no usa.**
  `design.md:40` manda `CampanaMensajes` en `web/src/lib/notificaciones/` montada en
  `_cliente.tsx`, y `design.md:55` lista `_cliente.tsx`/`_monitoreo.tsx` como archivos
  afectados. En el árbol real no existe `web/src/lib/notificaciones/`; la campana entra por la
  prop `campana` de `MarcoApp` (`MarcoApp.tsx:40`) que pasa `marco.tsx` (`:75-79`), y el reparto
  (parte 3) prohíbe tocar los layouts. **Corrección exacta** en `design.md:40`: «`CampanaMensajes`
  en `web/src/lib/ui/CampanaMensajes.tsx`, montada para el grupo cliente pasando la prop
  `campana` de `MarcoApp` desde `web/src/lib/auth/marco.tsx`, y como segunda sección dentro de
  `CampanaNotificaciones.tsx` para monitoreo.» Y en `design.md:55`, quitar `_cliente.tsx` y
  `_monitoreo.tsx`, agregar `web/src/lib/auth/marco.tsx`.
- **C4 · Los valores de `Allow` del 405 siguen sin estar en la spec.**
  R4/R5 exigen JSON con `Allow`, pero hoy: `solo_get` solo sabe `Allow: GET`; el
  `method_not_allowed_fallback` de la 12 sale **sin** `Allow`; y el `sin_head` de la 14
  (`administracion.rs:60`) tampoco lo pone. D1 (`dudas.md:9-18`) ya recomendó los valores y el
  leader lo aprobó, pero el texto de R4/R5 no los recoge. **Corrección exacta** en R4, tras
  «en JSON con `Allow`»: «(`Allow: GET, POST` en `/viajes/{id}/mensajes` con `HEAD` rechazado
  por el patrón `sin_head` de la 14; `Allow: POST` en `/avisos-operador` y en las dos marcas;
  `Allow: GET` en `/notificaciones/mensajes`.)». La parte 1 debe implementar el handler propio
  (precedente: `enlace-19:api/src/routes/enlaces.rs:50-52`), no confiar en el fallback de la 12.
- **C5 · R7 no fija los campos de cada conversación ni de dónde sale `solo_lectura`.**
  `requirements.md:63` enumera la envolvente, pero la lista de campos vive solo en `dudas.md`
  (D10, decisión del leader) y en `encargo-1.md`, y la derivación de `solo_lectura` solo en D2.
  **Corrección exacta** en R7, tras «ordenados por último mensaje descendente»: «Cada
  conversación trae `viaje_id`, `folio`, `cliente` (nombre), `ultimo_mensaje` (`id`,
  `autor_nombre`, `origen`, `cuerpo`, `created_at`) y `no_leidos` de ese viaje. `solo_lectura`
  lo deriva el servidor de la fase en la misma transacción (con la capacidad apagada o la fase
  ilegible vale `true`), como en la 12.»
- **C6 · R9 no recoge la decisión D4 (clave/nombre del llamador) ni la vía de ejecución.**
  `requirements.md:65` y `design.md:35` no dicen qué lleva `autor_nombre` en un mensaje de
  regla ni que la inserción corre como `tracker_servicio` sin `SET LOCAL ROLE` (eso quedó solo
  en `dudas.md:114` y en `encargo-1.md`). **Corrección exacta** en R9, tras
  «`regla_proponente`»: «Recibe del llamador la clave de la regla y su nombre visible, sin
  consultar la tabla `reglas` (la crea la 18): `regla_proponente` guarda la clave y
  `autor_nombre` el nombre visible. La inserción se ejecuta con la conexión del pool sin
  `SET LOCAL ROLE` (rol de servicio), dentro de la transacción del llamador.»
- **C7 · El payload del evento `mensaje_enviado` no está fijado y la 24 lo va a pintar.**
  Ni R3 ni el design dicen qué llevan `antes`/`despues` del evento de un mensaje. La pantalla
  de bitácora (24) renderiza `despues` como cambios legibles y ya sufrió por JSON crudo
  (revisión 24, B2). **Corrección exacta**: agregar a R3 «El evento lleva en `despues` solo
  campos escalares (`origen` y, si aplica, `regla_proponente` ya va en su columna): nunca el
  `cuerpo` del mensaje, que vive solo en `viaje_mensajes`.» (Si el leader prefiere auditar el
  texto, que lo diga aquí y no en el código.) Igual para `aviso_operador_whatsapp` en R6:
  fijar que `despues` no lleva teléfono, URL **ni el texto del aviso**.
- **C8 · La variante `multilinea` de la 15 no está en la base de la que habla el encargo.**
  `design.md:37` y el condicional de la parte 2 suponen que puede venir de la 15; hoy no está
  ni en `main` ni en `notificaciones-12` (solo en `portal-15:web/src/lib/ui/Campo.tsx:13`). El
  encargo actual solo garantiza 12+24 en la base, no la 15. **Corrección exacta** en
  `reparto.md:8`: «Condicional: si la base no trae `multilinea` en `Campo.tsx`, la parte 2 crea
  `web/src/lib/ui/shadcn/textarea.tsx` vía `pnpm exec shadcn` y un componente de área propio
  **dentro de `ConversacionViaje.tsx`**, sin tocar `Campo.tsx` (si lo tocara, chocaría con la
  15 al fusionarse, que ya trae su variante); al fusionarse la 15, se migra a `Campo`
  `multilinea` en un cambio posterior. Espera a la 15 solo si su fusión es inminente y está
  fechada.»
- **C9 · El ancla de montaje en Mis viajes no está fijada.**
  R10 dice «se selecciona en `/mis-viajes`», pero no dónde: el slot `acciones` de
  `ResumenMisViajes` (`web/src/lib/ui/ResumenMisViajes.tsx:19`, presente en la 12) es donde
  la 15 y la 19 ya ponen sus botones («Duplicar», «Compartir seguimiento»), y un panel de
  conversación no cabe ahí. **Corrección exacta** en R10: «En `/mis-viajes` el panel se monta
  debajo de `ResumenMisViajes` en la columna del viaje seleccionado (no en el slot `acciones`,
  reservado a los botones de la 15 y la 19).» Con esto la parte 2 toca `mis-viajes.tsx` en una
  zona distinta de la de la 15/19.
- **C10 · Frontmatter de spec desalineado.** `requirements.md` figura `approved` pero
  `design.md:3` y `tasks.md:3` siguen `draft`. **Corrección exacta:** poner `status: approved`
  en ambos o anotar en `design.md` que el diseño se aprobó junto con los requisitos el
  2026-12-16.
- **C11 · `design.md` omite archivos que el reparto sí asigna.**
  `design.md:52` no lista `api/src/db/eventos.rs` (ahí vive el escritor con regla),
  `api/src/db/mod.rs`, `api/src/casos/mod.rs` ni `api/src/domain/mod.rs`. **Corrección exacta:**
  agregarlos a la viñeta de archivos afectados, como ya hace `reparto.md:7`.

## 3. Qué puede empezar sin esperar a otra parte, y cómo evitar los choques internos

- **La parte 1 (API) puede empezar en cuanto la base traiga 12+24+14** (es decir, el árbol de
  `notificaciones-12`): migración, dominio `mensajes`, `db/mensajes`, casos, rutas, registro en
  `routes/mod.rs`/`openapi.rs` y contrato generado. No depende de la 15, la 16, la 19 ni la 18.
  R9 (`publicar_aviso_regla`) se construye y se prueba ya, con la conexión del pool como
  servicio y una clave/nombre de ejemplo: no necesita que la 18 exista.
- **La parte 2 (conversación + aviso) puede empezar en paralelo a la 1** con tipos locales y API
  simulada en sus pruebas (así lo ordena el reparto), porque sus componentes no importan el
  contrato generado. Lo único que no debe hacer en paralelo es **regenerar el contrato**
  (`pnpm generar:api`): eso es solo de la parte 1; al publicar `contrato-listo.md`, la parte 2
  cambia tipos locales por los generados **solo en sus archivos**.
- **La parte 3 (campana) también puede empezar en paralelo**, incluida la sección de monitoreo:
  `CampanaNotificaciones.tsx` ya existe en esta base. Su único acoplamiento con la parte 2 es
  de contrato (tipos de R7), no de código.
- **Choques entre partes de la 23 y cómo evitarlos:**
  - `routes/mod.rs`, `routes/openapi.rs`, `db/mod.rs`, `casos/mod.rs`, `domain/mod.rs`,
    `auth_rls.rs`, migración y contrato generado: **solo la parte 1**. Las partes 2/3 no los
    regeneran ni los editan.
  - `web/src/lib/ui/Campo.tsx`: solo la parte 2 y solo si falta `multilinea` —y con la
    corrección C8 ni eso: componente local en `ConversacionViaje.tsx` para no pelear con la 15.
  - `web/src/lib/auth/marco.tsx` y `CampanaNotificaciones.tsx`: solo la parte 3. La parte 2 no
    monta nada en el marco.
  - Detalle y Mis viajes: solo la parte 2 (con el ancla de C9). La parte 3 no los toca: al
    abrir un aviso navega con el router, no con código en esas rutas.
  - E2E en archivos separados por parte (`mensajes-viaje.spec.ts` 4181, `mensajes-campana.spec.ts`
    4182) y respuestas simuladas dentro de cada spec, sin tocar `api-sintetica.ts` compartido.

## 4. Qué choca con la 19, la 15 y la 16 al unir

**Migraciones (el riesgo principal es el número, no el contenido).**
`main` hoy: hasta `0012`. La 24 ya tomó `0013` y la 12 `0014` (ambas dentro de la rama 12). La
15 trae `0015_portal_cliente` en su árbol; la 19 trae `0016_enlaces` saltando del 0012 al 0016
(anticipa 0013–0015 de las demás); la 16 prevé `0017_importar_informes`
(`specs/migracion-importar-informes/design.md:83,145`); la 23 prevé `0018`; la 18, `0019`. Si
cada rama conserva su número, no hay choque de contenido: SQLx aplica por versión y una
migración «intermedia» que aterriza tarde se aplica igual en bases nuevas, pero en bases de
desarrollo ya migradas puede sorprender. El peligro real es que alguien renumere «al siguiente
libre» al fusionar y pise el de otra. **Mitigación:** fijar la reserva 0015=15, 0016=19,
0017=16, 0018=23, 0019=18 en `orden-api.md` (C2) y que la parte 1 verifique el árbol al empezar.

**`api/src/error.rs`.** La 19 ya agregó variantes ahí (`EnlaceNoDisponible`,
`EnlaceInactivo` en `enlace-19:api/src/error.rs:67-73`); la 15 también lo tocó en su rama. La
23 **no necesita variantes nuevas** (reusa `MetodoNoPermitido`, `SoloLectura`,
`SoloLecturaNotificaciones`, `Datos`, `SinPermiso`, `NoEncontrado`), así que la parte 1 no debe
tocar `error.rs`: cero choque si se mantiene esa regla.

**`api/src/routes/mod.rs` y `api/src/routes/openapi.rs`.** Los cuatro (15, 16, 19, 23) agregan
una línea `.merge(...)` y sus `paths(...)`/`schemas(...)` en los mismos bloques (hoy 12 ocupa
`routes/mod.rs:71` y sus rutas en `openapi.rs:44-47,86`). Son choques de una línea: los resuelve
quien integra, conservando todos los merges. El contrato generado (`openapi.json`, `tipos.ts`)
chocará seguro en texto: **nunca se fusiona a mano**; lo regenera quien integra la última rama y
verifica que el diff solo suma rutas.

**Restricciones y políticas de `bitacora_eventos`.** Cada feature agrega la suya acotada a su
entidad/acciones (patrón: `ck_bitacora_eventos_administracion` en 0012 solo para
`entidad IN ('cliente','usuario')`; `ck_bitacora_eventos_enlace` en `0016:120-131` solo para
`entidad='enlace'`; la 16 agregará las suyas para plantilla/lote/informe). La 23 debe hacer lo
mismo: política nueva para `entidad='viaje'` con `mensaje_enviado` (monitoreo **y** roles
cliente —la política `evento_monitoreo` de 0007 exige monitoreo y no incluye la acción—) y
`aviso_operador_whatsapp` (solo monitoreo), más el escritor con regla para `tracker_servicio`.
Mientras cada una se acote a su entidad, no se pisan; el error a evitar es una lista global de
acciones permitidas (ya rompió una prueba de la 24 al fusionarse con la 14, ver T12).

**Navegación y marco.** La 24 agregó «Bitácora» a `web/src/lib/navegacion.ts` (solo monitoreo);
la 15 modificó `web/src/lib/auth/marco.tsx` (destinos del portal) y la 12 ya pasó la prop
`campana` solo a monitoreo desde el mismo `marco.tsx`. La 23 no agrega destinos: solo pasa la
campana de mensajes al grupo cliente en `marco.tsx`. Choque probable de ese archivo con la 15 si
ambas están vivas: se resuelve conservando destinos de la 15 + campana de la 12/23 por grupo.
La 19 no toca el marco.

**Detalle del viaje (`_monitoreo/viajes.$viajeId.tsx`).** Es el choque web más claro: la 19 ya
monta `DialogoCompartir` en `EncabezadoPagina` `herramientas` (enlace-19, `viajes.$viajeId.tsx:166`)
y la 23 parte 2 debe montar ahí el botón «Avisar al operador por WhatsApp» (R11) y el panel
`ConversacionViaje` en la columna principal. En la base 12, `herramientas` solo trae
`RegistrarIncidencia` condicionado (`:163-174`). Quien fusione segundo agrega el suyo al
fragmento conservando los demás, y nunca exporta nada más que `Route` desde el archivo de ruta
(la lección del bundle de la 19: un export extra rompe el code-splitting y el presupuesto de
500 000 bytes de `web/src/salida-del-build.test.ts:193`).

**Mis viajes (`_cliente/mis-viajes.tsx`).** La 15 lo reescribió (acciones del editor, corregir,
duplicar) y la 19 le sumó `DialogoCompartir` en el slot `acciones` de `ResumenMisViajes`
(`portal-15:…/mis-viajes.tsx:184`, `enlace-19:…/mis-viajes.tsx:123`); en la base 12 la ruta aún
no pasa `acciones` aunque el slot existe (`ResumenMisViajes.tsx:19,53`). La 23 debe montar su
panel **debajo** del resumen (C9), no en ese slot, para no pisar a 15/19 ni al revés.

**La 16.** Además del número `0017` y de los registros, la 16 reusará el escritor de eventos
sin viaje (de la 15) y agregará sus políticas de eventos; no comparte tablas ni rutas con la
23. Su único roce real es `bitacora_eventos` (políticas aditivas) y los archivos de registro.

## 5. Trampas de las revisiones de la 12, la 24 y la 14 que la 23 puede repetir

- **T1 · Montar algo en una pantalla rompe los selectores por fragmento de otras features**
  (12, B6: la campana en Bitácora hizo fallar `getByLabel("Cliente")` en todo el e2e ajeno).
  Al montar `ConversacionViaje` y la campana de mensajes, correr también las suites de las
  pantallas huésped (detalle, Mis viajes, bitácora) y usar selectores exactos en las propias.
- **T2 · Reintentar una marca ya olvidada marca de más** (12, B7/N3): si el error de una marca
  desaparece con un sondeo bueno, la acción fallida debe olvidarse ahí mismo; si no, un
  «Reintentar» posterior repite la marca vieja y deja leído lo nuevo sin que nadie lo pida.
  Aplica tal cual a `marcar-leida`/`marcar-todas` de la 23: probar el recorrido completo
  (marca 500 → sondeo bueno → error nuevo → Reintentar solo reintenta la consulta).
- **T3 · Pruebas de caché/sesión que pasan antes de que la respuesta se procese** (12, B8):
  afirmar «cero claves» con `waitFor` se cumplía antes de que la respuesta tardía cayera.
  En la campana de la 23, esperar a que la respuesta se procese antes de afirmar, y revisar
  también la lista de la sesión activa (no solo la anterior).
- **T4 · El estado «ya visto» no puede vivir solo en el componente** (12, B1/B2): el marco
  desmonta la campana mientras revisa la sesión, y una marca precipitada se tragaba los lotes
  nuevos. En la 23 el estado leído vive en el servidor (`viaje_mensaje_lecturas`); aun así,
  reusar tal cual los patrones ya corregidos de `notificaciones.ts` (clave con `idSesion`,
  vistos por sesión) en vez de reinventarlos en `CampanaMensajes`.
- **T5 · Foco ≠ visibilidad** (12, B3/B4): TanStack Query no escucha `focus`, solo
  `visibilitychange`; y una prueba que no exige el segundo `GET` no prueba nada. Copiar el
  arreglo de `fase.ts` para `window focus` y, en las pruebas de sondeo, mutar `cancelQueries`
  para comprobar que la prueba muerde.
- **T6 · Una acción pendiente no debe navegar cuando vuelve la respuesta** (12, B5): si la
  persona cerró el panel, cambió de pantalla o de cuenta mientras el `POST` seguía en vuelo,
  al responder no se navega ni se repinta la caché. Aplica a «abrir aviso → navegar + marcar»
  de la campana y al `Toast`/refresco tras enviar en `ConversacionViaje`: guardar sesión/
  montaje antes del `await` y comprobarlos después, con la respuesta ya procesada (T3).
- **T7 · Permiso de escritorio solo tras gesto, y contexto de marca** (12, N6/N10/N11): no
  pedir permiso al montar, aviso con `tag` por conversación para no pisar avisos entre
  pestañas, y el sondeo en segundo plano sigue el patrón de la 12 (solo con permiso concedido).
- **T8 · Índices que la RLS no puede usar** (24, B1): comparar `timestamptz >= $1::date` no es
  leakproof y bajo `tracker_app` no usa el índice. La migración de la 23 debe traer los
  índices que la campana necesita —`(viaje_id, created_at, id)` en `viaje_mensajes` y la PK de
  lecturas— y medirse con `EXPLAIN` como `tracker_app`, no como dueño (el README de la 24
  midió como dueño y mentía).
- **T9 · Eventos con JSON crudo en la bitácora** (24, B2): `despues` con objetos/listas se
  pintaba como `{"cita_carga":…}` y con corchetes. Los eventos de la 23 deben llevar solo
  escalares planos (C7) y la prueba debe usar la forma real que guarda la API.
- **T10 · El error inicial no debe desmontar el formulario ni perder lo tecleado** (24, B3):
  esqueleto completo solo en la primera carga; tras un error inicial, cambiar un filtro no
  puede borrar el texto ni sacar el foco al `BODY`. En `ConversacionViaje`: el texto capturado
  y el foco sobreviven a un refetch tras error, y se prueba tecleando durante la espera.
- **T11 · La prueba del texto largo debe fallar al quitar el salto** (24, B4): «parte textos
  largos» solo comprobaba el escape y pasaba sin ningún `wrap`. Incluir una sola palabra de
  ~400 caracteres sin espacios (un cuerpo de mensaje así es válido) y mutar los `wrap-*` para
  verla en rojo; el e2e de 44 × 44 debe medir también `input`/`select`/`textarea`, no solo
  botones y enlaces (observación de la prerevisión de la 24).
- **T12 · Una restricción nueva de `bitacora_eventos` rompe pruebas ajenas que insertan
  eventos fingidos** (24, N1: al unirse con la 14, `ck_bitacora_eventos_administracion` hizo
  fallar `r4_facetas...` que usaba `entidad='cliente'` con acciones `tipo_N`). La migración de
  la 23 debe acotar su CHECK/políticas a sus acciones y, al terminar la parte 1, correr también
  `bitacora_global` y las de administracion para cazar el choque en su casa.
- **T13 · `search_path` de las funciones DEFINER con `pg_temp` al final** (14, O3): una tabla
  temporal puede sombrear objetos si `pg_temp` no va el último; las funciones de 0004 lo omiten
  y `tracker_rol_actual()` contestaba `admin` con una temporal. El escritor con regla de la 23
  debe copiar al detector de la 12 (`pg_catalog, public, pg_temp`, 0014:28) y probarse con una
  temporal puesta a propósito.
- **T14 · La auditoría va en la misma transacción y sin datos reservados, también en la
  huella** (14, O4 y «lo que más importaba»): meter el correo en el evento o en el recibo
  revertía el cambio y las pruebas lo cazaron. En la 23: teléfono y URL `wa.me` ni en el evento
  ni en la huella del recibo (la huella cubre ruta+cuerpo del envío, nunca el número resuelto),
  y forzar el fallo del evento debe revertir el mensaje/aviso.
- **T15 · Aserciones antes de que la respuesta se procese no prueban nada** (14, O2): hacer que
  el alta cerrara el diálogo al fallar dejó verdes 47 pruebas. En `DialogoAvisoOperador` y en
  `ConversacionViaje`, esperar a que la respuesta se consuma antes de afirmar cierre/conservación,
  y mutar «cerrar al fallar» para ver el rojo.
- **T16 · Errores de grupo sin asociación para lector de pantalla** (14, O1): un `<p>` suelto
  sin `id` ni `aria-describedby` no se anuncia. Los errores de `ConversacionViaje` y del diálogo
  de aviso deben ir por el `error` de `Campo` (asociado), no sueltos.
- **T17 · Presupuesto del bundle principal** (14, O5; sigue en `salida-del-build.test.ts:193`,
  500 000 bytes): la 12 ya dejó la campana dentro del marco. Cada parte web de la 23 corre esa
  prueba en su entrega; nada de exports extra en archivos de ruta (la 19 ya se pegó con esto).
- **T18 · Bases temporales de `sqlx::test` con el mismo nombre entre worktrees** (14, O6): dos
  features corriendo `cargo test` a la vez contra el mismo PostgreSQL (5433) usan las mismas
  bases efímeras y se las borran/bloquean. La parte 1 de la 23 debe coordinar corridas o usar
  su propio puerto de PostgreSQL; si una prueba de Rust falla solo en paralelo, empezar por ahí.
- **T19 · Commits que mezclan prueba e implementación** (12, N9): el orden TDD no se puede
  comprobar en el historial. Los encargos de la 23 ya piden commit por parte en la 1; mantener
  la disciplina de prueba roja primero dentro de cada requisito.
