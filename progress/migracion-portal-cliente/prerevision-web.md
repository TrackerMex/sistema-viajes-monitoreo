# Pre-revisión de la web del portal (15)

Fecha: 2026-12-16. Worktree `.claude/worktrees/portal-15`. No se cambió código,
pruebas ni specs: las pruebas temporales de esta revisión se crearon, corrieron
y se borraron. Este informe es el único archivo escrito.

La web revisada es la del commit `f0b5a48` (del encargo). Mientras corría la
revisión, el HEAD avanzó a `f3f0296` solo con commits de la **API** de otros
agentes; `git status` no muestra cambios en `web/`, así que las conclusiones
sobre la web valen para esa foto.

## Cómo se revisó

- Lectura de `specs/migracion-portal-cliente/requirements.md` (R42 y R50–R67),
  `design.md`, `contrato-listo.md`, `docs/product.md` §5–§7,
  `docs/visual-direction.md` y `revision-web.md`.
- Lectura de la web del portal: `web/src/routes/_cliente/` (Planificar,
  unidades, contactos, Mis viajes), `-planificar/` (FormularioViaje,
  ResumenViaje, BuscadorRutaFrecuente, envio.ts, apiPlanificar.ts),
  `web/src/lib/api/portal.tsx`, `web/src/lib/ui/portal/`,
  `web/src/lib/dominio/programacion.ts` y `fechas.ts`.

Comandos corridos (resultado real):

| Comando | Resultado |
|---|---|
| `pnpm --dir web exec vitest run src/routes/_cliente/-planificar/ src/lib/api/portal.test.tsx src/lib/ui/portal/ src/lib/dominio/programacion.test.ts src/lib/dominio/fechas.test.ts src/lib/navegacion.test.ts` | 10 archivos, 146 pruebas en verde |
| Mi batería temporal de correcciones (2 archivos, borrada después) | 13 pruebas: las 11 correcciones verificadas; la única en rojo fue la que caracteriza el hallazgo nuevo N1 |
| `E2E_PUERTO=4178 pnpm --dir web exec playwright test e2e/prerevision-390.spec.ts e2e/portal-catalogos.spec.ts --project=390` (spec temporal borrado) | 6 en verde: sin desborde a 390 px, resumen apilado, texto largo que se parte, foco visible con contorno, axe de los diálogos |
| `E2E_PUERTO=4178 pnpm --dir web exec playwright test e2e/planificar.spec.ts --project=390 --grep-invert "estructura de la captura"` | 3 en verde (R50 del lector, barra inferior del editor y del lector a 390 px) |
| `E2E_PUERTO=4178 pnpm --dir web exec playwright test e2e/planificar.spec.ts --project=1440 --grep "R57:|R50 R61:|R60:"` | 3 en verde (envío, duplicar y diálogo de salida) |

No se corrió la prueba de estructura con captura de `planificar.spec.ts`: escribe
`progress/migracion-portal-cliente/planificar-<ancho>.png`, un archivo del repo,
y esta revisión es de solo lectura. Mi spec temporal hizo las mismas
comprobaciones de desborde y foco sin escribir capturas.

## Verificación de las 11 correcciones de `revision-web.md`

Cada una con mi propia prueba temporal (borrada al terminar). Las de los
hallazgos 2 y 13 no se verificaron porque no debían corregirse.

