Listo refresco-agy (`operacion.tsx`, `ImportarExcel.tsx` y `ImportarExcelHuecos.test.tsx`):
- Exportado `invalidarConsultasOperativas` desde `web/src/lib/api/operacion.tsx` y usado tras confirmar en `ImportarExcel.tsx` para invalidar `viajes`, `inicio`, `despachos`, `kpis` y `unidades` sin volver a pedir consultas inactivas ni tocar `fase`/`sesion`.
- Ajustado el mensaje de fallo de refresco a «La importación se guardó, pero no se pudieron actualizar las consultas.» manteniendo «Reintentar consulta» sin repetir la escritura.
- En 403, `limpiarPorSinPermiso()` también limpia `plantillas`, `confirmada` y la caché operativa en `queryClient`.
- La región «Vista previa de importación» solo se monta mientras valida o con vista previa (`min-h-48` sin brinco).
- `ImportarExcel.test.tsx` + `ImportarExcelHuecos.test.tsx`: **38/38 pasaron**, `typecheck` (0 errores), `oxlint` (0 advertencias) y `build` OK (`456.75 kB`).
