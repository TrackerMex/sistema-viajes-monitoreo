# Informe corrección web — pantalla-bitacora (24)

2026-12-16, según `encargo-correccion-web.md` (hallazgos B2, B3, B4, N2, N3, N4 y N5 de `progress/review_pantalla-bitacora.md`). Solo se tocó `web/` y este informe; sin commits ni nombres de pruebas existentes cambiados.

## B2 (R8): formas reales de `antes`/`despues` y su lectura

Inventario comprobado en este árbol (`api/src`, `db/migrations`) y con `git grep`/`git show` en las ramas 14 y 15:

| Forma | Origen |
|---|---|
| `{estado}` → `{id, estado}` | Revisión en `api/src/casos/monitoreo.rs` (`estado_viaje`): `antes {estado}`, `despues {id, estado}` |
| `{id, estado_previo, tramos:[ids]}` | Reapertura en `api/src/casos/monitoreo.rs` (`reapertura`) |
| `{id, estado, operador_monitoreo, *_real…}` | Captura de seguimiento en `api/src/db/monitoreo.rs` (`capturar`/`valores`) |
| `{veces_usada, ultima_vez_usada}` | Uso de ruta en `api/src/casos/monitoreo.rs` (`registrar_uso`) |
| `{en_papelera, estado?}` | Papelera en `api/src/casos/papelera.rs` (`datos`) |
| Alta de incidencia `{origen, tipo, fecha, severidad, direccion, notas, estado}`; cambio `{origen, estado, anulada}` | `api/src/casos/incidencias.rs` |
| `{texto}` en `despues` de nota | `api/src/casos/guardar_viaje.rs` (se muestra aparte, sin cambios) |
| Solicitud creada `{estado, cambios:{…programados}, despachos:[ids], tramo_id}`; aplicada `{folio, fecha_inicio, fecha_fin}` y `programacion_corregida` con el objeto plano de horarios; `folio_corregido` `{folio}`; estado `{estado}` | `db/migrations/0011_solicitudes.sql` (`tracker_crear_solicitud`, `tracker_resolver_solicitud`) |
| `{nombre, activo}`, `{nombre}`, `{rol, origen}`, `{activo}`, `{clientes:[ids]}` | Rama 14, `db/migrations/0012_administracion.sql` (`jsonb_build_object` de sus eventos administrativos) |
| Campos planos por entidad (`economico`, `placas`, `operador`, `equipos`; `nombre`, `cargo`, `area`, `prioridad`, `acciones`, `observaciones`; `nombre`, `activo`) más `campos_cambiados:[nombres]` en `despues` cuando cambian teléfonos/correos (sin su valor) | Rama 15, `api/src/casos/catalogos/{unidades,operadores,contactos,mod}.rs` (`Diferencias`) |

Con esa lista, `web/src/lib/dominio/bitacora.ts` ahora: abre los objetos anidados en una línea por campo hoja («Cita de carga: — → 11/12/2026 09:10»); no muestra `id`, `*_id` ni `despachos`; una lista de ids se lee como cantidad («Clientes: 1 → 2», «Tramos: — → 2»); una lista de textos se separa con comas («Campos cambiados: — → telefonos, correos»); una forma desconocida se aplana sin llaves, corchetes ni comillas de JSON; y si solo quedan ids, no hay líneas y la celda dice «—» (ya lo hacía `CeldaCambios`). `BitacoraViaje` usa la misma `cambiosDeEvento` (comprobado: su prueba R9 sigue en verde y lee «Salida patio real» con la etiqueta previa).

## Correcciones

