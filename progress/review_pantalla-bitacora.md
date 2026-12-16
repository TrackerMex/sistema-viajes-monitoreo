# review: pantalla-bitacora

Fecha: 2026-12-16 16:45 CDMX
Versión revisada: `9a16718` (`git diff main...HEAD`)
Veredicto: **CAMBIOS** (rechazado)

Permisos, escape de HTML, medianoche y paginación están bien: los probé aparte y no encontré fugas.
`./init.sh` y Playwright pasan completos. Faltan cuatro correcciones, todas acotadas.

## Hallazgos que bloquean

### B1 · R14 y R4 · El filtro de fecha no usa el índice en la aplicación · gravedad media-alta

- **Dónde:** `api/src/db/eventos.rs:164-173` y `db/migrations/README.md:380`.
- **Qué pasa:** la consulta compara `instante >= $1::date`. Ese operador (`timestamptz_ge_date`) no es
  *leakproof*, así que bajo RLS PostgreSQL no puede usarlo como condición de índice. Cada consulta por
  fecha recorre todas las entradas. El README dice «0 filas descartadas, 0.032 ms», pero lo midió como
  dueño de la tabla, sin `tracker_app`. `informe-medicion.md` §2 sí usa el rol, pero no mide la fecha.
- **Cómo se reproduce:** la consulta de `pagina_global` con `SET LOCAL ROLE tracker_app`, un solo día
  (1,440 eventos), tras `VACUUM ANALYZE`:

| Eventos | Forma | Condición en el índice | Filas descartadas (conteo) | Tiempo |
|---|---|---|---|---|
| 100 000 | actual, `tracker_app` | no, queda como `Filter` | 98 560 | 66.5 ms |
| 100 000 | límites convertidos a `timestamptz`, `tracker_app` | sí | 0 | 2.6 ms |
| 1 000 000 | actual, `tracker_app` | no, queda como `Filter` | 998 560 | 318 ms |
| 1 000 000 | límites convertidos a `timestamptz`, `tracker_app` | sí | 0 | 1.4 ms |
| 1 000 000 | actual, dueño de la tabla (como el README) | sí | 0 | 1.0 ms |

- Por HTTP con 1 M de eventos, un día tarda 759 a 811 ms, más que sin filtros (177 a 190 ms ya en caché). Un día más
  un folio sin coincidencias tarda 3.2 a 5.5 s.
- **Para cerrar:** que la fecha entre como condición de índice bajo `tracker_app`, con una prueba que
  falle si deja de hacerlo, y que el README mida con ese rol. La migración `0013` no tiene que cambiar.

### B2 · R8 · Eventos reales se muestran como JSON crudo · gravedad media

- **Dónde:** `web/src/lib/dominio/bitacora.ts:98` (`JSON.stringify(valor)`) y `:119` (`cambiosDeEvento`).
- **Qué pasa:** R8 pide un resumen legible y `design.md` descarta el JSON crudo. Las pruebas solo usan
  objetos planos, pero la aplicación guarda objetos y listas dentro de `despues`.
- **Cómo se reproduce:** creé una solicitud real en una prueba y la leí con `GET /api/v2/bitacora`. Su
  `despues` trae `cambios`, `despachos` y `tramo_id`. Con esas formas la pantalla escribe:

| Evento | Texto en «Cambios» | Origen del dato |
|---|---|---|
| Solicitud creada | `Cambios: — → {"cita_carga":"2026-12-11T09:10:00-06:00",…}`, `Despachos: — → [12,98]`, `Tramo id: — → 12` | `0011_solicitudes.sql:106` (evento real) |
| Reapertura de viaje | `Id: — → 101`, `Tramos: — → [30,31]` | `api/src/casos/monitoreo.rs:300` (forma tomada del código) |
| Estado del viaje | `Id: — → 101` | `api/src/casos/monitoreo.rs:255` (forma tomada del código) |
| Clientes asignados (feature 14) | `Clientes: [1] → [1,2]` | `0012_administracion.sql` de la 14 |

- **Para cerrar:** los campos de `cambios` en líneas legibles con su hora de Ciudad de México, sin ids
  internos ni corchetes, y pruebas con las formas que guarda la API. `BitacoraViaje` usa la misma función.

### B3 · R12 y R10 · Tras un error inicial se desmontan los filtros y se pierde lo que se escribe · gravedad media

- **Dónde:** `web/src/lib/ui/BitacoraGeneral.tsx:120`.
- **Qué pasa:** si la primera consulta falla no hay datos previos. Al cambiar un filtro la consulta nueva
  queda pendiente, y la pantalla cambia toda la barra por el esqueleto. `informe-web.md` afirma que la
  barra sigue montada también en error; en este caso no es cierto.
