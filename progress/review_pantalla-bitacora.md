# review: pantalla-bitacora

Fecha: 2026-12-16 21:20 CDMX (quinta revisión)
Versión revisada: `b299555` (arreglo `14d9f5f`)
Veredicto: **APROBADO**

B6 está corregido, las tres vistas que ahora comparten el texto se ven igual que antes y `./init.sh` pasa completo. No quedan
bloqueos.

# Quinta revisión

## Lo que pidió esta vuelta

| Punto | Resultado | Cómo lo comprobé |
|---|---|---|
| B6 | corregido | Los 42 eventos que guardó la API dicen «Estado: Abierta → En seguimiento» y «Estado: — → Abierta» en las dos bitácoras. No aparecen JSON, códigos ni `— → —` |
| Pruebas nuevas | fallan cuando deben | Quitar `abierta`, `en_seguimiento` o `resuelta`, o que la bitácora no las use, pone en rojo las dos de estado. Quitar «Viaje» o «Seguimiento» pone en rojo la de `origen`. Son 7 roturas de 7 |
| Estados de la base | completos | Los 12 valores de `db/migrations/` tienen etiqueta |
| `ColaIncidencias` | igual que antes | Mismo HTML que en `6b3b396` con los tres estados y los cinco filtros |
| `IncidenciasDeViaje` | igual que antes | Mismo HTML con los tres estados |
| `ResumenMisViajes` | igual que antes | Mismo HTML con los tres estados, con uno desconocido y sin estado; en estos dos casos sigue sin mostrar texto |
| Trazabilidad | correcta | Existen las 70 pruebas citadas. Los siete hashes están en la rama y sus asuntos coinciden. No hay filas pendientes |

## Hallazgo menor, no bloquea

| # | Dónde | Qué pasa | Gravedad |
|---|---|---|---|
| M13 | `web/src/lib/dominio/bitacora.test.ts`, `estados.ts` | La lista de 12 estados de la prueba está escrita a mano. Si una migración agrega un estado, la prueba sigue verde y la bitácora muestra el código. Conviene recordarlo al agregar estados, o volver a `textoLegible` como respaldo solo para `estado`. | baja |

M8, M9 y M10 de la tercera revisión siguen aceptados para después (`progress/impl_pantalla-bitacora.md`).

## Checklist de la quinta revisión

C2 [x]. C3 [x]. C4 [x]. C5 [x]. C6 [x]. C7 [x]. C8 [x] auditoría limpia; sin entradas nuevas. C9 N/A, sin cambios de
dependencias. C10 [x]. C11 [x].

## Ejecución sobre `b299555`

| Comando | Resultado |
|---|---|
| `./init.sh` completo en el worktree, PostgreSQL de 5434, `CARGO_BUILD_JOBS=4` | código **0**. Rust 591 pasan, 0 fallan, 6 ignoradas. Web 697 de 697 en 79 archivos |
| Playwright con `E2E_PUERTO=4174`, en una copia: `bitacora`, `cola-monitoreo`, `elegir-incidencia`, `detalle-viaje` y `mis-viajes` | código **0**, 84 pasan (2.8 min) |

Nada falló por tiempo. No corrí Playwright completo en esta vuelta; pasó entero sobre `6b3b396`.

## Lo que no comprobé

- Reutilicé los eventos de la tercera revisión, porque `api/` y `db/` no cambian. La bitácora del viaje la comprobé con su componente.
- Siguen sin comprobar Clerk real, el rol de producción y un lector de pantalla.

Borré la copia. No modifiqué código, specs ni pruebas. Registros en `/tmp/claude-1000/s/128621444770/scratchpad/rev24e/`.

---

# Cuarta revisión

Fecha: 2026-12-16 21:10 CDMX
Versión revisada: `6b3b396` (arreglo `1f814e5`)
Veredicto: **CAMBIOS** (rechazado)

B5, M7, M11, M12 y los R-id están corregidos. Queda **un** bloqueo pequeño, causado por este arreglo: los estados de
incidencia salen como código («Estado: abierta → en_seguimiento»). Faltan tres etiquetas y una prueba.

## Bloqueo

