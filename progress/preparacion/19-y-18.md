# Comprobación contra el código: enlace-publico-seguimiento (19) y motor-reglas (18)

> Encargo: `progress/preparacion/encargo-19-y-18.md`. Solo lectura: no se editó código, pruebas ni specs.
> Worktree `.claude/worktrees/bitacora-24`, rama `feat/pantalla-bitacora`, commit `7cfae03` (2026-12-16).
> El árbol tiene los cambios de la feature 24 en curso; lo que se comprueba aquí es lo que hay en `api/`, `web/` y `db/` de esta rama.
> Contexto leído: `progress/orden-api.md`, `progress/pantallas-componentes.md`, `docs/api-v2.md`, `docs/conventions.md`, `docs/security.md`, `docs/stack.md`, `docs/PLAN.md` §6, `docs/product.md`, `docs/visual-direction.md` y `docs/DISENO.md`.
> `feature_list.json`: 12, 14, 15, 18, 19, 20 y 23 están `spec_ready`; 24 `in_progress` (`feature_list.json:203,237,252,303,321,340,396,416`).

## Resumen para el leader

- Las dos specs están escritas sobre piezas que en esta rama **no existen**: no hay migración de `enlaces` ni de `reglas`/`alertas`/`acciones_propuestas`, no hay rutas `seguimiento_publico`, `reglas`, `alertas`, `acciones` ni `eventos`, no hay `Interruptor`, `switch`, `DialogoCompartir`, `s.$token.tsx`, `useEventos` ni canal SSE (evidencia en cada tabla).
- Lo que sí existe y se reusa: capacidad de escritura (`SoloLectura`, `EscrituraNativa`, `confirmar_escritura`, fase y `useFase`), recibos de idempotencia, `bitacora_eventos` (con `regla_proponente`), `tracker_servicio`, `Dialogo`, `Casilla`, `Toast`, `Campo`, `Vacio`, `Esqueleto`, `TablaProgramadoVsReal`, Playwright con axe y las capturas de referencia.
- Las desviaciones más caras de descubrir tarde:
  - **19**: `AppError::Limite` (429) no existe aunque `docs/conventions.md:124` lo documente; no hay `Retry-After`, ni IP del cliente, ni límite de peticiones; la ruta pública no tiene rol ni política con la que leer `enlaces`/`viajes` sin sesión; y la guarda raíz de la web (`__root.tsx:13-17`) redirige a `/entrar` toda ruta sin sesión, `/s/{token}` incluida.
  - **18**: la `Tabla` de la 8 no es genérica (es la tabla de viajes, `Tabla.tsx:11-15`), `Campo` no tiene tipo numérico (`Campo.tsx:13`), y `db/eventos.rs::registrar` no escribe `regla_proponente` ni funciona sin usuario (`eventos.rs:69-78`), además de que las políticas de `bitacora_eventos` lo exigen NULL (`0007_monitoreo.sql:52-77`, `0008_estados.sql:54`, `0009_incidencias.sql:79`).
- Dependencias pendientes que bloquean partes enteras: **12** (campana), **14** (admin de reglas), **19** (Interruptor) y **23** (`publicar_aviso_regla`).

---

# 19 · enlace-publico-seguimiento

Fuentes: `specs/enlace-publico-seguimiento/{requirements,design,tasks,traceability}.md` (status `approved` en requirements).

## 1. Piezas que la spec da por hechas

Leyenda: ✅ existe · ⚠️ existe pero no sirve como la spec dice · ❌ no existe.

### API, base y seguridad

