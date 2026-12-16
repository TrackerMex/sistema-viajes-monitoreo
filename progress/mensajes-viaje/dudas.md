# Dudas — mensajes-viaje (23)

Cada duda lleva mi recomendación. «Verificado» significa comprobado en `main` o
en la rama citada con `git show`, sin cambiar de rama. Nada de esto bloquea el
reparto: la parte 1 puede arrancar y dejar estas decisiones escritas en su
informe; las dos que tocan texto de la spec (D1 y D5) conviene corregirlas al
implementar, sin cambiar reglas de negocio.

1. **D1 — Valores exactos de `Allow` en el 405 (R4, R5).** La spec (ya enmendada)
   pide JSON con `Allow` siguiendo el patrón de la 12 y la 14, pero no enumera
   el valor por ruta. Verificado: `solo_get` (`main:api/src/routes/respuestas.rs:16-21`)
   solo cubre rutas GET con `Allow: GET`, y el `method_not_allowed_fallback` de
   la 14 (`feat/migracion-administracion:api/src/routes/respuestas.rs:54`) sale
   sin `Allow`. La ruta de mensajes admite GET y POST a la vez. *Recomendación:*
   `Allow: GET, POST` en `/viajes/{id}/mensajes`, `Allow: POST` en
   `/avisos-operador` y en las dos marcas, `Allow: GET` en
   `/notificaciones/mensajes`; HEAD lo atiende el handler GET como en el resto
   de la API (no agregar caso especial). La parte 1 lo deja fijado por prueba.

2. **D2 — De dónde sale `solo_lectura` en R7.** R7 devuelve el campo sin decir
   quién lo calcula. Verificado: la 12 lo deriva en el servidor dentro de la
   transacción (`feat/migracion-notificaciones:api/src/casos/notificaciones/listar_planificaciones.rs:28-42`,
   vía `estado_copia::para_usuario`, que ya existe en `main:api/src/db/estado_copia.rs`).
   *Recomendación:* lo mismo en `notificaciones_mensajes` — el servidor lo
   deriva de la fase en la misma transacción; la web nunca lo calcula ni lo
   puede pedir por parámetro.

3. **D3 — Paginación de R2 sin parámetros declarados.** R2 devuelve
   `pagina`/`limite` pero la spec no fija su entrada ni topes. Verificado:
   `main:api/src/domain/paginacion.rs:6-12` ya trae el patrón de lectura
   (omisión 50/1, máximo 500). *Recomendación:* reusar ese módulo sin tocarlo,
   igual que el resto de listados.

4. **D4 — `autor_nombre` y formato de `regla_proponente` en mensajes «regla»
   (R2, R9).** R2 exige `autor_nombre` siempre y R9 guarda `regla_proponente`,
   pero ninguna de las dos specs (23 ni 18) dice qué texto lleva cada campo
   cuando el autor es el motor. *Recomendación:* `regla_proponente` guarda la
   **clave** de la regla (`salida_tarde`, …) y `autor_nombre` el **nombre
   visible** de esa regla, resuelto al insertar con un JOIN a `reglas` dentro
   del caso `publicar_aviso_regla` (que recibe ambos datos del llamador o la
   clave y los resuelve él). La parte 1 lo fija por prueba antes de que la
   parte 2 pinte la etiqueta «Aviso de monitoreo».

5. **D5 — El design de la 23 cita rutas web que la rama 12 ya no usa así.**
   `design.md:40` pone `CampanaMensajes` en `web/src/lib/notificaciones/` y
   montada en `_cliente.tsx`. Verificado en la rama 12: la campana vive en
   `web/src/lib/ui/CampanaNotificaciones.tsx`, entra por la prop `campana` de
   `MarcoApp` (`MarcoApp.tsx:40` en esa rama) y la pasa `marco.tsx` solo para
   monitoreo; no existe `web/src/lib/notificaciones/`. *Recomendación:* el
   reparto ya sigue la estructura real de la 12 (parte 3); al implementar,
   corregir esa viñeta del design en vez de crear la carpeta paralela.

6. **D6 — Nombre y firma del escritor con regla (R9).** La spec decide el
   comportamiento (`actor_id` nulo, `regla_proponente` con valor, solo
   `tracker_servicio`) pero no el nombre de la función ni quién es su dueño
   en la base. Verificado: el patrón del repo son funciones `SECURITY DEFINER`
   con `search_path` fijo y `EXECUTE` acotado (`main:db/migrations/0006_convivencia.sql:36,57`).
   *Recomendación:* función nueva en `0018` (p. ej. `tracker_registrar_evento_regla`)
   con `REVOKE ALL ... FROM PUBLIC` y `GRANT EXECUTE` solo a `tracker_servicio`,
   invocada desde `api/src/db/eventos.rs` sin tocar la firma de `registrar`;
   la parte 1 lo nombra en su informe y lo prueba denegando el mismo INSERT a
   `tracker_app`.