### B6 · R8 · El estado de una incidencia sale como código interno · gravedad media · regresión

No es el B6 de la revisión de la 12.

- **Dónde:** `web/src/lib/dominio/bitacora.ts:224` y la tabla de la línea 87. Afecta a `/bitacora` y a la bitácora del viaje.
- **Qué pasa:** antes, un estado sin etiqueta pasaba por `textoLegible`. Ahora sale literal, y la tabla no tiene los tres
  estados de incidencia: `abierta`, `en_seguimiento` y `resuelta`. Los otros nueve estados de la base sí están.
- **Cómo se reproduce:** `PUT /api/v2/incidencias/viaje/3/estado` con `{"estado":"en_seguimiento"}`.

  | Evento real | En `c40708b` | En `6b3b396` |
  |---|---|---|
  | Estado de incidencia | `Estado: Abierta → En seguimiento` | `Estado: abierta → en_seguimiento` |
  | Incidencia registrada | `Estado: — → Abierta` | `Estado: — → abierta` |

- **Ninguna prueba lo detecta:** las 694 de la web pasan así.
- **Para cerrar:** agregar las tres etiquetas a `ETIQUETAS_DE_VALOR_ESTADO` y una prueba con los tres estados. Lo probé en la
  copia: los eventos reales se leen bien y las pruebas de la Bitácora siguen verdes. `estado` nunca lo escribe una persona, así que
  volver a `textoLegible` como respaldo tampoco oculta nada.

## Lo que pidió esta vuelta

| Punto | Resultado | Cómo lo comprobé |
|---|---|---|
| B5 texto literal | corregido | Con los eventos que guardó la API se leen «[URGENTE] Llanta trasera, se avisó al cliente», «[1] Primera llamada», «{Otro}» y «[URGENTE] Avisar al llegar» en las dos bitácoras. «[Norte] SA» y «[1,2]», con las pruebas nuevas |
| GPS heredado | corregido | «[Patio] Carr. 57» se lee completo. El GPS capturado sigue saliendo por conceptos |
| `origen` | corregido | «PATIO_NORTE» queda como se escribió |
| Efecto contrario | **falla en `estado`** (B6) | En 42 eventos reales no aparecen JSON, `— → —` ni otros códigos |
| M7 | corregido | Ya no sale «Tramo activado: — → 13» |
| M12 | corregido | «Severidad: — → Alta» y «Lugar de carga». La primera captura sobre un GPS heredado sigue diciendo «Validación actualizada», sin los conceptos; no bloquea |
| M11 | corregido | Su prueba falla con `fuePropia = false` y también sin marcar en `actualizar` |
| R-id | corregido | Todas lo nombran en el título, salvo cuatro que lo llevan en el grupo (`R7 y R10: …`, `R8: …`) |
| Trazabilidad | correcta | Existen las 67 pruebas citadas, con los títulos nuevos. Los seis hashes están en la rama y sus asuntos coinciden. No hay filas pendientes |
| M8, M9 y M10 | aceptados para después | Anotados en `impl_pantalla-bitacora.md` |

**Menor:** quitar las etiquetas «Viaje» y «Seguimiento» de `origen` no rompe ninguna prueba.

## Checklist de la cuarta revisión

C2 [x]. C3 [x]. C4 [ ] falta la prueba de B6. C5 [x]. C6 [x]. C7 [x]. C8 [x] auditoría limpia; sin entradas nuevas.
C9 N/A. C10 [x]. C11 [ ] código interno en la interfaz (B6).

## Ejecución sobre `6b3b396`

| Comando | Resultado |
|---|---|
| `./init.sh` completo en el worktree, PostgreSQL de 5434, `CARGO_BUILD_JOBS=4` | código **0**. Rust 591 pasan, 0 fallan, 6 ignoradas. Web 694 de 694 en 79 archivos |
| `web/e2e/bitacora.spec.ts` con `E2E_PUERTO=4174`, en una copia | código **0**, 24 pasan |
| Playwright completo, en la copia | código **0**, 264 pasan (4.6 min) |
| Quitar cada arreglo, en la copia | Vitest 8 de 8 en rojo |