| Pieza | Dónde la menciona la spec | ¿Existe? | Evidencia |
|---|---|---|---|
| Tabla `enlaces` con `viaje_id`, `token_hash`, `token`, permisos, `vence_el`, `creado_por`, `creado_en`, `revocado_en`, índices y únicas | Términos L46-50; design L55-58, L115-120 | ❌ | `grep -l -E 'CREATE TABLE (enlaces)' db/migrations/*.sql` → nada; las 12 migraciones SQL son `0001`–`0011` y `0013`, sin la `0012` que reserva la 14 (`ls db/migrations/`; `progress/current.md:17`) |
| RLS de `enlaces` con filtro de cliente | design L118-119 | ❌ | no hay tabla; las políticas de lectura de datos de negocio son `TO tracker_app` y exigen usuario (p. ej. `db/migrations/0004_auth_roles.sql:280-330`) |
| Lectura pública por huella sin sesión (rol, función o política) | design L51, L55-58, L118-119 | ❌ | `tracker_servicio` solo tiene `EXECUTE` de `tracker_acceso_por_clerk` y `SELECT` de `capacidad_escritura` (`db/migrations/0006_convivencia.sql:22-23,32`); no hay función ni política para `viajes`/`enlaces` sin usuario |
| `AppError::SoloLectura` (503 `solo_lectura`) | design L30, L98; R1, R3, R4 | ✅ | `api/src/error.rs:32`; estado 503 en `:69`; código en `:92`; mensaje en `:118` |
| Extractor `EscrituraNativa` | design L30; R1, R3, R4 | ✅ | `api/src/routes/escritura.rs:12` |
| `db::fase::confirmar_escritura` dentro de la transacción | design L30 | ✅ | `api/src/db/fase.rs:58` |
| `bitacora_eventos` | R1, R3, R4, R19 | ✅ | `db/migrations/0007_monitoreo.sql:4-21` |
| Escritor de eventos `db/eventos.rs::registrar` | R1, R3, R4, R19 | ⚠️ | Existe (`api/src/db/eventos.rs:55`) pero exige usuario de sesión (`:76-78`) y no escribe `regla_proponente` (`:69-74`); sus políticas exigen `regla_proponente IS NULL` (`0007_monitoreo.sql:52-77`) |
| Recibos de idempotencia (`recibos_escritura` y `db::recibos::Recibo`) | R1 | ✅ | `db/migrations/0007_monitoreo.sql:27-37`; `api/src/db/recibos.rs:8,38,49,74`; la huella distinta da 409 (`:57-61`) |
| Validación de `Idempotency-Key` UUID | R1 | ⚠️ | Solo por el extractor `Envio`, que **también exige `If-Match`** (`api/src/routes/envio.rs:73-84` para la clave y `:85-95` para la versión) |
| Guarda «monitoreo o `cliente_editor`» (y 403 a `cliente_lector`) | R1, R2, R3, R4, R6 | ❌ | Hay `UsuarioMonitoreo` (`api/src/routes/auth.rs:89`), `UsuarioAdmin` (`:93`) y `UsuarioCliente` (`:97`), pero ninguna guarda mixta; `routes/solicitudes.rs:47` comprueba el rol a mano |
| Filtro por los clientes del usuario para `cliente_editor` | R6 | ⚠️ | El patrón existe (`api/src/domain/roles.rs:41-48`, `api/src/routes/solicitudes.rs:47`), pero no hay helper compartido |
| `AppError::NoEncontrado` | R2, R8 | ⚠️ | Existe (`api/src/error.rs:37`), pero su mensaje es «No encontramos ese viaje.» (`api/src/error.rs:123`), no «Este enlace venció o no está disponible.» (R8) |
| `AppError::Limite` (429) | design L98; R9 | ❌ | `grep -n 'Limite' api/src/error.rs` → nada; `docs/conventions.md:124` lo documenta como si existiera |
| Cabecera `Retry-After` | R9; design L68 | ❌ | `AppError::into_response` solo devuelve estado + JSON (`api/src/error.rs:161-171`); no hay cabeceras de error en ninguna respuesta |
| Límite de 120 peticiones por minuto | R9; design L67-70 | ❌ | sin crate ni contador: `grep -rn 'rate_limit\|tower_governor' api/src api/Cargo.toml` → nada |
| IP del cliente para el límite | R9 | ❌ | `axum::serve(listener, app)` sin `into_make_service_with_connect_info` (`api/src/main.rs:281`); `grep -rn 'X-Forwarded-For\|ConnectInfo' api/src` → nada |
| `X-Robots-Tag: noindex` en la API pública | R9 | ❌ | no está entre las cabeceras comunes (`api/src/routes/cabeceras.rs:45-66`) ni en ninguna ruta |
| Ruta pública `GET /api/v2/s/{token}` | R7, R8, R9, R18 | ❌ | No está en el router (`api/src/routes/mod.rs:47-72`) ni en el contrato (`web/src/lib/api/openapi.json`, lista de `paths`) |
| `api/src/routes/seguimiento_publico.rs` | design L43, L124 | ❌ | `ls api/src/routes/` no lo tiene |
| `api/src/casos/enlaces/{crear,ver,actualizar,revocar,ver_publico}.rs` | design L44-45, L122 | ❌ | `api/src/casos/mod.rs:3-21` no tiene `enlaces/` |
| `api/src/domain/enlaces.rs` | design L45, L122 | ❌ | `api/src/domain/mod.rs:3-12` no lo declara |
| `api/src/db/enlaces.rs` | design L46, L123 | ❌ | `api/src/db/mod.rs:3-26` no lo declara |
| Fragmentos de visibilidad de `db/viajes.rs` reusables desde la ruta pública | design L60-61 | ⚠️ | Existen pero son privados y atados a `TransaccionDeUsuario`: `tramo_visible` `api/src/db/viajes.rs:130`, `DESDE_VIAJES` `:287`, `filtrar` `:293` |
| Transacción sin usuario (como `salud`) | design L51 | ⚠️ | `salud` usa el pool directo (`api/src/routes/salud.rs:32-37`); todas las transacciones de `db/sesion.rs` llevan usuario (`:52-116`) |
| Comparación del token en tiempo constante | R8 | ❌ | no hay helper; `subtle` está en `Cargo.lock:2372` pero no es dependencia directa; `ring` sí ( `api/Cargo.toml:79`) |
| 32 bytes aleatorios del generador | Términos L49-50; design L53 | ⚠️ | No hay `getrandom` directo (`api/Cargo.toml`; sí en `Cargo.lock:770,781`), pero `ring` es directo (`api/Cargo.toml:79`) y ya se usa su `SystemRandom` (`api/src/routes/web.rs:17`) |
| base64url sin relleno | Términos L50 | ✅ | `base64` es dependencia directa (`api/Cargo.toml:16`) |
| sha256 hex de la huella | design L55 | ✅ | `sha2` es dependencia directa (`api/Cargo.toml:47`) y se usa en `api/src/db/recibos.rs:24` |
| Revocar el enlace al enviar a papelera, en la misma transacción | R19 | ⚠️ | La papelera existe (`api/src/casos/papelera.rs:67,129`), pero no conoce enlaces |

### Web