7. **D7 — Intervalo de sondeo de la conversación (R10).** La spec fija 30 s para
   la campana (R12) pero no para el panel de conversación. *Recomendación:*
   el mismo patrón de la 12 en primer plano (`INTERVALO_SONDEO_MS`,
   `feat/migracion-notificaciones:web/src/lib/api/notificaciones.ts:14`): 30 s
   con `refetchIntervalInBackground: false`, más el refresco al volver el foco
   que ya trae TanStack Query. Si se prefiere otro valor, que lo fije la parte
   2 en su informe, no el código compartido.

8. **D8 — Número de migración `0018` frente a las ramas vivas.** Verificado con
   `git ls-tree <rama> db/migrations/`: la 14 usa `0012`, la 24 trae `0013`, la
   12 trae `0014`, la 15 trae `0015`; la 19 prevé `0016`, la 16 prevé `0017` y
   la 18 prevé `0019` (enmienda de esa feature), así que `0018` está libre
   entre las conocidas. *Recomendación:* la parte 1 comprueba el árbol al
   empezar y, si otro número se ocupó antes, renombra la suya y actualiza la
   cita de `design.md:53`; el número viaja con la rama, no al revés.

9. **D9 — Base de implementación: 12 y 14 deben ir fusionadas antes.** El
   reparto asume el orden de `progress/orden-api.md` (14 → 12 → … → 19 → 23).
   Si al implementar la 23 alguna no está en la base, las consecuencias ya
   están repartidas: sin 14, la parte 1 copia `envio.rs` literal desde su
   rama (precedente del modelo de la 19); sin 12, la parte 3 entrega solo la
   campana de cliente y deja la sección de monitoreo anotada. *Recomendación:*
   fusionar 14 y 12 antes de abrir el worktree de la 23; es lo que el orden
   ya manda y evita las dos copias condicionales.

10. **D10 — Campos de cada conversación en la respuesta de R7.** R7 enumera la
    respuesta envolvente y el criterio, pero no los campos de cada elemento de
    `conversaciones`. *Decidido como propone la revisión cruzada (H4):* cada
    conversación trae al menos `viaje_id`, `folio`, `cliente` (nombre),
    `ultimo_mensaje` (`id`, `autor_nombre`, `origen`, `cuerpo`, `created_at`)
    y `no_leidos` de ese viaje; la parte 1 fija la lista exacta en
    `contrato-listo.md` y la parte 3 pinta solo eso.

## Sin duda

No hay contradicción abierta entre la spec ya enmendada y el código de `main`
o de las ramas citadas en lo que toca al reparto: sesión/fase/recibos/eventos
de viaje existen en `main`; `EnvioDeAlta` y el patrón 405 están en la rama 14
con las firmas citadas en los encargos; `EscrituraDeNotificaciones`, el mensaje
de las marcas, el panel con slot `campana` y el sondeo de 30 s están en la
rama 12 tal como se citan; la variante `multilinea` de `Campo` ya está en la
rama 15 (`web/src/lib/ui/Campo.tsx:13`, verificado con `git show`); y la
lectura global de eventos de la rama 24 no trae escritor con regla (no se
confunde con el de R9). El teléfono de R6 tiene su cadena completa en `main`
(`0001_base.sql:101,108,766,780`) y `percent-encoding` ya es dependencia
directa (`api/Cargo.toml:78`).

## Decisiones del leader (2026-12-16)

- **D1, D2, D3, D5, D6, D7, D8 y D9:** se sigue la recomendación.
- **D4, cambia:** la tabla `reglas` la crea la 18, que va después. `publicar_aviso_regla` recibe del llamador la clave de la regla y su nombre visible, sin consultar `reglas`. `regla_proponente` guarda la clave y `autor_nombre` el nombre. La prueba usa una clave y un nombre de ejemplo.
- **D10:** la lista de campos de cada conversación queda como propone la revisión cruzada (H4): `viaje_id`, `folio`, `cliente`, `ultimo_mensaje` y `no_leidos`, y la parte 1 fija la lista exacta en `contrato-listo.md`.