- **Cómo se reproduce:** `/bitacora?tipo=gps` con un 500 en la primera consulta y 400 ms de espera en la
  siguiente. Escribir `TN`, esperar 450 ms y seguir con `-48291`. El campo termina en `TN` y el foco en
  `BODY`. Pasa igual a 1440 y 390 px (sondeo P2 de `sondeos.spec.ts`).
- **Para cerrar:** el esqueleto completo solo en la primera carga, con una prueba de este recorrido.

### B4 · R13 (C4) · Ninguna prueba falla si el texto largo deja de partirse · gravedad media-baja

- **Dónde:** `web/src/routes/_monitoreo/-bitacora.test.tsx:209` y `web/e2e/bitacora.spec.ts`.
- **Qué pasa:** la prueba «R8 y R13 … parte textos largos» solo comprueba el escape, y el e2e usa textos cortos.
- **Cómo se reproduce:** quité todos los `wrap-anywhere` de `BitacoraGeneral.tsx`: 601 de 601 en Vitest y 16
  de 16 en Playwright. El comportamiento actual sí es correcto; con 400 caracteres la página no se desborda.
- **Para cerrar:** un caso con texto largo sin espacios que falle al quitar el salto de línea.

## Hallazgos que no bloquean

| # | Dónde | Qué pasa | Gravedad |
|---|---|---|---|
| N1 | `api/tests/bitacora_global.rs::r4_facetas_acotadas_y_ultimo_nombre_por_actor` | Con la migración `0012` de la 14 la prueba falla: usa `entidad='cliente'` con acciones `tipo_N` y viola `ck_bitacora_eventos_administracion`. Lo comprobé uniendo las dos en una copia (12 pasan, 1 falla). **Hay que ajustarla antes de integrar después de la 14.** | media al integrar |
| N2 | `web/src/routes/_monitoreo/bitacora.tsx:123,130` | Todo navega con `replace`, también los selectores y la paginación. Desde la página 2 con un filtro, «Atrás» sale a `/inicio`. Despacho, Viajes e Incidencias sí dejan entradas y solo usan `replace` al escribir texto. La spec pide sincronizar la URL, no el historial. Conviene corregirlo en la misma vuelta. | media-baja |
| N3 | `web/src/lib/ui/BitacoraGeneral.tsx:102-105,194` | Una pausa de más de 300 ms después de un espacio lo borra del campo: «TN 48» queda «TN48» y busca otra cosa. | media-baja |
| N4 | `web/src/lib/ui/BitacoraGeneral.tsx:132,420` | Con más de 500 000 eventos dice «Página 10000 de 20000» y «Página siguiente» regresa a la 1, porque el máximo es 10 000. | baja |
| N5 | `web/src/lib/ui/BitacoraGeneral.tsx:345` | Un folio largo sin espacios no se parte y ensancha la tabla. El desplazamiento sigue siendo interno. R13 no nombra el folio. | baja |
| N6 | `web/src/lib/auth/marco-incidencias.test.tsx`, «R32: monitorista ve 99+…» | Falló una vez en seis corridas completas de Vitest (una en el worktree y cinco en la copia), con una mutación ajena puesta. No guardé el mensaje. El archivo no es de esta feature. | baja, intermitente |

## Lo que comprobé y está bien

- **Permisos.** Cinco usuarios cliente, con y sin segundo factor, y los dos roles de monitoreo sin segundo factor, con siete
  consultas (facetas, conteo, filtros y página 2): siempre 403, o 400 si el parámetro es inválido, sin
  datos ni totales. Sin sesión, 401. En la web, un cliente en `/bitacora` ve el aviso y no sale ninguna petición.
- **Orden 400 antes que 403.** Un cliente con parámetros inválidos recibe 400, igual que en `/viajes` y en `docs/api-v2.md`.
- **Medianoche.** Bordes de un microsegundo el 2026-12-16, y un día de 23 horas (2022-04-03): correctos.
- **Mismo instante.** 23 eventos iguales en páginas de 4: sin repetir ni omitir.
- **Textos.** HTML hostil en folio, cliente, acción, usuario, regla, motivo, claves y valores: se ve literal, sin
  nodos creados ni código ejecutado. La 14 impide guardar claves de correo o contraseña en eventos administrativos.
- **Costo.** Los límites de 500 y 10 000 se aplican. Con 1 M de eventos lo peor fue un folio sin coincidencias, de
  5.7 a 9.3 s, con otra carga en el equipo. El rol de producción corta a los 15 s
  (`db/produccion/rol-api.sql:69`). Probé un corte de 150 ms: responde 500 `error_interno` sin detalles y la
  conexión sigue sirviendo.