| Pieza | Dónde la menciona la spec | ¿Existe? | Evidencia |
|---|---|---|---|
| `Dialogo` | R11; design L81 | ✅ | `web/src/lib/ui/Dialogo.tsx:15` (acepta `titulo`, `abierto`, `alCambiar`, `focoInicial`, `devolverFoco` y children; no tiene prop de subtítulo) |
| `Interruptor` | R13; design L83, L131 | ❌ | `grep -rln 'Interruptor' web/src` → nada |
| `shadcn/switch.tsx` | design L132; tasks L28-32 | ❌ | `ls web/src/lib/ui/shadcn/` no tiene `switch.tsx`; `@base-ui/react/switch` sí está instalado en `web/node_modules/@base-ui/react/switch` |
| `Casilla` | R13; design L84 | ✅ | `web/src/lib/ui/Casilla.tsx:19` (sobre `@base-ui/react/checkbox`) |
| `Toast` / `Confirmaciones` / `useConfirmacion` | R12; design L84 | ✅ | `web/src/lib/ui/Toast.tsx:8-20` (Base UI, `negro`, `CircleCheck`, `role="status"` en `:37-38`); montado en `web/src/routes/_monitoreo.tsx:23` |
| `Campo` de selección | R11; design L82 | ✅ | `web/src/lib/ui/Campo.tsx:13` (`"seleccion"`), `:46`, `:50` |
| `ChipEstado`, `EnlaceBoton`, `Aviso` | design L85 | ✅ | `web/src/lib/ui/ChipEstado.tsx:27`, `EnlaceBoton.tsx:62`, `Aviso.tsx:51` |
| `Vacio` y `Esqueleto` | R10, R16; design L91 | ✅ | `web/src/lib/ui/Vacio.tsx:4`, `Esqueleto.tsx:3` |
| `estados.ts`, `viajes.ts`, `fechas.ts` | R10; design L74 | ✅ | `web/src/lib/dominio/estados.ts`, `viajes.ts`, `fechas.ts` |
| Compuesto «Programado vs. real» de la 9 | R10; design L75-76 | ⚠️ | Existe (`web/src/lib/ui/TablaProgramadoVsReal.tsx:61`) pero sus props piden el `Tramo` completo del contrato (`:11-16`), con `instrucciones` y `operador_monitoreo` (`api/src/routes/viajes.rs:130-145`); la vista pública devuelve un DTO recortado (R7) |
| `PantallaDePaso` | design L129 | ✅ | `web/src/lib/ui/PantallaDePaso.tsx` |
| `s.$token.tsx` | Términos L56; design L129 | ❌ | `ls web/src/routes` no tiene la ruta |
| `DialogoCompartir` y `useEnlaceDeViaje` | design L130-131 | ❌ | `grep -rn 'DialogoCompartir\|useEnlaceDeViaje' web/src` → nada |
| Ruta pública sin sesión | R18; design L129 | ⚠️ | La guarda raíz redirige a `/entrar` toda ruta sin sesión salvo `/entrar` (`web/src/routes/__root.tsx:13-17`) |
| Cliente sin sesión | R18 | ❌ | Solo existe `crearCliente`, que pone el Bearer y cierra sesión al 401 (`web/src/lib/api/cliente.ts:36-64`) |
| Cliente tipado `openapi-fetch` | R18 | ✅ | `web/src/lib/api/cliente.ts:42`; fachada `web/src/lib/auth/api.ts:9` |
| `<meta name="robots" content="noindex">` | R9 | ❌ | `web/index.html:1-13` no lo trae y ninguna ruta escribe el head (`grep -rn 'robots' web/index.html web/src/routes` → nada) |
| Playwright + axe a 1440/390 | R17 | ✅ | `web/playwright.config.ts:8-9` (puerto `E2E_PUERTO`), `:23-28` (1440/1024/768/390); `web/e2e/inicio.spec.ts:7-8` usa `@axe-core/playwright` |
| Capturas `08-compartir-seguimiento.webp` y `15-enlace-publico.webp` | requirements L16-17 | ✅ | `docs/referencia/capturas/08-compartir-seguimiento.webp`, `15-enlace-publico.webp` |
| `web/e2e/enlace-publico.spec.ts` | design L134 | ❌ | `ls web/e2e` no lo tiene |
| Botones «Compartir seguimiento» en detalle (9) y Mis viajes (10) | R14; requirements L101 | ❌ | `grep -rn 'Compartir' web/src` solo encuentra la muestra y pruebas; `ResumenMisViajes` tiene el slot `acciones` (`web/src/lib/ui/ResumenMisViajes.tsx:4,19,53`) pero nadie lo llena |
| Fotografías de paridad | encargo §1 | ❌ no aplica | El PHP no tiene enlace público: `grep -in 'enlace\|público' docs/api-legacy.md` no muestra ningún endpoint; `casos.json` no tiene casos de enlace (`grep -o '"[^"]*enlace[^"]*"' api/tests/fixtures/paridad/casos.json` → nada) |

## 2. Choques

Lo que la spec pide distinto de como quedó el código, con la corrección más pequeña de la spec (propuesta, sin aplicar).

1. **El 404 público no puede ser el `NoEncontrado` genérico.**
   - Spec: R8 exige el cuerpo exacto `{"error":{"code":"no_encontrado","message":"Este enlace venció o no está disponible."}}`, y design L96-98 dice que se reusa `NoEncontrado`.
   - Código: `AppError::NoEncontrado` siempre responde «No encontramos ese viaje.» (`api/src/error.rs:123`), compartido con viajes, tramos, papelera y solicitudes.
   - Corrección más pequeña: mantener el mensaje de R8 y añadir una variante propia (p. ej. `EnlaceNoDisponible`) con el mismo código `no_encontrado`, documentada en `docs/conventions.md`; o, si se prefiere no tocar el error, cambiar R8 para aceptar el mensaje genérico. Recomiendo la variante: el mensaje de R8 es parte de la experiencia del que abre el enlace.

2. **`AppError::Limite` no existe, y `Retry-After` tampoco.**
   - Spec: design L98 «se reusan … `Limite` (429)»; R9 pide 429 `limite` con `Retry-After`.
   - Código: no hay variante de 429 en `api/src/error.rs`; `docs/conventions.md:124` la documenta; `AppError::into_response` no permite añadir cabeceras (`api/src/error.rs:161-171`).
   - Corrección más pequeña: en la spec, decir que la 19 **introduce** `AppError::Limite` y su `Retry-After` (no lo reusa), y anotarlo en `docs/conventions.md`; en código, una variante que lleve el header o un `IntoResponse` propio de la ruta pública.

3. **`Envio` exige `If-Match`, que el `POST` de enlaces no tiene.**
   - Spec: R1 pide solo `Idempotency-Key`; R3 (`PATCH`) no pide versión.
   - Código: `Envio` valida ambas cabeceras (`api/src/routes/envio.rs:73-95`).
   - Corrección más pequeña: la spec anota que el `POST`/`PATCH` del enlace usan un extractor propio solo con `Idempotency-Key` (o el `Recibo` se construye a mano con `clave` y huella del cuerpo).

4. **La ruta pública web choca con la guarda raíz.**
   - Spec: R18 y design L129 dan `s.$token.tsx` «sin sesión».
   - Código: `beforeLoad` de `__root.tsx` manda a `/entrar` toda ruta sin sesión salvo `/entrar` (`web/src/routes/__root.tsx:13-17`).
   - Corrección más pequeña: la spec añade que la guarda raíz admite `/s/<token>` sin sesión (o que el enlace público se sirve fuera del árbol de `_monitoreo`/`_cliente` con su propia excepción).

5. **No hay rol ni política para leer el enlace sin sesión, y el design se contradice.**
   - Spec: design L51 dice que la ruta pública se sirve «fuera de la transacción de usuario (como `salud`)», L55-58 que `token_hash`/`token` «solo las lee `tracker_app`» y L118-119 pide RLS.
   - Código: sin usuario, `tracker_servicio` no puede leer `viajes` ni `enlaces` (`db/migrations/0006_convivencia.sql:22-23,32`), y las políticas de lectura son `TO tracker_app` con `tracker_usuario_actual()` (`0004_auth_roles.sql:280-330`).
   - Corrección más pequeña: decidir en la spec que la lectura pública va por una función `SECURITY DEFINER` acotada (dueña de las tablas, `search_path` fijo, `EXECUTE` solo a `tracker_servicio`) que recibe la huella y devuelve el enlace y el viaje recortado; y corregir L55-58: de `token_hash` se lee solo dentro de esa función, `token` solo `tracker_app`.

