# Revisión independiente — API de la 18, parte 1 (motor-reglas)

Revisor: tracker-oc3 (solo lectura y pruebas focalizadas; sin editar código, sin commit).
Alcance: commits `7efc430`, `7017ef4`, `cac6849`, `94eb4bc`, `bbf5962`, `dcdec72` y
`b248a60` contra `specs/motor-reglas/` (requirements y design) en este worktree.

**Veredicto: APROBADA la parte API (parte 1)**, con las observaciones menores de
abajo. No es aprobación de la feature completa: las rutas definitivas, el SSE
funcional y `en_riesgo` son de la parte 2 por reparto, y la trazabilidad aún no
se llenó (ver hallazgo menor 4).

## Lo comprobado

- **Límites de umbral (R2/R6).** `validar_umbral` y los rangos por regla en
  `api/src/domain/reglas/mod.rs:89` coinciden con el design (U1 5–240,
  U2 15–480, U3 5–120, U4 5–200) y la semilla de la 0019 usa los defaults del
  design (30/45/30/40, `0019_motor_reglas.sql:44`). Los cuatro comparadores
  son estrictos como manda R6 (`<= umbral` no dispara en `salida_tarde.rs:26`
  y `retraso_acumulado.rs:51`; `>= umbral` no dispara en
  `citas_empalmadas.rs:54`; `<= umbral` no dispara en
  `monitorista_saturado.rs:41`), con pruebas debajo/igual/encima en el dominio
  y la de integración `r6_en_el_limite_exacto_no_dispara_y_un_minuto_arriba_si`.
  La ventana de 7 días incluye el límite exacto (`mod.rs:80`, su prueba).
- **Dedupe del disparo (R5).** Única parcial `uq_alertas_disparo_activo
  (regla_id, alcance) WHERE estado='activa'` (`0019:82`) y la función del job
  inserta con `ON CONFLICT … DO NOTHING` en la misma transacción
  (`0019:192`, acción con `ON CONFLICT (alerta_id) DO NOTHING` en `:200`).
  `r5_un_disparo_crea_alerta_accion_y_evento_y_no_duplica` y
  `r4_dos_pasadas_simultaneas_no_duplican` lo cubren corriendo la pasada dos
  veces y dos a la vez.
- **Auto-resolución (R7).** `tracker_motor_resolver_alerta` (`0019:218`) pasa a
  `resuelta`/`auto` con su evento y no toca la acción; `resolver_limpias`
  (`db/alertas.rs:171`) solo cierra las que salieron de los disparos de la
  pasada. `r7_…_la_alerta_se_resuelve_y_la_accion_queda` afirma estado,
  `resuelta_por`, acción pendiente e historial, y que al volver la condición
  hay disparo nuevo.
- **RLS y fase (R4/R8/R26).** Job cada 60 s en `main.rs:299`, sin
  `SET LOCAL ROLE tracker_app`: `confirmar_escritura` primero (capacidad
  apagada ⇒ cero creaciones, `r8_…_no_crea_nada`), luego
  `pg_try_advisory_xact_lock` propio (sin lock ⇒ omite en silencio) y •
  `pasada_periodica` traga el error con `warn` y sigue (`evaluar_reglas.rs:61`).
  Las funciones del job llevan `search_path … pg_temp`, `REVOKE ALL FROM
  PUBLIC` y `EXECUTE` solo a `tracker_servicio` (`0019:212`, `:251`); las
  políticas de sesión exigen monitoreo/`admin` efectivo y capacidad
  encendida, con `EXISTS` de integridad en los eventos
  (`evento_regla`/`evento_alerta`/`evento_accion`, `0019:331`). La suite
  `reglas_aislamiento` (6) cubre cliente sin lectura, sin sesión nada, solo
  admin escribe reglas, DML directo del servicio = `42501`, `tracker_app`
  sin insertar y el aviso de acción (abajo). La publicación de aviso aprobado vía `publicar_aviso_regla` (R12, lado SQL de la parte 1): la 0019 no dio `EXECUTE` de la función de la 23 a `tracker_app`; creó `tracker_publicar_aviso_de_accion` (`0019:261`,
  `GRANT` a `tracker_app` en `:297`) que valida monitoreo activo, acción
  pendiente y de tipo `avisar_cliente`, bloquea la acción `FOR UPDATE`,
  toma viaje/regla/nombre de la propia acción (nunca del que llama) y delega
  en `tracker_publicar_aviso_regla`, que a su vez relee capacidad y toma el
  bloqueo de fase. Resuelve en la práctica el bloqueo de
  `bloqueos-resueltos.md` sin tocar la firma de la 23. Su prueba
  (`r26_avisar_cliente_solo_desde_monitoreo_y_solo_pendiente`) afirma el
  `NULL` ante tipo incorrecto y el `42501` para un cliente.