Corrí Playwright completo porque `bitacora.ts` también lo usa el detalle del viaje (`BitacoraViaje.tsx:152`).

Los eventos reales son las respuestas de la API que guardé en la tercera revisión. No los volví a generar, porque `api/` y `db/` no
cambian desde `c40708b`. La bitácora del viaje la comprobé con su componente, no con la página completa.

Borré la copia. No modifiqué código, specs ni pruebas. Registros en `/tmp/claude-1000/s/128621444770/scratchpad/rev24d/`.

---

# Tercera revisión

Fecha: 2026-12-16 20:10 CDMX
Versión revisada: `c40708b` (diff `3b35cf8..c40708b`)
Veredicto: **CAMBIOS** (rechazado)

El GPS ya se lee en palabras (B2) y M1 a M6 y N5 están corregidos. Queda **un** bloqueo nuevo, causado por la
corrección de B2: la bitácora oculta texto escrito por personas cuando empieza con `[` o `{` (B5). Se arregla
quitando un bloque de nueve líneas. `./init.sh` y Playwright pasan completos.

## Bloqueo

### B5 · R8 · Un texto que empieza con «[» o «{» sale como «Formato no reconocido» · gravedad media · regresión

- **Dónde:** `web/src/lib/dominio/bitacora.ts:162-170` (`textoValor`). Afecta a `/bitacora` y a la bitácora del viaje
  (`BitacoraViaje.tsx:152`).
- **Qué pasa:** la función intenta leer como JSON cualquier texto que empiece así, sin mirar de qué campo viene. Si no es
  JSON, lo sustituye. R8 pide mostrar el texto literalmente. El dato sigue en la base, pero la pantalla no lo enseña.
- **Cómo se reproduce:** por la API real, `POST /api/v2/viajes/5/tramos/12/incidencias` con
  `"notas":"[URGENTE] Llanta trasera, se avisó al cliente"`. Lo mismo pasa con `instrucciones` de una solicitud de edición.

  | Texto guardado | En `3b35cf8` | En `c40708b` |
  |---|---|---|
  | `[URGENTE] Llanta trasera` (notas) | se lee completo | `Notas: — → Formato no reconocido` |
  | `[Norte] SA` → `[Norte] SA de CV` (nombre) | se lee completo | `Nombre: Formato no reconocido → Formato no reconocido` |
  | `[1,2]` (notas) | se lee completo | `Notas: — → 2` |

- **Mismo origen, línea 228:** `origen` pasa por `textoLegible`, y en una solicitud `origen` es un lugar que escribe el
  cliente. `PATIO_NORTE` sale como «PATIO NORTE».
- **Para cerrar:** quitar ese bloque de `textoValor`. `gps_estado` ya se atiende antes, en `lineasDeGps`, así que el bloque
  sobra. Lo probé en la copia: las 56 pruebas de bitácora siguen verdes, los eventos reales no vuelven a mostrar JSON y las
  notas se leen. En `origen`, etiquetar solo los códigos conocidos y dejar lo demás como está escrito. Hace falta una
  prueba con una nota que empiece con `[`.
- **Decidir a la vez:** un GPS heredado como «[Patio] Carr. 57» también se oculta (línea 244).

## Para aprobar, por regla del reviewer

Las pruebas nuevas `M1: …` (dos), `M2: …`, `M4 y N5: …`, `M5: …` y la de Playwright `M1 y M6: …` no nombran su requisito, ni
en el título ni en su grupo. Hay que agregar R7, R8, R10 o R13 según toque. Otras de vueltas anteriores tienen la misma falta
(`N2: …`, `N3: …`) y no lo señalé entonces; conviene corregirlas juntas y actualizar la trazabilidad con los títulos nuevos.

## Estado de los hallazgos anteriores