- **B3 (R10, R12):** el esqueleto completo aparece solo en la primera carga. Una bandera `yaConsulto` (error o datos previos) mantiene la barra de filtros montada al refetchear tras un error inicial, conservando foco y texto.
- **N2:** los selectores, las fechas, «Limpiar filtros» y la paginación dejan entrada en el historial (sin `replace`, como Despacho); solo escribir en Folio usa `replace` (segundo argumento `reemplazar` de `alCambiarFiltros`, que solo pasa el debounce del folio). «Atrás» desde la página 2 regresa a la 1 con sus filtros.
- **N3:** al vencer el debounce, el folio se marca ya sincronizado con su valor recortado antes de actualizar la URL, así que una pausa tras un espacio ya no borra el espacio del campo; se recorta lo que se busca, no lo que se ve.
- **N4:** el total de páginas se topa en 10000 (la API ya rechaza `pagina > 10000`); en la última, «Página siguiente» queda deshabilitada y un texto pide acotar los filtros para ver eventos más antiguos.
- **N5:** el folio de la tabla lleva `wrap-anywhere`, así que un folio largo sin espacios se parte y no ensancha la tabla.
- **B4 (R13):** prueba e2e nueva que mide el ancho/alto reales en Playwright a 390 y 1440 px (sin buscar la clase): el texto largo sin espacios (folio de 123 caracteres, nota y motivo de ~400) debe partirse en varias líneas (`altura > 44` en los párrafos) y la página no debe desbordar.

## Pruebas nuevas (nombres exactos)

Rojo primero en todas: dominio 5 rojas, ruta 4 rojas y el e2e B4 verificado por mutación (abajo).

- `bitacora.test.ts::B2/R8: la solicitud creada abre «cambios» por campo y no muestra ids internos ni JSON`
- `bitacora.test.ts::B2/R8: la reapertura cuenta los tramos y no muestra el id devuelto`
- `bitacora.test.ts::B2/R8: el estado del viaje no muestra la línea «Id» interna`
- `bitacora.test.ts::B2/R8: una lista de ids se muestra como cantidad y una de textos con comas`
- `bitacora.test.ts::B2/R8: una forma desconocida no muestra JSON y un evento de solo ids no deja líneas`
- `-bitacora.test.tsx::B3/R10 R12: tras un error inicial, cambiar un filtro conserva la barra, el foco y lo escrito`
- `-bitacora.test.tsx::N3: una pausa después de un espacio en Folio no borra el espacio`
- `-bitacora.test.tsx::N4/R13: el número de páginas no pasa de 10000 y en la última pide acotar los filtros`
- `-bitacora.test.tsx::N2: la paginación deja entrada en el historial y «Atrás» regresa a la página 1`
- `bitacora.spec.ts::B4/N5/R13: el texto largo sin espacios se parte y no ensancha la tabla ni la página` (Playwright a 390 y 1440 px)

## Qué rompí para ver que fallan

- **B4:** quité todos los `wrap-anywhere` de `BitacoraGeneral.tsx` (con el respaldo en `/tmp/opencode/BitacoraGeneral.bak`) y corrí el e2e nuevo a 390 px: **falló** (los párrafos quedaron en una línea, `altura ≤ 44`). Restauré el archivo y la prueba pasó a 390 y 1440 px. Antes de endurecer la medición (elementos `P`, altura), dos versiones de la aserción pasaban en verde aun sin `wrap-anywhere`; quedó la que sí muerde, y es la que corrió en la verificación final de abajo.
- Las demás pruebas nuevas se escribieron antes del código: dominio 5 en rojo, ruta 4 en rojo (B3 perdía barra/foco, N3 borraba el espacio, N4 mostraba «de 12000» con siguiente habilitado, N2 no volvía atrás); tras la corrección, todas en verde junto con las 601 preexistentes que no se renombraron.

## Resultados reales

- `pnpm --dir web test` → **71 archivos, 610 pruebas, todas pasan**.
- `pnpm --dir web typecheck` → sin errores. `pnpm --dir web lint` → sin avisos.
- `bash scripts/format --check` sobre lo tocado → «OK formato al día». `git diff --check` sin errores.
- `E2E_PUERTO=4174 pnpm --dir web test:e2e e2e/bitacora.spec.ts` → **20/20 pasan** (33,8 s, los cuatro anchos).
- `./init.sh` completo: no corrí (el encargo pide las pruebas de la web; la suite completa la corre quien integra).

Sin cambios en la API: el hallazgo B1 y el N1 de la revisión quedan para la corrección de API en paralelo.