| # | Corrección | Dónde está ahora | Mi prueba | Resultado |
|---|---|---|---|---|
| 1 | Validar antes de enviar | `FormularioViaje.tsx:714-725` (`intentarEnviar` valida y bloquea) y `:503-509` (`procesar` vuelve a validar) | En `agregar-tramo` con choque de R14 contra el tramo anterior no sale ningún POST; en `corregir` con folio vacío no sale el PATCH | Pasa |
| 3 | «Reintentar» revalida | `procesar` valida al empezar (`:505`) | Tras un error de red, se borra el folio y se pulsa «Reintentar»: un solo POST, no dos | Pasa |
| 4 | Campos bloqueados durante el reintento | `DialogoCatalogo.tsx:85-95` y `bloqueado = operacion.reintentoPendiente` en los diálogos (`DialogoUnidad.tsx:39`, `DialogoOperador.tsx:30`, `DialogoContacto.tsx:65`) | Con un PATCH fallido, «Placas» queda `disabled`; «Seguir editando» recarga, desbloquea y el siguiente guardado sale con otra `Idempotency-Key` | Pasa |
| 5 | Una sola validación y sin reventar con horarios pasados | `opcionesValidacion` con `instantesOriginales` (`FormularioViaje.tsx:156-187`) y `sinCambiar` (`programacion.ts:154-165`) | Función pura: una descarga de ayer sin cambiar no da error ni lanza; cambiada, sí da error. Componente: corregir con descarga de ayer manda el PATCH | Pasa |
| 6 | Cadena entre tramos con vecinos no editables | `vecinos` (`FormularioViaje.tsx:179-181`) y el contexto de la cadena (`programacion.ts:290-310`) | Función pura: con el tramo 1 descargando 18:00 y el 2 saliendo 07:00, validando solo el 2 no hay error; con `vecinos:[0]` sí aparece en `salida_patio` del tramo 2 | Pasa |
| 7 | No mostrar el resultado anterior durante el debounce | `disponibilidad` compara la clave confirmada con la actual (`FormularioViaje.tsx:355-366`) | Con «Unidad y operador disponibles» en pantalla, al cambiar la hora de descarga aparece «Comprobando disponibilidad…» al instante y desaparece el texto anterior | Pasa |
| 8 | Buscador de rutas sin resultados viejos y reiniciado por cliente | `BuscadorRutaFrecuente.tsx:49-63` (reset por `clienteId`) y `:99-100` («Buscando rutas…» si el texto no es el confirmado) | Al teclear «Silao» ya no se ve el resultado de «León»; al cambiar de cliente el campo queda vacío | Pasa |
| 9 | «Ocultar ruta» deshabilitado en solo lectura | `soloLectura` (`BuscadorRutaFrecuente.tsx:24-25,93-95,133`) | En solo lectura, el botón «Ocultar la ruta …» está `disabled` | Pasa |
| 10 | «Sin datos» no afirma disponibilidad | `ResumenViaje.tsx:144-155` | Con `sin_datos` se muestra lo que falta y nunca «Unidad y operador disponibles» | Pasa |
| 11 | Horas fuera de rango | `fechas.ts:113-118` y `aRfc3339:167-171`; `programacion.ts:150-152` | `esHoraValida("99:99")` y `("24:00")` son falsos; `aRfc3339("2026-12-16","99:99")` es nulo | Pasa |
| 12 | Un solo `entreComillas` en C y D | `portal.tsx:58-60`, importado en `FormularioViaje.tsx:9,531,544` | `entreComillas("v7")` y `entreComillas('"v7"')` dan `"v7"` | Pasa |

## Hallazgos nuevos reproducidos

### N1. Media — Al corregir, un tramo no editable sin un horario programado revienta el envío y culpa a la conexión (R62, R55, R58)

- `web/src/routes/_cliente/-planificar/envio.ts:20-24` (`rfcExigido` lanza
  `Error("Falta un horario completo.")`) se usa en `tramoAPayload` (`:26-45`), y
  `cuerpoCorregir` (`:157`) lo llama para **todos** los tramos del viaje,
  incluidos los que no se pueden editar.
- `web/src/routes/_cliente/-planificar/FormularioViaje.tsx:538` llama a
  `cuerpoCorregir` y el `catch` de `:583-599` trata cualquier `Error` que no sea
  `ErrorDeApi` como fallo de red: aviso «No se envió el viaje. Revisa tu
  conexión y vuelve a intentarlo.» con «Reintentar», que nunca va a funcionar.
- El contrato permite nulos: `Tramo` en `web/src/lib/api/tipos.ts` declara
  `cita_carga?: string | null`, `salida_patio?: string | null`, etc. Basta una
  fila importada del PHP sin uno de los cuatro horarios programados.
- Cómo se reproduce (mi prueba temporal): un viaje en `corregir` con el tramo 1
  `completado` y `cita_carga: null`, el tramo 2 editable; se cambia la cita del
  tramo 2 y se pulsa «Guardar correcciones». `cuerpoCorregir(datosDesdeViaje(
  viaje), viaje)` lanza «Falta un horario completo.», no sale ningún PATCH y la
  pantalla muestra el aviso de conexión. La validación no lo ve porque en
  `corregir` solo valida los tramos editables (`FormularioViaje.tsx:176-184`).
- Lo que falta: saltar los tramos sin cambios (o los no editables) al armar el
  PATCH, o capturar ese `Error` con un aviso accionable.

### N2. Media-baja — «Seguir editando» recarga la lista pero el diálogo conserva la versión vieja: el siguiente guardado vuelve a chocar (R66, R9)