- **Migración `0013`.** Solo crea cinco índices. Cliente, usuario y acción comparan con operadores *leakproof*.
- **`parametros.rs`.** `q` y `monitorista` conservan su máximo de 100 y su mensaje.
- **`BuscadorViajes` y `MenuCuenta`.** Conservan su nombre accesible; quitarlo rompe 2 y 9 pruebas.
- **Pantalla.** Error con datos previos conserva filtros y URL. Vacíos, rango invertido y 390 px, correctos.
- **Mutaciones.** 14 de 14 en la API y 18 de 20 en la web ponen pruebas en rojo. Las dos que no son de R13;
  una de ellas (`truncate`) sí la detecta `texto-largo.test.tsx`, la otra es B4.

## Checklist

**C2 — Estado.** [x] Una sola feature `in_progress`. [x] `progress/current.md` describe la sesión.

**C3 — Arquitectura.** [x] La ruta no tiene SQL, el caso decide el acceso y `db/` consulta, como en las demás lecturas.

**C4 — TDD.** [x] Cada R tiene una prueba que lo nombra. [ ] La de R13 no lo comprueba (B4).
El historial son dos commits del mismo minuto, uno de API y otro de web: no acredita el orden
prueba-código. Lo contrasté con las mutaciones.

**C5 — Trazabilidad.** [x] Sin filas pendientes, y los commits existen con el formato. [ ] La fila de R13 cita pruebas que no lo cubren.

**C6 — Spec.** [x] `approved`, casilla con fecha y enmienda de `sin_permiso` aprobada.

**C7 — Código huérfano.** [x] `BitacoraViaje` perdió sus copias de las funciones movidas a `dominio/bitacora.ts`.

**C8 — Seguridad.** [x] Auditoría limpia. [x] Sin secretos en el diff. [x] Entradas validadas, con rechazo
probado y anotadas en `docs/security.md`. [x] Acceso denegado probado. [x] Ningún control desactivado.

**C9 — Stack.** N/A: no cambia dependencias. `stack-check` sin avisos.

**C10 — Formato.** [x] `scripts/format --check` de los archivos de la feature: al día. [x] SQL revisado a mano.

**C11 — Producto y diseño.** [x] Solo tokens; sin colores ni valores sueltos. [x] Capturas a 1440 y 390 coherentes
con `11-bitacora.webp` y con la tabla que pide R8. [x] Contraste, foco, 44 × 44 y axe en Playwright.
[ ] Textos: JSON e «Id» en la interfaz (B2). [ ] Estado de error (B3).

## Ejecución

| Comando | Resultado |
|---|---|
| `./init.sh` completo en el worktree, `DATABASE_URL` de `tracker_dev_24`, `CARGO_BUILD_JOBS=4` | código **0**. Rust 499 pasan, 0 fallan, 6 ignoradas. Web 601 de 601 en 71 archivos |
| `E2E_PUERTO=4174 pnpm --dir web test:e2e` | código **0**, 224 pasan (5.3 min) |
| `bash scripts/audit-deps`, `stack-check`, `format --check` | sin hallazgos |

El e2e y las mutaciones corrieron en una copia de `9a16718`, porque Playwright reescribe las capturas
versionadas. La copia, sus bases y su compilación ya se borraron. `misViajes.test.tsx` no falló.

```
✅ Build exitoso (3 s)
 Test Files  71 passed (71)
      Tests  601 passed (601)
✅ Tests pasados (227 s)
✅ Lint sin errores
✅ Código con formato
✅ Typecheck sin errores
✅ Sin vulnerabilidades sobre el umbral (o solo riesgos aceptados y vigentes)
✅ Todo verde. Listo para trabajar.
EXIT=0
```

Avisos de `init.sh`: grafo desactualizado (414 archivos) y sin variables de entorno requeridas.

## Lo que no pude comprobar

- Clerk real, el rol `tracker_api` de producción y el volumen real de eventos. Usé tokens de prueba y datos sintéticos.
- Un lector de pantalla real. Revisé nombres accesibles y axe.
- Los tiempos del README: la base de esa medición ya no existe. Los míos tienen carga de otras features.
- `progress/impl_pantalla-bitacora.md` tiene un cambio sin commit y hay encargos sin versionar. No los toqué.

Registros: `/tmp/claude-1000/s/128621444770/scratchpad/rev24/` (`init.log`, `e2e.log`, `rev24.log`, `rev24b.log`,
`mut-web.log`, `int14.log`, `sondeos.spec.ts`).