| Hallazgo | Estado | Cómo lo comprobé |
|---|---|---|
| B2 GPS legible | cerrado | Cuatro capturas con `PUT …/gps` real: «Paro de motor: Pendiente → Validado». Ningún evento real muestra JSON, guiones bajos de códigos ni `— → —` |
| M1 Folio antes de 300 ms | corregido | «Atrás», «Atrás» dos veces, enlace «Bitácora» y limpiar con navegación en curso: con `3b35cf8` fallan, con `c40708b` no |
| M2 cuenta afectada | corregido | Ver `entidad_nombre` |
| M3 códigos internos | corregido | Roles, origen de la decisión y «Salida de patio real» en palabras |
| M4 y N5 pruebas | corregido | Quitar cada arreglo pone en rojo su prueba: 8 de 8 |
| M5 espera tras un error | corregido | Quitar el esqueleto pone en rojo su prueba |
| M6 «Administrador» partido | corregido | Con 34 eventos reales y nombres de prueba cabe en una línea a 1440, 1280, 1024 y 768 px. Sin el arreglo se parte a 1024 y 768 px |

## `entidad_nombre`

- **Correo:** ninguno de los nueve correos de la base sale en la respuesta. Cambiar `u.nombre` por `u.email` pone en rojo la prueba.
- **Cuenta borrada:** la clave no llega. **Cuenta sin nombre:** llega `""`. En los dos casos la pantalla solo muestra la acción.
- **Identificadores repetidos:** 13 eventos de viaje, tramo u otra entidad comparten número con una cuenta y ninguno toma su nombre.
- **Clientes:** editor, lector y una cuenta cliente creada con la 14 reciben 403.
- **Plan con 100 000 eventos, como `tracker_app`:** los dos límites de la fecha siguen en `Index Cond`. El `JOIN` se aplica
  solo a los 50 eventos de la página. La consulta completa tarda 4.0 ms y un día por HTTP, entre 22 y 42 ms con la máquina cargada.

## Hallazgos que no bloquean

| # | Dónde | Qué pasa | Gravedad |
|---|---|---|---|
| M7 | `api/src/casos/monitoreo.rs:221`, `bitacora.ts` (`esIdInterno`) | Al completar un tramo se lee «Tramo activado: — → 13». El 13 es el id interno, no el número de tramo, y confunde. Pasa cada vez que se completa un tramo y otro se activa. La activación ya tiene su propio evento. Conviene ocultarlo en esta vuelta. | media-baja |
| M8 | `BitacoraGeneral.tsx:168` | **Ya pasaba en `3b35cf8`.** Los filtros nuevos parten de la URL que ya cargó, no de la última pedida. Con una navegación en curso se pierde el cambio anterior. Con 900 ms de espera, igual en las dos versiones: «Limpiar» y luego Tipo deja `?folio=TN&tipo=gps` con Folio vacío; Folio y luego Tipo deja «TN» escrito sin filtrar; Tipo y luego Folio pierde Tipo. Solo ocurre con la sesión en caché vencida (5 min) y una respuesta lenta. | media-baja |
| M9 | `BitacoraGeneral.tsx:110-128` | **Ya pasaba en `3b35cf8`.** «Atrás» con la navegación de Folio en curso deja «AB» en el campo y la URL sin folio: la marca de navegación propia se gasta en el «Atrás». Misma condición que M8. | baja |
| M10 | `BitacoraGeneral.tsx:461` | **Nuevo.** Escribir en Folio y pulsar «Página siguiente» antes de 300 ms borra lo escrito. Antes se aplicaba el folio. | baja |
| M11 | pruebas | Ninguna prueba cubre que una navegación propia respete lo escrito: con `fuePropia = false`, o sin marcar en `actualizar`, escribir «TN» y elegir Tipo borra «TN», y Vitest y Playwright siguen verdes. La prueba de M6 en Playwright tampoco detecta que se quite el arreglo; a 1024 px y con varias filas sí se notaría. | media-baja |
| M12 | `bitacora.ts` | La primera captura sobre un GPS heredado dice «Carr. 45D km 120, Gto. → Validación actualizada», sin los conceptos. «Severidad: — → alta» va en minúscula y se lee «Lugar carga». | baja |

## M1: cómo intenté desfasarlo

- **Navegación rápida:** ningún desfase entre campo, URL y consulta.
- **Secuencias al azar:** 70 por ancho, con esperas de 200 a 900 ms. Terminan desfasadas 7 a 1440 px y 8 a 390 px. Con
  `3b35cf8` y la misma semilla son 6 a 1440 px. Todas incluyen una navegación lenta. Las que seguí paso a paso son M8 y M9.
