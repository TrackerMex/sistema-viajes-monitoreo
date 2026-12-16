# Dudas del reparto (18, motor-reglas)

Cada duda trae lo que dice la spec, lo que hay en el código (verificado en `main` o en la rama citada) y una recomendación. Ninguna bloquea el reparto; la 1 y la 2 sí condicionan el encargo 2 tal como quedó escrito.

1. **Aprobar `reasignar_monitorista` no tiene una acción lista en `aplicar`.** El design (tabla de R12) dice que se reusa `casos::monitoreo::aplicar` para «cambiar `operador_monitoreo`». En la rama 14 (`api/src/casos/monitoreo.rs:264`), `aplicar` solo acepta `estadoViaje`, `reaperturas` y `seguimiento`/`gps`/`estadoTramo`; el GEO se captura como campo `operador_monitoreo` dentro de la captura de `seguimiento` (`validar_captura`, GEO-01…GEO-06). _Recomendación (ya escrita en el encargo 2):_ aprobar llama `aplicar(tx, viaje, Some(tramo), "seguimiento", {"operador_monitoreo": destino})` por cada tramo elegido, dentro de la misma transacción; no hace falta tocar la 14 ni duplicar la validación del GEO en la 18.

2. **El evento actor+regla puede no caber en el escritor de la 23.** La enmienda dice que la 18 «lo amplía si hace falta», pero no dice quién ni con qué firma: el escritor de la 23 admite solo `actor_id` nulo para `tracker_servicio` (23, R9), y los eventos de aprobar/editar/descartar llevan actor y regla en transacción de sesión; `db::eventos::registrar` de la 13 (`main:api/src/db/eventos.rs:51`) no escribe `regla_proponente` y exige usuario. _Recomendación:_ al integrar, la parte 2 revisa la firma real que dejó la 23; si ya admite actor+regla, se usa sin tocar nada; si no, la parte 2 amplía `api/src/db/eventos.rs` (condicional ya puesto en `reparto.md`) sin cambiar la firma de `registrar`, y lo deja en su informe. No crear un segundo escritor en la migración 0019.

3. **La baja de rol (14 R12) no tiene mecanismo de cierre del SSE abierto.** R17 dice «el flujo se cierra» ante la baja, pero el design solo define revalidación al (re)conectar: un flujo ya abierto seguiría recibiendo invalidaciones (solo ids) hasta que caiga la conexión. _Recomendación:_ que la parte 2 revalide el rol de la sesión en cada latido de 15 s del handler (consulta acotada por conexión) y cierre el flujo si dejó de ser monitoreo; si se prefiere no pagar esa consulta, que la spec lo baje a «al reconectar» y se corrija R17. Queda para el leader; el encargo 2 ya pide la prueba de cierre al reconectar.

4. **`Interruptor` no existe todavía en ningún código verificado.** Ni en `main` ni en el tip de `feat/enlace-publico-seguimiento` hay `web/src/lib/ui/Interruptor.tsx` (el reparto de la 19 lo crea en su parte 3). _Recomendación:_ la parte 4 solo arranca el admin con la 19 fusionada en la base; si falta, entrega hook y campana y deja el admin anotado, sin crear el `Interruptor` (dueño: 19).

5. **La ruta de la campana en el design no coincide con la real.** El design (Archivos afectados) cita `web/src/lib/notificaciones/CampanaNotificaciones.tsx`; la 12 la dejó en `web/src/lib/ui/CampanaNotificaciones.tsx` (verificado en su rama, y es donde trabaja la parte 4). _Recomendación:_ usar la ruta real; corregir la spec es cosmético y queda para quien integre.

6. **`publicar_aviso_regla` no tiene firma cerrada en la spec de la 23.** Su design dice que «recibe una transacción activa», pero no fija parámetros (¿viaje, regla, mensaje, incluir_detalle, emisor?). _Recomendación:_ la parte 2 lee la firma real de la implementación de la 23 al integrar (su `contrato-listo.md` debería declararla) y adapta la llamada; si la firma no calza con los parámetros editables de R13, se anota en el informe de la parte 2 y se resuelve con el dueño de la 23, no con un atajo en la 18.

7. **Doble ubicación del dominio en el design.** «Archivos afectados» lista a la vez `api/src/domain/reglas/{…}.rs` y `api/src/domain/reglas.rs`. _Recomendación (ya aplicada en el reparto):_ un solo directorio `domain/reglas/` con su `mod.rs`; borrar la mención al archivo suelto al integrar.

Ya resuelto al verificar (no es duda): el número del KPI «En riesgo» quedó definido por la enmienda (el `total` de `GET /api/v2/viajes?en_riesgo=true&limite=1` con la fecha de Inicio), contra lo que señalaba la comprobación previa.

## Decisiones del leader (2026-12-16)

- **1, 2, 4, 5 y 7:** se sigue la recomendación.
- **3:** el flujo se cierra de verdad. La parte 2 revalida la sesión y el rol en cada latido de 15 s y cierra si la persona dejó de ser de monitoreo o su cuenta se desactivó. La prueba baja el rol con el flujo abierto y comprueba que se cierra en el siguiente latido.
- **6:** `publicar_aviso_regla` recibe la transacción activa, el viaje, la clave de la regla, su nombre visible y el mensaje. La 23 lo publica así en su `contrato-listo.md`.
