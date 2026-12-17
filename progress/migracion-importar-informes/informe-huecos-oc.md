# Informe huecos (tracker-oc) — `InformesPeriodoHuecos.test.tsx`

Archivo nuevo, sin tocar `InformesPeriodo.tsx`, `ImportarExcel.tsx`,
`TablaDeInforme.tsx` ni sus pruebas (las edita tracker-oc3). 10 pruebas:
**6 en verde y 4 rojas por defectos**, en un bloque aparte marcado
`DEFECTOS conocidos` al final del archivo. Sin Playwright (está ocupado), sin
commit.

## En verde

- **R30 paginación:** «Página 1 de 2» con Anterior deshabilitado, Siguiente
  lleva a la página 2 (Anterior habilitado, Siguiente deshabilitado), Anterior
  vuelve, y al cambiar un filtro y reconsultar se regresa a la página 1
  (`pagina_detalle` verificado en las llamadas).
- **R30 desglose y equivalente textual:** en KPIs se lee «Incidencias: 3» con
  «Accidente vehicular: 3» y cada barra lleva su texto («2 (40 %)», «1 (20 %)»,
  «0 (0 %)»).
- **R30 descargar copia:** el botón PDF de la copia guardada baja el archivo
  (`createObjectURL` llamado, ruta `/informes/{id}/pdf`) sin aviso de error.
- **R30 retirar copia:** «Retirar» abre la confirmación con el título y el
  periodo; Cancelar no llama a `DELETE` y la fila queda; confirmar sí borra
  (una sola llamada) y la fila desaparece tras la recarga.
- **R33 foco y espacio:** durante la carga el foco sigue en el botón
  «Consultar» y el contenedor anuncia `aria-busy` con `min-h-48` reservado.
- **R38 con `gps` nulo:** la celda dice «Sin validación GPS» y no aparece
  ningún «Sin GPS» suelto.

## Defectos (rojos a propósito, bloque aparte en el archivo)

| R-id | Defecto | Archivo y línea aprox. |
|---|---|---|
| R31 | Un `503 solo_lectura` al **guardar** solo muestra el mensaje del error: no actualiza el estado común de solo lectura (el aviso «No se pueden guardar cambios…» no aparece y los envíos no se bloquean). Sin reintento automático sí cumple (1 sola llamada). | `web/src/lib/ui/InformesPeriodo.tsx`, `guardar` (~314; el catch solo hace `setFallo(error.message)`) |
| R31 | Lo mismo al **retirar** una copia: el `503` no actualiza el estado común. | `web/src/lib/ui/InformesPeriodo.tsx`, `confirmarRetiro` (~446; mismo catch) |
| R32 | «No hay tramos para estos filtros.» se muestra sin el botón «Cambiar filtros» que pide la spec. | `web/src/lib/ui/InformesPeriodo.tsx` (~815: `<Vacio>` sin `accion`; también el `vacio=` de la tabla, ~786) |
| R32 | «No hay informes guardados.» se muestra sin el botón «Volver» que pide la spec. | `web/src/lib/ui/InformesPeriodo.tsx` (~834: `<Vacio>` sin `accion`) |

Ningún vacío lleva ícono ni tono de éxito (eso sí se cumple y está afirmado
dentro de las mismas pruebas rojas: fallan solo por el botón que falta).

Nota: `tracker-oc3` está editando estos archivos ahora; si sus cambios cierran
alguno de estos huecos, la prueba correspondiente pasará a verde sin tocarla.