- **Tecleo mientras carga otra navegación propia:** 28 combinaciones de red y ritmo. Nunca se pierde texto; en 3 se pierde Tipo (M8).
- **Navegación propia que no cambia la URL** («TN » sobre «TN») seguida de más texto y «Atrás»: coincide.
- **`StrictMode`:** todo lo anterior corrió con él, porque Playwright usa el servidor de desarrollo. No lo probé con el build de producción.

## B6 de la 12

`{ exact: true }` solo precisa la búsqueda. Las líneas que cambian conservan la misma acción y la misma comprobación, y no se quitó ninguna.

## Checklist de la tercera revisión

C2 [x]. C3 [x]. C4 [ ] pruebas sin R-id, y falta la de B5. C5 [x] existen las 61 pruebas citadas; los cinco hashes están en la
rama y sus asuntos coinciden; las filas con pruebas nuevas citan `9b8ba4e`; no hay filas pendientes. C6 [x]. C7 [x]. C8 [x] auditoría limpia, sin correos y con 403 para clientes.
C9 N/A. C10 [x]. C11 [ ] texto oculto (B5).

## Ejecución sobre `c40708b`

| Comando | Resultado |
|---|---|
| `./init.sh` completo en el worktree, PostgreSQL de 5434, `CARGO_BUILD_JOBS=4` | código **0**. Rust 591 pasan, 0 fallan, 6 ignoradas. Web 689 de 689 en 79 archivos |
| `E2E_PUERTO=4174 pnpm --dir web test:e2e`, en una copia | código **0**, 264 pasan (9.5 min) |
| Romper los arreglos, en la copia | API 3 de 3 en rojo. Vitest 22 de 34. Playwright 5 de 13 |

Nada de lo anterior falló por tiempo. Una corrida de mi sondeo al azar a 390 px sí agotó el suyo, porque esperaba un botón que ya
no estaba; corregí el sondeo y la repetición terminó. Las cifras del informe (689, 16 y 24) son correctas.

## Lo que no pude comprobar en esta vuelta

- Los eventos del operador (`clerk`, `accesos`) salen de `registrar_evento`, no de los comandos completos.
- El enlace «Bitácora» antes de 300 ms solo lo probé a 1440 px; a 390 px no está a la vista.
- Usé datos sintéticos. Siguen sin comprobar Clerk real, el rol de producción y un lector de pantalla.

Borré las copias y su compilación. No modifiqué código, specs ni pruebas. Registros en
`/tmp/claude-1000/s/128621444770/scratchpad/rev24c/`: `init.log`, `e2e.log`, `formas.txt`, `rev24c.log`, `sondeos.log`,
`sondeos-viejo.log`, `final3.log`, `mutw3.log`, `mutw4.log`, `mute3.log`, `mutr3.log`, `rev24c.rs` y `rev24c.spec.ts`.

---

# Segunda revisión

Fecha: 2026-12-16 18:35 CDMX
Versión revisada: `657c31b`, unida con Administración (14)
Veredicto: **CAMBIOS** (rechazado)

Queda **un** bloqueo: los eventos de GPS siguen mostrando JSON crudo (B2). B1, B3 y B4 están cerrados, N1 a N5
están corregidos y la unión con la 14 está bien. `./init.sh` y Playwright pasan completos.

## Bloqueo

### B2 · R8 · «GPS actualizado» muestra JSON crudo · gravedad media · sigue abierto

- **Dónde:** `web/src/lib/dominio/bitacora.ts:125-136` (`textoValor` devuelve tal cual cualquier texto).
- **Qué pasa:** la API guarda `gps_estado` como un **texto** que contiene JSON (`api/src/casos/monitoreo.rs:190,197`),
  no como objeto ni lista. La corrección abre objetos y listas, así que este caso pasa sin tocarse. Guardar el GPS es
  una captura normal de monitoreo, y el mismo texto sale en la bitácora del viaje.
