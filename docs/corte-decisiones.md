# Decisiones del corte — Google Sheets, Make y retiros por endpoint

> Feature 17 · [[stack]] §6 · [[product]] · [[api-legacy]] · `specs/migracion-corte/`.
> Decisiones tomadas por el leader el **2026-12-17** con la delegación general del
> humano del 2026-12-16 (AGENTS.md §3): se escoge la opción recomendada en cada caso
> y se motiva. Reemplazan el «por decidir» de `docs/stack.md`; la ejecución en
> producción de estas decisiones queda en la checklist del final.

## Google Sheets: se retira por completo (R6)

**Decisión: retirar.** Sin exportación automática, sin actualización de fecha por
Apps Script y sin descarga pública. El sustituto de la importación es el **XLSX
local que sube un admin** en la app nueva (16: inspección, vista previa y
confirmación con plantillas); la fecha programada se corrige en la app nueva con
el rol que corresponde (13/15), nunca desde una hoja.

Motivos:

- La actualización de fecha de 9 (`actualizar_fecha_sheets.php`) es una **vía de
  escritura sin la sesión ni el rol de la app**: acepta un cambio de fecha ligado
  a 41 sin pasar por la regla de oro (quién captura lo programado, quién registra
  lo real) ni por el evento de bitácora. Mantenerla en el corte reintroduce el
  problema que el corte existe para cerrar.
- `sheet_descargar` (28) es una **descarga pública sin sesión** de la plantilla de
  importación. Su efecto (conseguir el formato) lo cubre el XLSX local de admin
  con sesión, rol y bitácora; la descarga pública no tiene consumidor legítimo
  que la necesite anónima.
- El aviso fijo **410** de `sheets.php` (55) ya comunicaba el retiro en el
  Planificador; con el corte ese aviso deja de tener destino porque la app vieja
  queda cerrada, no porque se reactive nada.
- Las herramientas históricas (exportación automática a Sheets, pestañas de
  migración de 2 y de convivencia de 11) ya tienen su ventana por fecha en la 11
  (R19) y la actualización por `updated_at` con borrado físico de la 2 (R20): al
  congelar, la **carga final es completa** y ninguna depende de Sheets. Ensayar
  la auto-recarga ante un borrado físico excepcional no reactiva la herramienta.

Evidencia exigida antes de T (checklist): última ejecución registrada y cese en
proveedor (Apps Script) y servidor, cero llamadas desde pestañas antiguas, y una
importación XLSX local de admin probada en el ensayo. Una dependencia sin cubrir
bloquea el corte (R6).

## Make: se retira el envío desde el navegador y se revoca el receptor (R7)

**Decisión: retirar.** El aviso de incidencia que la página de Bitácora mandaba a
Make antes de guardar desaparece con la app vieja. Se revoca el receptor expuesto
y se detiene el escenario; **nunca se reactiva el receptor anterior**, ni siquiera
para «volver».

Motivos:

- El envío salía del navegador, **antes de guardar** y sin endpoint PHP: no hay
  registro de qué llegó, duplicar un reintento puede avisar dos veces y un aviso
  entregado no se puede «desenviar» al volver. Es el patrón exacto que la
  reversa prohíbe repetir (R33: ningún efecto externo se vuelve a enviar).
- El receptor estaba expuesto: quien tenga la URL puede recibir (y los navegadores
  con HTML viejo, seguir intentando). Revocarlo es parte del cierre de R15.
- No se encontró en el inventario un **destinatario operativo indispensable** sin
  sustituto: las notificaciones de planificación (12) y los avisos al operador
  (23) viven dentro de la app nueva con sesión y registro; no sustituyen a Make
  porque no son el mismo aviso, y no se fingen como sustitutos.

Si en la revisión previa a T aparece un destinatario indispensable sin cobertura,
**el corte se frena** hasta tener una integración autenticada de servidor, posterior
al commit, con datos mínimos, control de duplicados y contingencia probada en
aislamiento (R7). Esa integración no se construye dentro de la 17.

## Retiros por endpoint (R2)

El inventario vigente (`docs/api-legacy.md`: 84 ids, 45 de Bitácora y 39 del
Planificador) quedó cotejado en la preparación de la 17: **78 con equivalente en
main y 6 sin equivalente**. De los 78, quince conservan una «forma antigua» que se
retira aunque exista sustituto. Cada fila se aprueba **individualmente** aquí,
con fecha y evidencia; ninguna se cierra por aceptación general (design §1).