6. **`Interruptor`: shadcn contra Base UI, y la `Casilla` como precedente.**
   - Spec: R13 dice «sobre el `switch` de shadcn»; design L83 dice «sobre el `switch` de Base UI»; design L132 y tasks listan `shadcn/switch.tsx` con el CLI.
   - Código: no hay `switch.tsx`; `@base-ui/react/switch` sí está instalado; la `Casilla` de la 13 usa Base UI directo sin wrapper de shadcn (`web/src/lib/ui/Casilla.tsx:4`).
   - Corrección más pequeña: unificar R13 y design en «sobre el `switch` de Base UI, como `Casilla` sobre `checkbox`» y quitar `shadcn/switch.tsx` de los archivos; así no hace falta el CLI (que necesita red).

7. **`TablaProgramadoVsReal` no acepta el DTO público.**
   - Spec: R7 pide devolver solo lo permitido; R10 reusa el compuesto de la 9.
   - Código: el componente recibe `Tramo[]` completo (`web/src/lib/ui/TablaProgramadoVsReal.tsx:11-16`) y pinta `instrucciones` y `operador_monitoreo` (`:70-72`).
   - Corrección más pequeña: la spec anota que el compuesto se generaliza a un tipo mínimo (solo los hitos programados/reales) o que la vista pública arma su propia tabla con las primitivas de `shadcn/table`.

8. **Los botones «Compartir» de 9 y 10 no existen y 9/10 ya están cerradas.**
   - Spec: R14 y L101 dicen que los ponen las features 9 y 10.
   - Código: `pantalla-detalle-viaje` y `pantalla-mis-viajes` están `done` sin el botón; el único hueco previsto es `ResumenMisViajes.acciones` (`web/src/lib/ui/ResumenMisViajes.tsx:19,53`).
   - Corrección más pequeña: mover esa frase a «la 19 coloca el botón en el detalle y en Mis viajes reusando el slot `acciones`» (dos líneas de código), en vez de reabrir 9 y 10.

9. **La `url` del enlace no tiene origen configurado.**
   - Spec: R1 devuelve `url`; design L103 dice «Ninguna variable de entorno nueva».
   - Código: no hay origen público en `api/src/config.rs` (`API_ADDR` es la dirección de escucha, `config.rs:15-27`).
   - Corrección más pequeña: la spec decide que la API devuelve la ruta relativa `/s/<token>` y la web la hace absoluta con `location.origin`, o que se documenta una variable de origen público (contradice L103).

10. **El límite por IP no tiene de dónde sacar la IP.**
    - Spec: R9, 120/min por IP.
    - Código: `axum::serve` sin `ConnectInfo` (`api/src/main.rs:281`); detrás de Dokploy la IP real llega en `X-Forwarded-For`, que no se lee en ningún sitio.
    - Corrección más pequeña: la spec pide que el líder decida la fuente de la IP (conexión directa en local; `X-Forwarded-For` de confianza solo del proxy) y lo anote en `docs/security.md`; sin esa decisión el límite es evadible o inútil.

11. **`Dialogo` no tiene subtítulo.**
    - Spec: R11 pide «título» y «subtítulo».
    - Código: `Dialogo` solo recibe `titulo` (`web/src/lib/ui/Dialogo.tsx:6-13`).
    - Corrección: menor; el subtítulo va como hijo antes del contenido, no hace falta cambiar el componente.

12. **`docs/security.md:42-44` afirma que toda `/api/v2` pide sesión salvo `salud`.**
    - Spec: R7-R9 agregan una ruta pública.
    - Corrección: la spec incluye actualizar esa frase y la fila `/s/{token}` (`docs/security.md:83`) con la validación real (formato, vencimiento, revocación, límite, `noindex`), como ya pide design L100-102.

## 3. Qué necesita de fuera

- **Del humano o del despliegue** (no se pueden inventar):
  - El **origen público** (dominio y DNS) para la URL del enlace: es dato del humano (`AGENTS.md` §3); en local se puede usar `location.origin` o una ruta relativa.
  - La **decisión de la IP** del límite detrás del proxy de Dokploy (qué cabecera se confía y cómo se descarta la del cliente).
  - Nada más: no hay credenciales externas para esta feature; el portapapeles es permiso del navegador, no un servicio.
- **Se puede construir y probar en local con datos sintéticos**: la migración `enlaces`, el token y su huella, el CRUD con sesión sobre el escenario de pruebas (`api/tests/comun/lectura.rs:55`), el 404 único, el límite (con IP fija de prueba), la vista pública con la API sintética de Playwright (`web/e2e/api-sintetica.ts`), el `Interruptor`, el diálogo y el `Toast`. Las capturas de referencia ya están en `docs/referencia/capturas/`.
- **Depende de otra feature pendiente**: `mapa-en-vivo` (20) para el mapa y la ETA (R10 ya define el interino); `pantalla-bitacora` (24) no interviene.

## 4. Reparto (4 partes)

Los archivos de registro compartidos (`api/src/routes/mod.rs`, `api/src/routes/openapi.rs`, `web/src/lib/api/{openapi.json,tipos.ts}`, `docs/api-v2.md`, `docs/security.md`) los toca **solo la parte 1**; las demás entregan sus módulos y la 1 los registra al integrar.