- `web/src/lib/api/portal.tsx:167-184` (`seguirEditando`) recarga las consultas
  del portal y desbloquea. Pero el diálogo abierto guarda la fila que se abrió:
  `PantallaUnidades.tsx:291-300` pasa `dialogo.unidad` (una foto en estado), y
  `DialogoUnidad.tsx:154` manda `unidad.version` en el `If-Match`. La recarga
  no llega a esa foto. Lo mismo pasa con `operador.version`
  (`DialogoOperador.tsx:100`) y con los contactos.
- Cómo se reproduce (mi prueba temporal): un PATCH pierde la respuesta (red
  caída) pero el servidor sí lo aplicó, así que `GET /unidades` pasa a devolver
  `version: "v-u7b"`. Tras «Seguir editando» la lista ya tiene `v-u7b`, pero el
  siguiente PATCH del diálogo manda `If-Match: "v-u7"` y recibe 409 `conflicto`.
  El único camino que queda es «Recargar datos», que cierra el diálogo y
  descarta lo capturado.
- Si el primer envío no llegó al servidor, la versión no cambia y no se nota;
  por eso es media-baja y no media.

## Comprobado sin falla (las búsquedas del encargo)

- **Un 400 en el campo equivocado**: no reproducido. Revisé el mapeo de C
  (`FormularioViaje.tsx:654-712`: campo del contrato → tramo del viaje para
  reglas, posición enviada para formato, y `numero - 1` para las altas) y el de
  D (`campoDelMensaje` en `validacion.ts:53-56`, con su mapa por campo en
  `DialogoUnidad`, `DialogoOperador` y `DialogoContacto`).
- **Un 409 sin salida**: no reproducido aparte de N2. En C, `conflicto`,
  `estado_no_permite`, `sin_despacho` y `fuera_de_ventana` ofrecen «Volver a
  cargar»; `empalme` y `folio_repetido` van a su campo. En D, el conflicto de
  versión ofrece «Recargar datos» y conserva la captura si la recarga falla.
- **Algo capturado que se pierda**: no reproducido aparte de N1/N2. El
  formulario conserva los valores ante errores y el diálogo de D bloquea los
  campos mientras hay un reintento pendiente.
- **Acción de escritura visible para `cliente_lector` o con la escritura
  apagada**: no reproducido. En `/planificar` el lector no monta el editor
  (`planificar.tsx:69-84`) y a 390 px el lector no tiene la entrada en la barra;
  en unidades/contactos los botones van bajo `esEditor`. Con la fase apagada
  los botones quedan deshabilitados con el texto neutro de R59 (e2e a 390).
- **Datos de una cuenta con otra**: no reproducido. La caché se vacía al
  cambiar de sesión (`web/src/lib/auth/con-clerk.tsx:86`) y las claves de
  consulta llevan el cliente (`portal-unidades`, `portal-operadores`,
  `planificar/unidades|operadores|rutas-frecuentes|empalmes`).
- **Desborde o foco roto a 390 px**: no reproducido. Sin desborde horizontal en
  Planificar y en los catálogos, resumen apilado, textos largos partidos y foco
  de teclado visible con contorno.

## Sospechas (no reproducidas)

- Cancelar o Esc con un reintento pendiente abandona la operación incierta sin
  reconciliar: si el primer envío llegó, el siguiente intento usa una clave
  nueva y podría duplicar (en unidades/operadores lo frenan las restricciones
  de repetido; en contactos no hay una clave natural).
- Un 400 que nombre un elemento de lista (`telefonos[2]`) o un campo que el
  diálogo no mapea queda en el aviso general, no junto al campo.
- El botón «Reintentar» de Planificar sigue visible si la fase pasa a solo
  lectura; al pulsarlo no pasa nada, pero se ve.
- El mapeo de 400 depende de la redacción de la API («campo» entre «» y
  palabras como «formato»); si el mensaje cambia, el error cae al aviso general.
- Los hallazgos 2 y 13 de `revision-web.md` siguen sin corregir por decisión; no
  los vuelvo a reportar.

## Lo que esta revisión no cubre

- La API y la base (`api/`, `db/`): otros agentes las están escribiendo en este
  worktree y el encargo las deja fuera.
- Los proyectos de Playwright de 1024 y 768 px: corrí 390 y los flujos de 1440
  que no escriben capturas.
- La revisión visual completa (C11) de las pantallas.
