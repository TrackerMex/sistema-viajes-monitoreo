# Encargo: ventana, ensayo, telemetría web y cierre (17, parte 4)

Reglas: `encargo-comun.md`. Archivos y orden: `reparto.md`. No haces commit.

## Qué construyes y pruebas en local

- **Telemetría web depurada y CSP (`web/package.json`, `web/src/lib/telemetria.ts`, `web/src/lib/telemetria.test.ts`, `web/src/lib/csp.ts`):**
  - Instala `@sentry/react@11.27.0` (`docs/stack.md:104`, con `pnpm --dir web add @sentry/react@11.27.0`).
  - Configura Sentry con lista cerrada: solo versión, plantilla de ruta y código de error; **nunca** identificadores, URL real, usuario, cabeceras, cuerpos, grabaciones de sesión ni datos de viaje (`R37`). Falla de telemetría no reintenta escrituras. Prueba con transporte falso y marcadores sintéticos.
- **Verificación web de apertura (`web/e2e/corte_apertura.spec.ts`, `E2E_PUERTO=4177`):**
  - Comprueba en el navegador (con respuestas simuladas propias en el spec, sin tocar `web/e2e/api-sintetica.ts`) los cuatro roles, navegación por rol y `useFase()` en `MarcoDeSesion` (`web/src/lib/auth/marco.tsx:32`, **no** en `MarcoApp` — choque `17-C3`): al cambiar a `escritura_nativa=true` / `solo_lectura=false` / `atrasado=false` (aunque `ultimo_refresco` siga constante), desaparece el aviso de convivencia y se habilitan envíos; ante `503 solo_lectura` o lectura fallida se invalidan y bloquean.
- **Ensayo, reloj de ventana, acta y procedimiento (`scripts/ensayo-corte`, `api/tests/corte_ventana.rs`, `docs/corte/{procedimiento-ventana,acta-en-blanco}.md`, `docs/security.md`):**
  - `scripts/ensayo-corte` orquesta en local sobre `compose.ensayo.yml` compuesto con los servicios PHP (`bitacora` y `planificador` de `compose.linea-base.yml` o agregados por esta parte a `compose.ensayo.yml`, aislado de producción) las corridas de `design.md` §4: ida completa, aborto antes de activar, activación sin tráfico, corte de `refresco`, detector en dos réplicas, conmutación/caché, vuelta con tráfico (`scripts/reversa-corte` de la parte 1) y falla en reversa.
  - Reloj y ventana simulados (segundo domingo tras ensayo aprobado 02:00 CDMX, T−48 h, T+30, T+40, A+60), bloqueo de ejecución concurrente, verificación de restauraciones y contraste contra la línea base de `docs/stack.md` §6.3 (p95 122 ms / 4 ms; límite +20 % = 146,4 / 4,8 ms; corridas 22,0 / 21,6 s).
  - Plantilla de acta en blanco (`docs/corte/acta-en-blanco.md`) y procedimiento (`docs/corte/procedimiento-ventana.md`) sin secretos ni datos reales; sección de confidencialidad y custodia en `docs/security.md`.

## Pruebas exigidas por requisito (TDD: roja primero)

- **R8** (`api/tests/corte_ventana.rs::r8_ventana_responsables_domingo_02_y_avisos`): falla si falta suplente, aviso T−48 h, conformidad técnica o si reutiliza un acta de ensayo en producción; comprueba veto de cualquier integrante y silencio sin reapertura.
- **R9** (`api/tests/corte_ventana.rs::r9_aislamiento_staging_rechaza_destino_productivo`): falla si un adaptador recibe un destino productivo o desconocido y modifica algo antes de detenerse, o si un arranque con versión o estructura distinta de la ensayada (o con datos no sintéticos ni copia autorizada) no se detiene antes de la primera corrida.
- **R10** (`api/tests/corte_ventana.rs::r10_ensayo_completo_ida_y_dos_vueltas`): falla si omite vuelta con cambios, interrupción/reanudación, caída de Clerk o concurrencia, o si pierde/duplica operaciones.
- **R11** (`api/tests/corte_ventana.rs::r11_senales_freno_20_por_ciento_y_tercer_intento`): falla si supera +20 % frente a `docs/stack.md` §6.3 o permite un tercer intento sin revisión del leader.
- **R12** (`api/tests/corte_ventana.rs::r12_restauracion_previa_y_ensayo_clerk_real`): falla si acepta un archivo sin restauración comprobada de relaciones/secuencias/permisos o si falta el paso de ensayo con instancia real de Clerk en la lista previa.
- **R13** (`api/tests/corte_ventana.rs::r13_ejecucion_unica_y_reanudacion_durable`): falla si permite dos ejecuciones paralelas en el mismo entorno, pierde paso/plazo al reanudar, o si un arranque con ambiente, identidad de destino, versión o autorización distintos de los registrados (o sin paso precedente comprobado) no se detiene sin efectos.
- **R15** (`scripts/ensayo-corte` + `api/tests/corte_ventana.rs::r15_barrera_php_congelado_y_acceso_restringido`): la matriz de métodos/roles/selectores del inventario (47 escrituras, 2 lecturas con escritura, variantes `_method`, DDL y consola) se ejecuta contra ambos PHP del ensayo congelado y afirma cero cambios de datos y de esquema (conteos y sumas antes/después) y cero efectos externos; la consulta interna autorizada muestra la fecha de congelación y ningún cliente lee el origen. Si una vía escribe, el conteo lo delata.
- **R16** (`api/tests/corte_ventana.rs::r16_punto_retorno_intacto_tras_congelar`): falla si un cambio tardío altera MariaDB congelada o si el respaldo final carece de conteos/sumas verificables.
- **R27** (`api/tests/corte_ventana.rs::r27_observacion_por_minuto_y_plazos_t30_t40_a60`): falla si avanza reloj más allá de T+30, T+40 o A+60 sin decisión positiva o con telemetría faltante; la prueba lee tres minutos del acta simulada y afirma los siete contenidos en cada uno (salud, acceso, aislamiento, estado de ambos escritores, tareas, errores y capacidad de recuperación).
- **R36** (`api/tests/corte_ventana.rs::r36_cierre_unico_escritor_y_retiro_refresco`): falla si cierra sin autorización/aviso, deja procesos heredados activos o permite nuevo corte tras vuelta sin reensayar.
- **R37** (`web/src/lib/telemetria.test.ts::r37_sentry_solo_version_plantilla_y_codigo_sin_pii` y `api/tests/corte_ventana.rs::r37_acta_sin_secretos_ni_datos_personales`): falla si marcadores sintéticos de PII/credenciales aparecen en eventos de Sentry, errores, reportes o acta, o si algún archivo de respaldo o paquete (fuera de las copias sintéticas de prueba) entra en el árbol versionado.

## Piezas reutilizables y trampas

- Reusa `compose.ensayo.yml`, `scripts/ensayo-convivencia`, `scripts/prueba-convivencia`, `scripts/clerk-prueba-real`, `web/src/lib/auth/marco.tsx` (`MarcoDeSesion`) y `web/src/lib/api/fase.ts` (`useFase`).
- **Trampa (`17-C3`):** `useFase()` vive en `MarcoDeSesion` (`web/src/lib/auth/marco.tsx:32`), no en `MarcoApp`.
- **Qué espera datos externos:** fecha concreta de producción, nombres titular/suplente, dominio/DNS, proxy y bloqueo real en Hostinger, custodia externa cifrada y réplica síncrona WAL. En local todo corre con reloj, nombres, proxy y transporte Sentry simulados.

Informe: `progress/migracion-corte/informe-4.md`.