- **Cómo se reproduce:** `PUT /api/v2/viajes/5/tramos/12/gps` dos veces y abrir `/bitacora`. La pantalla escribe:

  ```
  Estado GPS: [{"key":"desactivar_puerta","ok":true,"status":"ok"},{"key":"paro_motor","ok":false,"status":"pending"},…] → [{"key":…
  Estado: — → En curso
  ```

- La segunda línea también confunde: el tramo ya estaba en curso. El evento trae `estado` solo en `despues`.
- **No estaba en mi tabla de la primera revisión.** Di cuatro ejemplos y faltó este. La condición de cierre sí lo
  cubre: «sin ids internos ni corchetes, y pruebas con las formas que guarda la API».
- **Para cerrar:** que el evento diga qué concepto cambió, con las etiquetas que ya usa la captura
  (`CLAVES_GPS` y `gpsDe` en `web/src/lib/dominio/gpsManual.ts`). El texto libre heredado («Carr. 45D km 120, Gto.») debe seguir
  leyéndose. Hace falta una prueba con `gps_estado` como texto, igual que lo guarda la API.

## Estado de los hallazgos anteriores

| Hallazgo | Estado | Cómo lo comprobé |
|---|---|---|
| B1 fecha con índice | cerrado | Con 100 000 eventos, `VACUUM ANALYZE` y `tracker_app`: los dos límites en `Index Cond`, 0 filas descartadas, 1.1 ms. Con la forma anterior, 98 560 descartadas y 12.1 ms. Por HTTP, un día tarda 17 a 23 ms. Volver a `date`, en los dos límites o solo en `hasta`, pone en rojo la prueba nueva |
| B2 cambios legibles | **abierto** | Solicitud, reapertura, estado y clientes asignados ya se leen bien. Falta el GPS |
| B3 error inicial | cerrado | Mismo recorrido a 1440 y 390 px: termina en `TN-48291` con el foco en Folio. Quitar el arreglo rompe su prueba |
| B4 texto largo | cerrado | Quitar el salto de línea de todo, de la nota o del motivo rompe la prueba nueva |
| N1 prueba de facetas con la `0012` | corregido | `bitacora_global`: 15 de 15 con la 14 unida |
| N2 historial | corregido | Desde la página 2 con filtro, «Atrás» vuelve a la página 2 y después a la 1 |
| N3 espacio en Folio | corregido, con un caso nuevo (M1) | «TN 48» se conserva. 12 de 12 tecleos seguidos sin pérdidas |
| N4 más de 10 000 páginas | corregido | «Página 10000 de 10000», botón deshabilitado y aviso |
| N5 folio largo | corregido, sin prueba (M4) | El folio se parte, pero quitar el arreglo no rompe nada |
| N6 prueba intermitente | no se repitió | Pasó en mi `./init.sh` |

## Hallazgos que no bloquean

| # | Dónde | Qué pasa | Gravedad |
|---|---|---|---|
| M1 | `web/src/lib/ui/BitacoraGeneral.tsx:104-116,161-167` | **Regresión del arreglo de N3.** Escribir en Folio y, antes de 300 ms, pulsar «Atrás» o el enlace «Bitácora» deja el campo vacío y la tabla filtrada por `?folio=ABC`. El temporizador no se cancela cuando la URL cambia por otra vía. Pasa algo parecido si «Limpiar filtros» interrumpe una navegación lenta y después se abre ese mismo folio: `folioPendienteRef` conserva el valor. Conviene corregirlo en esta vuelta. | media-baja |
| M2 | `BitacoraGeneral.tsx`, columnas «Evento» y «Cambios» | **Los eventos de usuario de la 14 no dicen de qué cuenta son.** «Usuario desactivado», «Rol cambiado», «Clientes asignados», «Usuario vinculado» y «Correo cambiado» solo muestran quién lo hizo. La API manda `entidad_id`, pero no el nombre. La spec no lo pide: **lo decide el leader** (enmienda de R4 y R8, u otra feature). | media |
| M3 | `web/src/lib/dominio/bitacora.ts` | Códigos internos en «Rol: cliente_lector → cliente_editor» y «Origen: pendiente → decision»; `textoRol` ya existe en `dominio/administracion.ts`. Una incidencia sin dirección escribe «Dirección: — → —». Se lee «Salida patio real» en vez de «Salida de patio real». | baja |
| M4 | pruebas web | Ocho cambios no rompen ninguna prueba. En Folio: que la URL externa no actualice el campo, que limpiar no lo vacíe, que limpiar no cancele el temporizador y que escribir deje entradas en el historial. En el salto de línea: folio, líneas de cambios y nombre de usuario (R13 nombra los dos últimos). Además, volver a JSON una lista de objetos. | media-baja |
| M5 | `BitacoraGeneral.tsx:135` | Tras un error inicial, mientras se vuelve a consultar, debajo de los filtros no hay nada: ni carga ni error. | baja |
| M6 | `BitacoraGeneral.tsx:396` | A 1440 px, «Administrador» se parte como «Administrado / r» en la columna Usuario. | baja |