| Parte | R-ids | Archivos |
|---|---|---|
| 1. API del enlace con sesión | R1, R2, R3, R4, R5, R6, R19 | `db/migrations/00xx_enlaces.sql`, `api/src/domain/enlaces.rs`, `api/src/domain/mod.rs`, `api/src/db/enlaces.rs`, `api/src/db/mod.rs`, `api/src/casos/enlaces/{mod,crear_enlace,ver_enlace,actualizar_enlace,revocar_enlace}.rs`, `api/src/casos/mod.rs`, `api/src/casos/papelera.rs`, `api/src/routes/enlaces.rs`, `api/src/routes/mod.rs`, `api/src/routes/openapi.rs`, `api/tests/enlaces_{acceso,validacion,fase}.rs`, `web/src/lib/api/{openapi.json,tipos.ts}` (regenerados), `docs/api-v2.md` |
| 2. API pública | R7, R8, R9, R10 | `api/src/routes/seguimiento_publico.rs` (ruta nueva en el router, la registra la parte 1), `api/src/casos/seguimiento_publico/{mod,ver_publico}.rs`, `api/src/db/seguimiento_publico.rs`, `api/src/error.rs` (variante del 404 público y `Limite`), `api/src/limite.rs` (ventana en memoria), `api/tests/enlaces_{publico,limite}.rs` |
| 3. Web del diálogo | R11, R12, R13, R14, R15 (diálogo), R16 (diálogo) | `web/src/lib/ui/Interruptor.tsx` (+ prueba), `web/src/lib/ui/DialogoCompartir.tsx` (+ prueba), `web/src/lib/api/enlaces.ts` (`useEnlaceDeViaje`), `web/src/routes/_monitoreo/viajes.$viajeId.tsx` y `web/src/routes/_cliente/mis-viajes.tsx` (botón) o el slot `acciones` de `ResumenMisViajes` |
| 4. Vista pública web y Playwright | R15 (pública), R16 (vacío), R17, R18 | `web/src/routes/s.$token.tsx`, `web/src/lib/api/publico.ts` (cliente sin sesión), `web/src/routes/__root.tsx` (excepción de `/s/`), `web/index.html` o la ruta (meta robots), `web/e2e/enlace-publico.spec.ts`, `web/e2e/api-sintetica.ts` |

Dependencias: la 3 y la 4 necesitan los tipos de la 1 y la 2; pueden empezar por los componentes y la estructura con datos falsos (Vitest) y conectar al contrato al integrar. La 2 necesita la decisión del choque 5 antes de escribir la consulta pública.

---

# 18 · motor-reglas

Fuentes: `specs/motor-reglas/{requirements,design,tasks,traceability}.md` (status `approved` en requirements).

## 1. Piezas que la spec da por hechas

### API y base

| Pieza | Dónde la menciona la spec | ¿Existe? | Evidencia |
|---|---|---|---|
| Tabla `reglas` con las 4 iniciales, umbral, unidad, `activa` y severidad | Términos L40-41; R1-R2; deliverables L266-268 | ❌ | `grep -l 'CREATE TABLE reglas' db/migrations/*.sql` → nada |
| Tabla `alertas` con `alcance`, única parcial en (`regla_id`,`alcance`) donde `activa` | Términos L45-47; R5; deliverables L267-268 | ❌ | ídem |
| Tabla `acciones_propuestas` con `version`, única por `alerta_id` | Términos L48-51; R13; deliverables L268-270 | ❌ | ídem |
| Funciones `SECURITY DEFINER` del motor con `EXECUTE` solo a `tracker_servicio` | R4, R26; design L79-85 | ❌ | no hay ninguna función del motor; el patrón existe en `db/migrations/0004_auth_roles.sql:190-248` y `0011_solicitudes.sql:78-117` |
| Rol `tracker_servicio` | Términos L55-58; R4 | ✅ | `db/migrations/0006_convivencia.sql:6` |
| Columna `bitacora_eventos.regla_proponente` | R2, R5, R12; design L215 | ✅ | `db/migrations/0007_monitoreo.sql:20` |
| Escritura de eventos con regla | R2, R5, R12 | ⚠️ | `db/eventos.rs::registrar` no recibe ni escribe la regla (`:14-23,69-74`); el `GRANT INSERT` no la incluye (`0007_monitoreo.sql:43-44`); las políticas la exigen NULL (`0007_monitoreo.sql:52-77`, `0008_estados.sql:54`, `0009_incidencias.sql:79`) |
| `GET /api/v2/fase` | Términos L55-58; R17; R22 | ✅ | `api/src/routes/mod.rs:57`, `api/src/routes/fase.rs` |
| `db::fase` y `CLAVE_FASE` | R4; design L76-78 | ✅ | `api/src/db/fase.rs:12,58` |
| `useFase()` | R17, R22; design L191-194 | ✅ | `web/src/lib/api/fase.ts:17,92` |
| Extractor `EscrituraNativa` | R25; design L58-60 | ✅ | `api/src/routes/escritura.rs:12` |
| `UsuarioMonitoreo` y `UsuarioAdmin` | R1, R9-R14, R22 | ✅ | `api/src/routes/auth.rs:89,93` |
| Parámetro `en_riesgo` de `GET /api/v2/viajes` | R11, R16; design L63-67 | ❌ | `grep -rn 'en_riesgo' api/src web/src docs/api-v2.md` → nada; no está en `FiltrosDeViajes` (`api/src/domain/viajes.rs:179-192`) ni en `PARAMETROS_DEL_LISTADO` (`api/src/routes/viajes.rs:472-489`) |
| `api/src/domain/reglas/{evaluar,salida_tarde,…}.rs` | design L44-46, L253 | ❌ | `api/src/domain/mod.rs:3-12` no lo declara |
| `api/src/casos/reglas/*.rs` (8 casos) | design L48-51, L254 | ❌ | `api/src/casos/mod.rs:3-21` no tiene `reglas/` |
| `api/src/db/{reglas,alertas}.rs` | design L52-54, L255 | ❌ | `api/src/db/mod.rs:3-26` no los declara |
| `api/src/routes/{reglas,alertas,acciones,eventos}.rs` | design L55-62, L256 | ❌ | `api/src/routes/mod.rs:4-24` no los tiene |
| Canal SSE en `AppState` | R17; design L177-187 | ❌ | `AppState` solo tiene `pool`, `verificador` y `reloj` (`api/src/routes/mod.rs:37-44`) |
| Job del motor cada 60 s en `main.rs` | R4; design L71-78 | ❌ | `main.rs` solo levanta el vigía de refresco (`api/src/main.rs:268-272`) |
| Patrón de job de 60 s | R4 (reuso) | ✅ | `api/src/alertas.rs:226-246`, arrancado en `api/src/main.rs:268-272` |
| Patrón `pg_try_advisory_xact_lock` | R4 | ✅ | `api/src/importador/destino.rs:102` |
| Lectura de la capacidad como servicio | R4 | ✅ | `api/src/db/estado_copia.rs:17-18` |
| `Recibo` (idempotencia) y `If-Match` | R12-R14 | ✅ | `api/src/db/recibos.rs:8,38,49,74`; `api/src/routes/envio.rs:85-95` |
| Patrón de caso de escritura (fase + recibo + evento + commit) | R12 | ✅ | `api/src/casos/guardar_viaje.rs:65-162` |
| Alta de incidencia reutilizable | R12 | ⚠️ | `db::incidencias::alta` recibe tx (`api/src/db/incidencias.rs:142`), pero `casos::incidencias::guardar` abre su propia transacción (`api/src/casos/incidencias.rs:149,165`) |
| Cambio de `operador_monitoreo` reutilizable | R12 | ⚠️ | `casos::monitoreo::aplicar` recibe `&mut TransaccionDeUsuario` (`api/src/casos/monitoreo.rs:264`), pero la fase, el recibo y la versión los maneja `guardar_viaje::ejecutar` (`api/src/casos/guardar_viaje.rs:82-99`) |
| `publicar_aviso_regla` de `mensajes-viaje` (23 R9) | R12; design L116, L217-219 | ❌ | no hay código de mensajes: `grep -rn 'publicar_aviso' api/src web/src db/migrations` → nada; la 23 está `spec_ready` (`feature_list.json:396`) |
| Detector y campana de notificaciones (12) | R18, R19 | ❌ | no hay `web/src/lib/notificaciones/` ni detector; la 12 está `spec_ready` (`feature_list.json:203`) |
| Layout y guardas de Administración (14) | R22; design L158-161 | ❌ | no hay `web/src/routes/_monitoreo/admin/`; la 14 está `spec_ready` (`feature_list.json:237`) |
| `Interruptor` (19) | R22; design L133-135 | ❌ | `grep -rln 'Interruptor' web/src` → nada; la 19 está `spec_ready` (`feature_list.json:321`) |
| `tokio` con `sync` (canal `broadcast`) | R17; design L177-187 | ⚠️ | `api/Cargo.toml:58-65` no declara `sync`; hoy llega por unificación de features (`cargo tree -e features -i tokio` muestra `tokio feature "sync"`), pero no está declarado |
| `tokio-stream` o `futures-util` para el flujo SSE | R17 | ⚠️ | Ambos están en `Cargo.lock` (`tokio-stream 0.1.19`, `futures-util 0.3.34`) pero no son dependencias directas (`api/Cargo.toml:11-101`) |
| `PgListener` / `NOTIFY` para distribuir entre réplicas | design L177-180 | ❌ | `grep -rn 'NOTIFY\|pg_notify\|PgListener' api/src db/migrations` → nada; sqlx-postgres trae `PgListener` (`sqlx-postgres-0.9.1/src/lib.rs:57`) |
| Reloj fijo en pruebas | design L99-101, L257 | ✅ en otro archivo | `RelojFijo` y `reloj_en_fecha_ancla` viven en `api/tests/comun/clerk.rs:279,289`, no en `api/tests/comun/reloj.rs` (que no existe) |
| `AppState.reloj` | R6; design L99-101 | ✅ | `api/src/routes/mod.rs:43` |
| Escenario de pruebas con usuarios de los 4 roles | R26 | ✅ | `api/tests/comun/lectura.rs:34-75` |
| Listas de RLS/permisos de las tablas | R26 | ⚠️ | Existen y hay que ampliarlas: `api/tests/auth_rls.rs:62-84,151-174,194,203` |
| `/api/v2/eventos` en el contrato | R17 | ❌ | no está en `api/src/routes/openapi.rs:37-69` ni en `web/src/lib/api/openapi.json` |

