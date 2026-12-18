# Contrato previo — `mapa-en-vivo` (20)

Forma exacta en JSON de cada endpoint nuevo o ampliado, para que las Partes 3 y 4 (web) avancen en paralelo con la Parte 2 (API) usando datos simulados y sin inventar nombres. Cuando la Parte 2 publique `contrato-listo.md` (con `openapi.json` y `tipos.ts`), la web cambia los tipos locales por los generados.

Todos los instantes van en RFC 3339 con desfase `America/Mexico_City` (p. ej. `"2026-12-16T14:30:00-06:00"`).

---

## 1. `GET /api/v2/seguimiento-vivo` (R5, monitoreo y cliente)

Lectura con `Cache-Control: no-store`, filtrada por `Usuario.clientes` + RLS cuando el rol es cliente.

```json
{
  "unidades": [
    {
      "unidad_id": 11,
      "economico": "TN-101",
      "viaje_id": 420,
      "folio": "TR-2026-0420",
      "cliente_id": 3,
      "cliente": "Aceros del Norte",
      "operador": "Juan Pérez",
      "estado_viaje": "en_curso",
      "con_retraso": false,
      "gps": {
        "lat": 21.1236,
        "lng": -101.6821,
        "velocidad": 72.5,
        "rumbo": 135,
        "detenido": false,
        "ts": "2026-12-16T14:28:00-06:00"
      },
      "eta": "2026-12-16T17:10:00-06:00",
      "km_restantes": 184.2,
      "avance_pct": 64
    }
  ],
  "actualizado_at": "2026-12-16T14:30:00-06:00"
}
```

- `viaje_id`, `folio`, `operador`, `estado_viaje`, `gps`, `eta`, `km_restantes`, `avance_pct` son `null` cuando no aplican o faltan datos (nunca valores inventados).
- Si `gps` es `null` o su `ts` supera 30 minutos respecto a `actualizado_at`, la unidad figura sin señal reciente.

---

## 2. `GET /api/v2/viajes/{id}/mapa` (R5, monitoreo y cliente)

Lectura con `Cache-Control: no-store`. `404 no_encontrado` si el viaje no existe, está en papelera o pertenece a otro cliente.

```json
{
  "viaje_id": 420,
  "folio": "TR-2026-0420",
  "economico": "TN-101",
  "estado_viaje": "en_curso",
  "con_retraso": false,
  "geocodificado": true,
  "aviso_ruta": null,
  "gps": {
    "lat": 21.1236,
    "lng": -101.6821,
    "velocidad": 72.5,
    "rumbo": 135,
    "detenido": false,
    "ts": "2026-12-16T14:28:00-06:00"
  },
  "eta": "2026-12-16T17:10:00-06:00",
  "km_restantes": 184.2,
  "avance_pct": 64,
  "paradas": [
    {
      "tipo": "origen",
      "etiqueta": "Patio León",
      "lat": 21.1167,
      "lng": -101.6833
    },
    {
      "tipo": "destino",
      "etiqueta": "CEDIS Querétaro",
      "lat": 20.5888,
      "lng": -100.3899
    }
  ],
  "traza_real": [
    [-101.6833, 21.1167],
    [-101.6821, 21.1236]
  ],
  "tramo_programado": [
    [-101.6821, 21.1236],
    [-100.3899, 20.5888]
  ]
}
```

- Cuando faltan coordenadas de origen o destino: `"geocodificado": false`, `"aviso_ruta": "Falta georreferenciar esta ruta personalizada."`, `"eta": null`, `"km_restantes": null`, `"avance_pct": null`.

---

## 3. `GET /api/v2/ubicaciones` y `PATCH /api/v2/ubicaciones/{id}` (R6, solo monitoreo)

Roles de cliente reciben `403 sin_permiso`.

### Respuesta de `GET /api/v2/ubicaciones`

```json
{
  "ubicaciones": [
    {
      "id": 12,
      "texto_normalizado": "cedis queretaro",
      "etiqueta": "CEDIS Querétaro",
      "lat": 20.5888,
      "lng": -100.3899,
      "fuente": "manual",
      "verificado": false
    }
  ]
}
```

### Petición y respuesta de `PATCH /api/v2/ubicaciones/{id}`

Petición:
```json
{
  "lat": 20.5888,
  "lng": -100.3899,
  "etiqueta": "CEDIS Querétaro",
  "verificado": true
}
```

Respuesta `200`: objeto `ubicacion` actualizado con el mismo formato que el listado. Errores: `400 datos_invalidos` (lat fuera de `-90..90` o lng fuera de `-180..180`), `404 no_encontrado`.

---

## 4. Ampliación de `GET /api/v2/s/{token}` (R12, enlace público de la 19)

Sobre la respuesta de la 19 (`VistaDelEnlace` en `enlace-19`, que ya trae `mostrar_mapa` y `tramo_en_curso`), se añaden campos de mapa opcionales:

```json
{
  "folio": "TR-2026-0420",
  "economico": "TN-101",
  "estado": "en_curso",
  "con_retraso": false,
  "operador": "Juan Pérez",
  "mostrar_mapa": true,
  "tramo_en_curso": 1,
  "tramos": [],
  "mapa": {
    "geocodificado": true,
    "aviso_ruta": null,
    "gps": {
      "lat": 21.1236,
      "lng": -101.6821,
      "ts": "2026-12-16T14:28:00-06:00"
    },
    "eta": "2026-12-16T17:10:00-06:00",
    "km_restantes": 184.2,
    "avance_pct": 64,
    "paradas": []
  }
}
```

- **Regla de privacidad (R12):** `"mapa"` es **`null`** si `mostrar_mapa` es `false` **o** si `estado !== "en_curso"`. Nunca se incluye teléfono, `cliente_id`, velocidad, rumbo, `detenido` ni el trayecto recorrido.
- Si `mostrar_operador` es `false` en el enlace, `"operador"` sigue siendo `null`.

---

## 5. `POST /api/v2/gps/ingesta` (R2, receptor externo)

Autenticación propia por cabecera `X-Tracker-Gps-Token` (o `Authorization: Bearer` del secreto `GPS_INGESTA_SECRETO`, nunca sesión Clerk). Límite de cuerpo `64 KiB`.

Petición:
```json
{
  "economico_o_equipo": "TN-101",
  "lat": 21.1236,
  "lng": -101.6821,
  "velocidad": 72.5,
  "rumbo": 135,
  "ts": "2026-12-16T14:28:00-06:00"
}
```

Respuesta `202` / `200`: `{ "aceptado": true }`.
Rechazos: `401 gps_no_autorizado`, `400 datos_invalidos` (rangos o `ts` futura > 5 min o > 30 días de antigüedad), `429 limite_excedido`.