## Unión con la 14

- **Eventos reales.** Hice por HTTP las altas, cambios de nombre, rol, clientes y estado de la 14, y registré los tres
  eventos del operador con la forma del código. Los 10 tipos que filtré aparecen en la bitácora. `admin` y `monitorista` reciben la misma
  respuesta, y los correos de las cuentas creadas no salen.
- **Clientes.** Cuatro usuarios cliente, uno de ellos creado con la propia 14, con siete consultas y con y sin segundo
  factor: siempre 403, sin eventos ni totales.
- **Menú.** `admin` tiene Bitácora y Administración; `monitorista` solo Bitácora; los clientes, ninguna. Quitar o agregar
  un destino rompe las pruebas.
- **Choques.** `navegacion.ts`, `pantallas-existentes.test.tsx` y `routeTree.gen.ts` conservan lo de las dos ramas.

## Regresiones que busqué

- «Atrás», «Adelante» y «Limpiar filtros» con folio: el campo, la URL y la consulta coinciden.
- Navegación lenta (900 ms, con la sesión vencida en caché) y cinco ritmos de tecleo: no se pierde texto ni retrocede.
- «Limpiar filtros» antes de 300 ms o con la navegación en curso: todo queda vacío. Los casos que fallan están en M1.

## Checklist de la segunda revisión

C2 [x]. C3 [x]. C4 [ ] falta la prueba del GPS (B2). C5 [x] las 50 pruebas citadas existen y no hay filas pendientes.
C6 [x]. C7 [x]. C8 [x] auditoría limpia y acceso denegado probado. C9 N/A. C10 [x].
C11 [ ] JSON en la interfaz (B2).

## Ejecución sobre `657c31b`

| Comando | Resultado |
|---|---|
| `./init.sh` completo en el worktree, `DATABASE_URL` del PostgreSQL propio (5434), `CARGO_BUILD_JOBS=4` | código **0**. Rust 590 pasan, 0 fallan, 6 ignoradas. Web 680 de 680 en 79 archivos |
| `E2E_PUERTO=4174 pnpm --dir web test:e2e`, en una copia | código **0**, 260 pasan (5.8 min) |
| Romper los arreglos, en la copia | API 4 de 4 en rojo. Vitest 16 de 21. Playwright 3 de 6 |

Borré la copia, su compilación y la base de prueba que dejó una de las roturas. No modifiqué código, specs ni pruebas.

## Lo que no pude comprobar en esta vuelta

- Repetí B1 con 100 000 eventos, no con 1 000 000.
- M1 con el enlace «Bitácora» solo a 1440 px: a 390 px mi sondeo no encontró el enlace visible. Con «Atrás» falla en los dos anchos.
- Los eventos del operador salen de `registrar_evento`, no de los comandos `clerk` y `accesos` completos.
- Siguen sin comprobar Clerk real, el rol de producción y un lector de pantalla.

Registros: `/tmp/claude-1000/s/128621444770/scratchpad/rev24b/` (`init.log`, `e2e.log`, `formas2.txt`, `mut-web.log`,
`mut-e2e.log`, `mut-rust.log`, `sondeos.log`, `reales-admin-1440.png`, `rev24.rs`, `rev24b.spec.ts`).

---

# Primera revisión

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