### Web

| Pieza | Dónde la menciona la spec | ¿Existe? | Evidencia |
|---|---|---|---|
| `Tabla` de la 8 | R22; design L158-161 | ⚠️ | `web/src/lib/ui/Tabla.tsx:11-15` es la tabla de **viajes** (`PropsDeTabla { viajes }`), no una tabla genérica; las primitivas están en `web/src/lib/ui/shadcn/table.tsx` (así las usa la 24 en `web/src/lib/ui/BitacoraGeneral.tsx:22`) |
| `Campo` numérico | R22 | ❌ | `Campo.tsx:13` solo admite `texto`, `fecha`, `hora`, `seleccion` y `busqueda` |
| `Esqueleto` y `Vacio` | R20, R24; design L136 | ✅ | `web/src/lib/ui/Esqueleto.tsx:3`, `Vacio.tsx:4` |
| `ChipEstado` con tono `riesgo` | R16 | ✅ | `web/src/lib/ui/ChipEstado.tsx:8,11-17`; el ícono `TriangleAlert` está en `docs/visual-direction.md:248` |
| `Boton`, `Aviso`, `Tarjeta`, `Dialogo`, `Toast`, `Casilla` | design L133-137 | ✅ | `Boton.tsx:50`, `Aviso.tsx:51`, `Tarjeta.tsx:27`, `Dialogo.tsx:15`, `Toast.tsx:10`, `Casilla.tsx:19` |
| `estados.ts` con el parámetro `alertasActivas` y «En riesgo» | R16; design L162-167 | ❌ | `web/src/lib/dominio/estados.ts:4-12,20-33` no tiene «En riesgo» ni el parámetro |
| KPI «En riesgo» que navega a `/despacho?en_riesgo=true` | design L166-167 | ❌ | `web/src/lib/ui/FilaKpis.tsx:7-43` fija cinco indicadores sin él |
| Panel provisional «Resumen de hoy» que R20 reemplaza | R20 | ✅ | `web/src/lib/ui/PanelOperativo.tsx:8-12`, montado en `web/src/routes/_monitoreo/inicio.tsx:139` |
| `PanelReglas`, `AccionPropuesta`, `DialogoPropuesta` | R20-R21; design L139-157 | ❌ | `grep -rn 'PanelReglas\|AccionPropuesta\|DialogoPropuesta' web/src` → nada |
| `_monitoreo/admin/reglas.tsx` | R22 | ❌ | no hay carpeta `admin/` en `web/src/routes/_monitoreo/` |
| `useEventos` en `web/src/lib/tiempo-real/` | R18; design L262 | ❌ | `ls web/src/lib/tiempo-real` → no existe |
| `CampanaNotificaciones` que deja el sondeo | R18-R19; design L270-271 | ❌ | no existe (la crea la 12) |
| `web/e2e/motor-reglas.spec.ts` | R23; design L272 | ❌ | `ls web/e2e` no lo tiene |
| Capturas `03-propuesta-motor-reglas.webp`, `01-inicio.webp`, `02-despacho.webp` | requirements L22-23; R23 | ✅ | `docs/referencia/capturas/` |
| Infraestructura Playwright + axe | R23 | ✅ | `web/playwright.config.ts:11-41`; `web/e2e/inicio.spec.ts:7-8` |
| Tabla de reglas de `docs/PLAN.md` §6 | requirements L19 | ✅ | `docs/PLAN.md:149-164` (la tabla, `:153-160`) |