| Id legacy | Decisión | Motivo y sustituto verificado |
|---|---|---|
| 9 `POST bitacora:src/api/actualizar_fecha_sheets.php` | **Retiro sin sustituto** | Escritura sin sesión ni rol (ver Sheets arriba). La fecha se corrige en la app nueva por rol (13/15). |
| 28 `POST bitacora:…importar_viajes.php?action=sheet_descargar` | **Retiro sin sustituto** | Descarga pública sin sesión. Sustituto: XLSX local de admin (16). |
| 39 `POST bitacora:src/origen_destino/actualizar_origen_destino.php` | Retiro de la forma antigua | Ajuste directo por monitoreo sin pasar por tramo. Sustituto: `PATCH /api/v2/origen-destino/{id}` (13) y la lectura `GET /origen-destino` (5). |
| 41 `POST bitacora:src/seguimiento/actualizar_fecha_programada.php` | Retiro de la forma antigua | Cambio directo de fecha en seguimiento, ligado a 9. Sustituto: solicitud de edición / corrección programada por rol (13/15). |
| 42 `POST bitacora:src/seguimiento/guardar_seguimiento.php` | Retiro del guardado en bloque | Un solo POST escribía todo el seguimiento. Sustituto: guardado por tramo `PATCH /api/v2/viajes/{id}/tramos/{tramo_id}/seguimiento` (13) y consulta histórica `GET /seguimiento` (5). |
| 47 `GET planificador:…planificador.php?action=read&tipo=clientes` | Retiro de la forma antigua | Lista de clientes asignados por hoja. Sustituto: `GET /api/v2/auth/yo` (clientes del usuario, 4) y `GET /api/v2/admin/clientes` (14). |
| 48 `GET planificador:…planificador.php?action=read&tipo=usuarios` | **Retiro sin sustituto** | Hoja de usuarios posicional de Sheets. La gestión de usuarios es solo admin en la app nueva (14), con rol en el servidor; ningún frontend la llama. |
| 50 `GET planificador:…planificador.php?action=read&tipo=logistica` | Retiro de la forma antigua | Vista de logística por hoja. Sustituto: `GET /api/v2/viajes` y `GET /api/v2/despachos` (5). |
| 51 `POST planificador:…planificador.php?action=write#tipo=usuarios` | **Retiro sin sustituto** | Escalada de privilegios: el rol salía del cuerpo. Sustituto: administración solo admin (14) con rol efectivo en PostgreSQL y Clerk para credenciales. |
| 52 `POST planificador:…planificador.php?action=write#tipo=logistica` | Retiro de la forma antigua | Despachos desde el alta de viaje. Sustituto: `POST /api/v2/viajes` con tramos y despacho (15), validando por lote. |
| 55 `GET planificador:src/api/sheets.php` | **Retiro sin sustituto** | Aviso fijo 410 de Sheets; ningún frontend la llama. Con el corte la app vieja queda cerrada. |
| 56 `GET planificador:src/api/test.php?action=read` | **Retiro sin sustituto** | Diagnóstico público de configuración. Sustituto: `GET /api/v2/salud` (1) sin exponer configuración. |
| 57 `GET planificador:src/api/test.php?action=write` | **Retiro sin sustituto** | Diagnóstico público sin escritura real: superficie de ataque sin función. Se retira sin sustituto. |
| 69 `POST planificador:src/api/viajes.php?action=duplicar` | Retiro de la forma antigua | Duplicar desde Mis viajes saltándose validaciones. Sustituto: crear desde Mis viajes con la validación de alta (15, R61); lo duplicado se valida como cualquier alta. |
| 71 `PUT planificador:src/api/viajes.php?action=actualizar` | Retiro de la forma antigua | Actualización genérica de viaje (sin llamada del frontend, pero con obligación viva). Sustituto: `PATCH /api/v2/viajes/{id}` (15) para lo programado y 13 para estado/notas. |

Aprobación: **leader, 2026-12-17**, por la delegación general del humano del
2026-12-16, una por fila, con la evidencia de la columna de sustitutos en las
features indicadas (todas `done` en `feature_list.json` al cotejar). Cerrar el
acceso PHP a una lectura con equivalente verificado se registra como portado
(ids 39/41/42 en su lectura, 47, 50 y las lecturas de la 5); apagar la entrada
antigua no equivale a retirar su función.

## Checklist de producción (solo el humano y los responsables externos)

Nada de esto se ejecuta desde el repo ni lo sustituye el ensayo local:

- [ ] Dominio de la app y DNS; acceso de solo lectura a la MariaDB de Hostinger
      con IP de Dokploy restringida y TLS con identidad verificada.
- [ ] Fecha concreta de ventana: segundo domingo tras el ensayo aprobado, 02:00
      CDMX, con baja actividad y cobertura confirmadas; titular y suplente de
      operación con conformidad técnica y de despliegue; canales de aviso.
- [ ] Avisos a monitoreo y clientes a T−48 h, al inicio, ante demora o vuelta y
      al reanudar, con el texto de P3; pendientes del turno cotejados una
      sola vez por folio/cliente/unidad/tramo.
- [ ] Instancia de Clerk de producción, `CLERK_SECRET_KEY` del proceso de
      operador tras retirar `refresco`, y ensayo del trámite real (invitar,
      vincular, reconciliar, cambio de correo) contra esa instancia (R12).
- [ ] Cuentas de prueba autorizadas por perfil para la apertura (R26).
- [ ] Congelación externa de ambos PHP: entradas, tareas y servicios externos
      cerrados; permisos de mutación y DDL retirados; consulta PHP solo para
      personal interno autorizado con fecha de congelación visible; cero
      escritores externos comprobados también fuera del repo.
- [ ] Revocación real del receptor de Make y cese de Apps Script/Sheets en
      proveedor y servidor, con evidencia de cero llamadas (R6/R7).
- [ ] Custodia: respaldos cifrados fuera del dominio de fallo primario con
      acceso restringido y auditado; réplica síncrona con WAL persistido como
      garantía de durabilidad durante la ventana (sin ella no se anuncia).
- [ ] Restauración comprobada de ambos respaldos en aislamiento (R12) y
      revisión de excepciones de datos por el responsable de operación y el
      dueño de datos (R5), repetida al congelar.
- [ ] Firmas de la ventana: seguir a más tardar en T+30, abrir a más tardar en
      T+40 y confirmar continuidad al cumplirse A+60; silencio = pausa; cualquier
      integrante puede frenar (R8/R24/R27/R28).
- [ ] Acta real sin secretos ni datos de viaje (R37); los respaldos y paquetes
      de producción no se versionan.