- **Contrato y provisionales (R1–R3, R8–R11, R17).** `b248a60` publica las 9
  operaciones y el canal `broadcast` en `AppState` (`routes/mod.rs:68`,
  capacidad en `main.rs`); los manejadores responden tras la guarda
  (`UsuarioAdmin`/`UsuarioMonitoreo`: 401/403 reales) con `error_interno`
  provisional, como declara `contrato-listo.md`. Que el `PUT` provisional no
  valide rangos ni `EscrituraNativa` todavía es lo repartido a la parte 2,
  no un defecto de esta parte.

## Suites corridas (esta revisión)

`cargo test --test reglas_evaluacion --test reglas_aislamiento --test entorno_dev`
sobre `tracker_dev_18` (5433): **6 + 6 + 7, todo en verde** (la primera
corrida se cortó por saturación de CPU del equipo; la segunda, con log a
archivo, terminó `exit=0`).

## Hallazgos menores (no bloquean esta parte; van a la parte 2 o al cierre)

1. **Alerta de una regla desactivada no se auto-resuelve.** `activas()`
   (`db/alertas.rs:159`) filtra `r.activa`, así que al apagar una regla sus
   alertas quedan `activa` y contarían en el resumen de la parte 2. Es
   defendible («su condición dejó de evaluarse»), pero el resumen debería
   decidir lo mismo o el design debe decirlo; hoy no lo dice en ninguna parte.
2. **`citas_empalmadas` normaliza el lugar sin quitar acentos**
   (`citas_empalmadas.rs:11`: solo espacios y minúsculas). Dos lugares que
   solo difieren en acentos cuentan como distintos: falso negativo seguro,
   pero distinto del criterio `ci_ai` del resto del sistema.
3. **`tracker_publicar_aviso_de_accion` devuelve `NULL` silencioso** si la
   acción no está pendiente o no es `avisar_cliente` (`0019:287`), y su
   validación de texto sale como `22023` crudo (`:277`). La parte 2 debe
   validar el cuerpo antes de llamarla (409 al aprobar lo no pendiente,
   `datos_invalidos` al texto) para que el usuario no vea un 500 de SQL.
4. **`specs/motor-reglas/traceability.md` sigue todo en «pendiente»**
   (el informe-1 sí trae su tabla R-id → prueba → commit). Hay que llenarla
   al cerrar cada parte; la regla del repo no aprueba la feature con filas
   pendientes, así que antes del cierre de la 18 toca ponerse al día.
5. **`GRANT UPDATE` amplio a `tracker_app` en `alertas`/`acciones_propuestas`**
   (`0019:120`): por SQL directo, un monitoreo puede saltarse el control de
   versión de la parte 2. Es el patrón de siempre en esta base (RLS como
   respaldo, lógica en los casos); queda anotado por si la parte 2 quiere
   acotar las columnas al momento de decidir.

## Veredicto

La parte API (migración, dominio, job y contrato) **queda aprobada** contra
R2 (rangos), R4, R5, R6, R7, R8 (lado job) y R26, con la publicación de aviso
aprobado resuelta por la vía del envoltorio de la 0019 mejor que por el
`GRANT` que sugería la preparación. Lo demás (rutas definitivas, SSE real,
`en_riesgo`, web) es alcance declarado de las partes 2–4 y no se juzga aquí.