## 2. Choques

1. **La `Tabla` de la 8 no es genérica.**
   - Spec: R22 pide la `Tabla` (de 8) con columnas regla, condición, umbral y `activa`; design L158-161 igual.
   - Código: `Tabla` recibe viajes (`web/src/lib/ui/Tabla.tsx:11-15`).
   - Corrección más pequeña: R22 dice «las primitivas de `shadcn/table` que usa la `Tabla` de 8» (ya se usan así en `BitacoraGeneral.tsx:22`).

2. **`Campo` no tiene tipo numérico.**
   - Spec: R22 «`Campo` numérico» con su unidad.
   - Código: `Campo.tsx:13` no incluye `numero`.
   - Corrección más pequeña: añadir `"numero"` a `Campo` es tocar el componente compartido de la 6; la alternativa mínima de la spec es «`Campo` de texto con `inputMode="numeric"` y validación por rango», sin tocar la 6.

3. **El evento con regla no se puede escribir con lo que hay.**
   - Spec: R2, R5, R12 piden eventos con regla; design L215 extiende la lista de la 13.
   - Código: `db/eventos.rs::registrar` no escribe `regla_proponente` (`:69-74`) y exige usuario (`:76-78`); el `GRANT` no incluye la columna (`0007_monitoreo.sql:43-44`) y las políticas la exigen NULL (`0007_monitoreo.sql:52-77`).
   - Corrección más pequeña: la spec añade un escritor de eventos de servicio (`SECURITY DEFINER`) y amplía `Evento` con `regla_proponente`; la del job no necesita usuario.

4. **Aprobar no puede reusar los casos de la 13 tal como están.**
   - Spec: R12 «reutilizando los casos de `migracion-escritura-monitoreo`».
   - Código: `casos::incidencias::guardar` abre su propia transacción (`api/src/casos/incidencias.rs:149,165`); la aprobación tiene que ser una sola transacción con la acción y la alerta.
   - Corrección más pequeña: la spec dice que se reusa la capa `db` (`db::incidencias::alta`, `api/src/db/incidencias.rs:142`, y `casos::monitoreo::aplicar`, `api/src/casos/monitoreo.rs:264`), no el caso que abre la transacción.

5. **El reloj fijo está en otro archivo.**
   - Spec: design L257 dice `api/tests/comun/reloj.rs` «si no existe».
   - Código: `RelojFijo` está en `api/tests/comun/clerk.rs:279`.
   - Corrección: ninguna; la spec ya prevé que se use el existente. Solo hay que no duplicarlo.

6. **La 5 ya está terminada, no `in_progress`.**
   - Spec: design L66-67 y deliverables L274-276 hablan de coordinar `en_riesgo` con `migracion-lectura-viajes` «aún in_progress».
   - Código: está `done` (`feature_list.json`, id 5). Igual toca sus archivos: `api/src/domain/viajes.rs:179-192`, `api/src/routes/viajes.rs:472-489`, `api/src/db/viajes.rs:293`.
   - Corrección: la spec anota que la 5 está cerrada y que la 18 la modifica (parámetro aditivo) con sus pruebas.

7. **Dependencias que la spec da por implementadas y no lo están (todas `spec_ready`):**
   - 12 (campana y detector): R18/R19 no se pueden probar; `web/src/lib/notificaciones/` no existe. `feature_list.json:203`.
   - 14 (admin): R22 no tiene layout ni guardas; no hay `admin/`. `feature_list.json:237`.
   - 19 (`Interruptor`): R22 no tiene el control. `feature_list.json:321`.
   - 23 (`publicar_aviso_regla`): R12 no puede probar `avisar_cliente`. `feature_list.json:396`.
   - Corrección: la spec ya ordena 19 → 23 → 18 (`progress/orden-api.md:10`); falta decir que la web de la 18 va después de 14 y 19, y que `avisar_cliente` se prueba al final.

8. **El nombre `alertas` ya es del emisor de Sentry.**
   - Código: `pub mod alertas` en `api/src/lib.rs:10` (`api/src/alertas.rs`), y `AlertaCiclo` en `api/src/domain/ciclo.rs:41`.
   - Spec: crea `db/alertas.rs`, `routes/alertas.rs` y la tabla `alertas`.
   - No es un choque de compilación (espacios de nombres distintos), pero conviene que la spec diga «`crate::db::alertas`» y no «`alertas`» a secas para evitar confusiones.

9. **`AppError::Conflicto` tiene mensaje de viaje.**
   - Spec: R13-R15 y R12 responden 409 `conflicto`.
   - Código: el mensaje es «El viaje cambió. Revisa los datos antes de guardar.» (`api/src/error.rs:124`), que no aplica a una acción propuesta.
   - Corrección más pequeña: la spec anota que la 18 introduce un mensaje propio para el 409 de acciones (o la variante con mensaje), o acepta el genérico. Es una decisión de texto.

10. **`AppState` no tiene canal y hay 4 sitios que lo construyen.**
    - Código: `api/src/routes/mod.rs:37-44`; construcciones en `api/src/main.rs:273`, `api/tests/bitacora_global.rs:67`, `api/tests/salud.rs:35`, `api/tests/comun/clerk.rs:298`.
    - Spec: design L177-187 añade el canal.
    - Corrección: ninguna de fondo; la spec debería decir que el canal entra en `AppState` y que las pruebas lo construyen vacío.

11. **`tokio` no declara `sync` y el flujo SSE no tiene dependencia directa.**
    - Código: `api/Cargo.toml:58-65`; `tokio-stream` y `futures-util` solo en `Cargo.lock`.
    - Spec: design L177-187.
    - Corrección: la spec decide si se añade `tokio-stream` (y la feature `sync` de tokio) a `Cargo.toml`, cosa que `docs/stack.md` §5 debería aprobar, o si se escribe el `Stream` a mano sin crate nuevo.

