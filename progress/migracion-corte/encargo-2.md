# Encargo: fase, última corrida y accesos (17, parte 2)

Reglas: `encargo-comun.md`. Archivos y orden: `reparto.md`. Puedes hacer commit de tus archivos (por nombre, nunca `-A`).

## Qué construyes y pruebas en local

- **Evidencia ampliada de verificación (`api/src/importador/{reporte,verificacion}.rs`):**
  - Las sumas decimales exactas de los primeros 60 bits de MD5 por fila canónica ya se calculan en `api/src/importador/verificacion.rs:258-271`, pero `reporte.rs:56-66` solo guarda `filas_origen`, `filas_postgres` y `huella_cuadra`. Expón ambas sumas, el resultado JSON (o «no aplica») y el contexto de omisiones (sin valores de filas) en el reporte protegido (`R18`–`R19`).
- **Comandos de corte, fase y operador (`api/src/casos/corte_operacion/`, `api/src/cli/corte.rs`, `api/src/main.rs`, `compose.produccion.yml`):**
  - Coordinación de última corrida completa (`tracker-api importar completo --reporte <ruta>`), verificación de `importador_corridas` por id de corrida y `marca_origen`, y transición indivisible con `tracker_cambiar_fase(true|false, por)` (`R17`, `R24`).
  - Definición en `compose.produccion.yml` del lugar de ejecución post-corte para `clerk invitar|vincular|reconciliar|correo` y `accesos` (de `14`) con rol dueño y `CLERK_SECRET_KEY` (hoy solo lo tiene `refresco:47-62`, que se retira en `R36`), manteniendo bloqueo ante capacidad apagada (`R25`).
  - Primera pasada del detector de planificaciones (`12`) tras la carga final para verificar o inicializar `planificacion_baseline_viaje_id` (`notificaciones_estado`, `0001_base.sql:746-748`) antes de abrir altas (`R25`).

## Pruebas exigidas por requisito (TDD: roja primero)

- **R14** (`api/tests/corte_fase.rs::r14_drenaje_y_stop_refresco_sin_reinicio`): falla si queda corrida activa, reintento o bloqueo de fase tomado tras `SIGTERM` (< 5 s, salida 0), si no libera `pg_try_advisory_lock(CLAVE_FASE)`, si no rechaza cambios de acceso intentados durante la transición sin efecto, o si ante una respuesta incierta de Clerk al interrumpir el refresco da por hecha la congelación sin conciliar ese usuario.
- **R17** (`api/tests/corte_importador.rs::r17_ultima_corrida_y_codigos_salida`): falla si acepta salida distinta de 0 (1 fase desconocida/error, 2 esquema/datos, 3 discrepancia, 4 transición/otra corrida, 5 capacidad encendida), marca anterior o commit incierto.
- **R18** (`api/tests/corte_importador.rs::r18_veintinueve_tablas_conteos_sumas_y_json`): falla si falta una de las 29 tablas (`catalogo::TABLAS`), si cambia un valor con igual conteo o si cambia solo JSON sin detectarse en las sumas/huellas del reporte.
- **R19** (`api/tests/corte_importador.rs::r19_conciliacion_fisico_importable_y_exclusiones`): falla si no distingue físico vs. importable, si omite exclusiones aprobadas (`catalogo.rs:89-106`) o si deja pasar `fecha_implausible` o huérfana nueva sin revisión.
- **R20** (`api/tests/corte_clerk.rs::r20_doble_pasada_clerk_sin_cambios_en_segunda`): falla si la segunda `clerk sincronizar` modifica cuentas, si `clerk importar`/`sincronizar` con salida 1/4/5 muta antes de comprobar fase, si el parte no registra altas, bajas, reactivaciones y cambios de correo/contraseña conciliados uno a uno, o si alguna llamada saliente hacia el doble de Clerk envía roles o clientes.
- **R21** (`api/tests/corte_clerk.rs::r21_accesos_finales_roles_clientes_y_ultimo_admin`): falla si convierte automáticamente un `editor` heredado en `monitorista`/`cliente_editor`, deja pasar permisos adicionales o desprotege al último `admin`.
- **R22** (`api/tests/corte_clerk.rs::r22_falla_clerk_conserva_resultado_por_usuario`): falla si ante 429 o caída de Clerk reintenta o continúa con resultado incierto, si omite el segundo factor en monitoreo, o si con la capacidad ya encendida una indisponibilidad que impide iniciar sesión no deja constancia como señal de contingencia de R28 (sin reabrir admisión).
- **R23** (`api/tests/corte_fase.rs::r23_rechazo_503_antes_del_cuerpo_y_en_tareas`): falla si alguna ruta de escritura (o tarea como el detector de `12`) muta con capacidad apagada/ilegible, si `tracker_servicio` logra DML directo (debe dar `42501`), o si en una prueba con dos instancias contra la misma base la segunda no rechaza con 503 antes del cuerpo tras apagar la capacidad.
- **R24** (`api/tests/corte_fase.rs::r24_activacion_indivisible_y_bloqueo_exclusivo`): falla si `tracker_app` o `tracker_servicio` pueden cambiar fase, o si un escritor confirma con la fase anterior tras `tracker_cambiar_fase`.
- **R25** (`api/tests/corte_fase.rs::r25_bloqueo_comandos_heredados_y_baseline_detector`): falla si `importar`/`clerk sincronizar`/`refrescar` no salen con código 5 con capacidad encendida, o si no fija/verifica `planificacion_baseline_viaje_id`.
- **R26** (`api/tests/corte_fase.rs::r26_apertura_fase_por_rol_y_503_si_ilegible`): falla si `GET /api/v2/fase` no devuelve `escritura_nativa=true`, `solo_lectura=false`, `ultimo_refresco` y `atrasado=false` con los cuatro roles, si no responde `503 base_no_disponible` cuando falla la lectura, o si en una prueba con dos instancias tras `tracker_cambiar_fase` ambas no responden la fase nueva sin aviso de convivencia o una pasada del detector lanzada en ambas duplica la planificación.

## Piezas reutilizables y trampas

- **Módulo real (choque `17-C2`):** la función de guarda de comandos es `db::comando::tomar_para_comando` (`api/src/db/comando.rs:43`), **no** `db::fase::tomar_para_comando`.
- Reusa `api/src/cli/{clerk,accesos,refrescar}.rs`, `api/src/casos/clerk/reconciliar.rs`, `buscar_por_external_id` (`feat/migracion-administracion:api/src/clerk/backend.rs:156`), `api/src/routes/escritura.rs` (`EscrituraNativa`), `api/src/routes/fase.rs` y `api/tests/convivencia_*.rs`.
- **Trampa `17-C5`:** en `compose.produccion.yml:62`, `refresco` usa `restart: unless-stopped`: en T es un `stop` explícito (no crash) y al cierre positivo se retira `refresco` del compose sin detener `servidor`.
- **Qué espera datos externos:** credenciales TLS/IP restringida de MariaDB Hostinger, `CLERK_SECRET_KEY` de producción y ejecución real en Dokploy. En local se prueba contra MariaDB seed, Postgres de prueba y doble/instancia dev de Clerk.

Informe: `progress/migracion-corte/informe-2.md`.
