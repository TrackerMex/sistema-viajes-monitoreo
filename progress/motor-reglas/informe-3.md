# Informe 3 — web del motor (18, parte 3)

Contra el contrato publicado por la parte 1 (`contrato-listo.md`), con la
API simulada en las pruebas (la parte 2 aún no implementa las rutas). El
puente con el mapa (20) no se hizo: esa rama no está en esta base (sin
`estadoEnVivo.ts`); queda registrado en `progress/impl_motor-reglas.md`.

| R-id | Prueba |
|---|---|
| R8 (web) | `PanelReglas.test.tsx::R8: en solo lectura muestra el aviso del motor y ningún conteo` |
| R20 | `PanelReglas.test.tsx::R20: sin pendientes muestra el vacío; con pendientes, titular, conteo y filas`; montaje en Inicio (reemplaza a `PanelOperativo`), Despacho y Detalle |
| R21 | `PanelReglas.test.tsx::R21: abrir muestra miga y aviso; Aprobar ejecuta con clave y confirma con Toast` (+ foco al cerrar); `R21/R24: editar avisar_cliente valida junto al campo y aprobar guarda la edición primero` |
| R16 (web) | `estados.test.ts` (En riesgo / Con retraso manda / cancelado nunca); KPI «En riesgo» en `inicio.test.tsx`; filtro `en_riesgo` en `filtrosViajes` |
| R24 (panel/diálogo) | `PanelReglas.test.tsx::R24: si aprobar falla, el diálogo sigue abierto con lo capturado y Reintentar reusa la misma clave` |

Capturas: las del diálogo a 1440 y 390 px las produce la e2e de la parte 4
(`progress/motor-reglas/motor-1440.png`, `motor-390.png`).
