# Contrato listo (18, parte 1)

Publicado en `web/src/lib/api/openapi.json` y `web/src/lib/api/tipos.ts`
(`pnpm generar:api`). Las guardas ya responden 401/403; los manejadores son
provisionales (devuelven `error_interno` tras la guarda) y los sustituye la
parte 2 en los mismos archivos.

| Operación (`operationId`) | Ruta | Esquemas |
|---|---|---|
| `listar_reglas` | `GET /api/v2/reglas` | `ListaReglas`, `Regla` |
| `actualizar_regla` | `PUT /api/v2/reglas/{clave}` | `EditarRegla {umbral?, activa?}` → `Regla` |
| `listar_alertas` | `GET /api/v2/alertas` | `ListaAlertas`, `Alerta` |
| `resumen_alertas` | `GET /api/v2/alertas/resumen?viajes=` | `ResumenPorViaje {activas, en_riesgo}` por id de viaje |
| `listar_acciones` | `GET /api/v2/acciones` | `ListaAcciones`, `Accion` |
| `editar_accion` | `PATCH /api/v2/acciones/{id}` | `EditarAccion {parametros}` + `If-Match` |
| `aprobar_accion` | `POST /api/v2/acciones/{id}/aprobar` | `Idempotency-Key` → `Accion` |
| `descartar_accion` | `POST /api/v2/acciones/{id}/descartar` | `DescartarAccion {motivo?}` + `If-Match` |
| `eventos` | `GET /api/v2/eventos` | `EventoMotor {tipo, alerta_id?, accion_id?, viaje_id?, lote_id?}` (SSE) |

Desvíos y decisiones para la parte 2:

- Aprobar responde **200** con la `Accion` (la spec no fija 201; ajústese en
  la parte 2 si el recibo de la 13 pide otro código).
- El resumen (`/alertas/resumen`) se declara provisionalmente como valor
  genérico en el enum de respuestas; el DTO por viaje (`ResumenPorViaje`)
  ya va en `components.schemas` para que la parte 2 lo use tal cual.
- El parámetro `en_riesgo` de `GET /api/v2/viajes` **no** va en este
  contrato: es de la parte 2 (reparto).
- `EventoMotor` lleva los cuatro ids opcionales; cada evento de la parte 2
  rellena solo los suyos (alerta/accion: los de la alerta o acción;
  planificacion: `lote_id`).
- El canal SSE ya vive en `AppState.eventos` (`tokio::sync::broadcast`,
  capacidad 256 en `main.rs`); en las pruebas se construye vacío.
