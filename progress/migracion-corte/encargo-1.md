# Encargo: captura transaccional y reversa (17, parte 1)

Reglas: `encargo-comun.md`. Archivos y orden: `reparto.md`. Puedes hacer commit de tus archivos (por nombre, nunca `-A`) al publicar `db/migrations/0020_corte.sql`, `api/src/domain/corte.rs` y `api/src/db/corte.rs`.

## Qué construyes y pruebas en local

- **Migración `db/migrations/0020_corte.sql`** (y su sección en `db/migrations/README.md`):
  - Registro transaccional restringido de captura para la ventana (fuera del acceso de `tracker_app` y fuera del catálogo importable), que registra por cambio de fila operación, transacción, entidad, clave completa, acción, versión anterior/nueva y orden dentro de la operación (incluyendo borrados, relaciones, `notificaciones_estado` / `notificacion_lecturas` de `12` y tablas sin evento en `bitacora_eventos`).
  - Recibo único de ventana, destino, versión y huella en esquema auxiliar para idempotencia de reversa (`R32`).
  - Preparación y verificación de las FK diferidas de `decisiones_rol` y `vinculos_clerk` (`db/migrations/0004_auth_roles.sql:103,125`) para aplicar **solo tras el cierre positivo**, nunca antes de importar (`design.md` §5).
- **Dominio, DB, casos y script de reversa:**
  - `api/src/domain/corte.rs`: reglas puras de conciliación por operación, ventanas/plazos de contingencia (5 min decisión, 30 min recuperación, `R28`), traducción de instantes a `-06:00` y clasificación de cambios no representables en PHP (`R33`).
  - `api/src/db/corte.rs` y `api/src/casos/reversa/{mod,exportar,simular,aplicar,verificar}.rs`: exportación de paquete cifrado/manifiesto desde PostgreSQL normalizado, simulación en copia aislada de MariaDB congelada, aplicación idempotente por clave/versión/orden de dependencias y verificación independiente.
  - `scripts/reversa-corte`: etapas `inspeccionar` (por defecto), `exportar`, `simular`, `aplicar` y `verificar`; exige id de ventana, destino permitido, huella de versión y evidencia de aprobación para mutar. Se prueba contra la MariaDB local con seed (`compose.dev.yml` / `compose.ensayo.yml`).

## Pruebas exigidas por requisito (TDD: roja primero)

- **R28** (`api/tests/corte_reversa.rs::r28_freno_inmediato_y_plazos_contingencia`): falla si una infracción crítica, dos rondas fallidas o silencio humano permiten confirmar escrituras o exceden 5 min para decidir / 30 min para recuperar.
- **R29** (`api/tests/corte_reversa.rs::r29_detencion_nativa_y_drenaje`): falla si no drena transacciones/trabajos antes de `tracker_cambiar_fase(false, por)` (`0006_convivencia.sql:36`), si reactiva `refresco`/`clerk sincronizar` o si omite un commit cuya respuesta se perdió.
- **R30** (`api/tests/corte_reversa.rs::r30_vuelta_sin_cambios_y_proteccion_credenciales`): falla si confunde aborto previo con ventana donde escribió el detector de `12`, o si permite que `clerk sincronizar` sobreescriba contraseñas nativas/nuevas en Clerk tras apagar la escritura nativa.
- **R31** (`api/tests/corte_captura.rs::r31_exporta_altas_bajas_compensaciones_y_sin_evento`): falla si pierde altas, bajas, compensaciones, marcas de `notificacion_lecturas` (`12`), rollback excluido o cambios con el mismo instante (`updated_at` no basta).
- **R32** (`api/tests/corte_reversa.rs::r32_simulacion_e_idempotencia_por_clave_y_huella`): falla si aplica directo sin simular, si repetir el mismo paquete cambia filas ya aplicadas o si continúa ante conflicto de versión, vínculo o destino alterado.
- **R33** (`api/tests/corte_reversa.rs::r33_preserva_exclusivos_sin_reactivar_bajas_ni_reenviar`): falla si reactiva bajas, enlaces revocados o notas/anulaciones de incidencias, o si pierde el original y bitácora en PostgreSQL / copia cifrada.
- **R34** (`api/tests/corte_reversa.rs::r34_conciliacion_completa_y_rechazo_de_discrepancia`): falla si aprueba la vuelta con operaciones sin destino, duplicadas o conteos/sumas/accesos PHP divergentes.
- **R35** (`api/tests/corte_reversa.rs::r35_recuperacion_incompleta_mantiene_pausa`): falla si ante paquete dañado, estado desconocido o plazo vencido abre algún escritor o reimporta sobre datos nativos.

## Piezas reutilizables y trampas

- Reusa `db::fase::confirmar_escritura`, `CLAVE_FASE` (`api/src/db/fase.rs:12,58`), `tracker_cambiar_fase` (`db/migrations/0006_convivencia.sql:36`), `api/src/db/recibos.rs` (`recibos_escritura`), `api/src/db/eventos.rs` (`bitacora_eventos`) y el importador (`api/src/importador/`) como biblioteca de lectura/comparación sin editarlo.
- **Trampas:** `tracker_app` no debe tener lectura ni escritura sobre el registro de captura (`auth_rls.rs`); en `0012_administracion.sql` (`feat/migracion-administracion`) `bitacora_eventos` tiene `ck_bitacora_eventos_administracion` y RLS que oculta `entidad IN ('cliente','usuario')` a `monitorista`, así que la captura transaccional no puede depender de `bitacora_eventos`; las contraseñas en Clerk nunca se exportan de vuelta a bcrypt.
- **Qué espera datos externos (no en local):** autorización y destino real de copia en Hostinger para volver en producción; en local todo corre sobre MariaDB/Postgres aislados.

Informe: `progress/migracion-corte/informe-1.md`.