12. **`FilaKpis` fija sus indicadores.**
    - Spec: design L166-167 agrega el KPI «En riesgo» a Inicio.
    - Código: `web/src/lib/ui/FilaKpis.tsx:7-43` tiene cinco fijos.
    - Corrección: la spec anota que el KPI se agrega al arreglo de `FilaKpis` (componente de la 7), no en otro lugar.

## 3. Qué necesita de fuera

- **Del humano o del despliegue**:
  - El **proveedor GPS** para las reglas diferidas (`gps_silencio`, `detenido`, `cita_por_eta`): requirements L364-370 lo deja pendiente y no bloquea. Datos y credenciales del proveedor son del humano (`AGENTS.md` §3).
  - La instancia real de **Clerk** para la sesión de monitoreo (en pruebas se usa el JWKS local de `api/tests/comun/clerk.rs`).
  - La configuración del **proxy** (Dokploy) para SSE (sin buffering y con `Authorization`): es despliegue, no código.
- **Se puede construir y probar en local con datos sintéticos**: las 4 reglas (todos los datos están en Postgres), el job como `tracker_servicio`, el dedupe por alcance, la auto-resolución, las rutas de reglas/alertas/acciones, aprobar/editar/descartar con recibos, `en_riesgo` en el listado y el resumen, el SSE con un cliente local, el panel y el diálogo (capturas en `docs/referencia/`). La escena de pruebas ya trae los 4 roles (`api/tests/comun/lectura.rs:34-75`).
- **Depende de otra feature pendiente** (no de fuera): 12 (campana), 14 (admin), 19 (Interruptor), 23 (aviso al cliente). `en_riesgo` no necesita fuera.

## 4. Reparto (4 partes)

Los archivos de registro compartidos (`api/src/routes/mod.rs`, `api/src/routes/openapi.rs`, `api/src/domain/mod.rs`, `api/src/db/mod.rs`, `api/src/casos/mod.rs`) los toca **solo la parte 2**; la parte 1 entrega sus módulos y la 2 los registra al integrar. `web/src/lib/api/{openapi.json,tipos.ts}` los regenera la 2.

| Parte | R-ids | Archivos |
|---|---|---|
| 1. Motor de evaluación | R4, R5, R6, R7, R8, R25 (lado del job), R26 | `db/migrations/00xx_motor_reglas.sql`, `api/src/domain/reglas/*` (puro: `evaluar`, `salida_tarde`, `retraso_acumulado`, `citas_empalmadas`, `monitorista_saturado`), `api/src/db/{reglas,alertas}.rs`, `api/src/casos/reglas/evaluar_reglas.rs`, `api/src/main.rs` (job), `api/tests/reglas_evaluacion.rs`, `api/tests/reglas_aislamiento.rs`, `api/tests/auth_rls.rs` (listas) |
| 2. Rutas con sesión y SSE de la API | R1, R2, R3, R9, R10, R11, R12, R13, R14, R15, R17, R25 (rutas) | `api/src/routes/{reglas,alertas,acciones,eventos}.rs`, `api/src/routes/mod.rs` (canal en `AppState`), `api/src/routes/openapi.rs`, `api/src/casos/reglas/{mod,listar_alertas,listar_acciones,resumen_alertas,aprobar_accion,editar_accion,descartar_accion,actualizar_regla}.rs`, `api/src/domain/mod.rs`, `api/src/db/mod.rs`, `api/src/casos/mod.rs`, `api/tests/reglas_acciones.rs`, `api/tests/reglas_sse.rs`, `web/src/lib/api/{openapi.json,tipos.ts}` |
| 3. Web del motor | R16, R20, R21, R24 | `web/src/lib/dominio/estados.ts` (parámetro `alertasActivas`), `web/src/lib/dominio/filtrosViajes.ts` (`en_riesgo` en la cola), `web/src/lib/ui/{PanelReglas,DialogoPropuesta,AccionPropuesta}.tsx` (+ pruebas), `web/src/routes/_monitoreo/inicio.tsx` (panel real), `web/src/routes/_monitoreo/despacho.tsx` (acciones y filtro `en_riesgo`), `web/src/routes/_monitoreo/viajes.$viajeId.tsx` (chip En riesgo), `web/src/lib/ui/FilaKpis.tsx` (KPI) |
| 4. SSE web, admin de reglas y Playwright | R18, R22, R23 | `web/src/lib/tiempo-real/{useEventos.ts,useEventos.test.ts}`, `web/src/routes/_monitoreo/admin/reglas.tsx`, `web/e2e/motor-reglas.spec.ts` |

Dependencias: la 4 (admin) necesita la 14; la 3 y la 4 necesitan el `Interruptor` de la 19; la 2 necesita el canal de `AppState` que declara ella misma. La 4 puede empezar por `useEventos` con un servidor SSE de prueba, y el admin queda al final.

---

# Lo que comparten las dos features (para el leader)

- **Archivos de registro**: `api/src/routes/mod.rs`, `api/src/routes/openapi.rs`, `web/src/lib/api/{openapi.json,tipos.ts}`, `docs/api-v2.md`, `docs/security.md`, `docs/conventions.md`, `db/migrations/README.md` y `api/tests/auth_rls.rs`. Si 18 y 19 corren a la vez, conviene que solo una toque el registro en cada momento (o una rama de integración al final): las dos partes de API chocan en estos archivos.
- **Orden recomendado**: `progress/orden-api.md:10` fija 19 → 23 → 18. La 19 crea `Interruptor` y la 18 lo reusa; la 18 además necesita el aviso de la 23. La API de la 18 (motor y rutas) puede empezar en paralelo con la 19 en sus módulos propios (`domain/reglas`, `db/reglas`, `db/alertas`), dejando el registro y los tipos para una integración al final.
- **Piezas de la 13 que ambas reusan**: `bitacora_eventos`, `recibos_escritura`, `Casilla`, `Toast`, `If-Match` y `Idempotency-Key`. La 13 está cerrada, así que no hay que esperar nada de ella; lo que falta es la extensión de eventos con regla (18) y el extractor de idempotencia sin `If-Match` (19).
- **Dependencia entre 19 y 18**: la 19 no necesita nada de la 18; la 18 sí necesita el `Interruptor` de la 19 (web) y `en_riesgo` es de la 18.
- **Pendientes de otras features que tocan a las dos**: 12 (campana, para SSE de la 18), 14 (admin, para R22 de la 18), 23 (`publicar_aviso_regla`, para R12 de la 18) y 20 (mapa y ETA, interino de R10 de la 19).
