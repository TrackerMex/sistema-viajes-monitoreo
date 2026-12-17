# Lista actualizada de la 20 (`mapa-en-vivo`) sobre la base real

Fecha: 2026-12-16. Solo lectura en el código (`integracion/todo` y `enlace-19`); sin cambios en specs ni en código.

---

## 1. Dónde está hoy cada pieza que la spec da por hecha

### Base de datos y SQL
| Pieza | Dónde está hoy (archivo:línea, firma) | Estado |
|---|---|---|
| Extensión PostGIS | `db/migrations/0001_base.sql:27` (`CREATE EXTENSION IF NOT EXISTS postgis`); imagen `tracker-db-dev:18-3.7` en `compose.dev.yml:23` | Existe |
| Funciones RLS de sesión | `db/migrations/0004_auth_roles.sql:195` `tracker_usuario_actual()`, `:238 tracker_es_monitoreo()`, `:246 tracker_clientes_del_usuario()`, con `GRANT EXECUTE ... TO tracker_app` (`:261,266-267`) | Existen |
| Tabla `usuario_clientes` | `db/migrations/0001_base.sql:122` | Existe |
| Tablas `ubicaciones` y `posiciones_gps` | `db/migrations/0021_mapa_en_vivo.sql` (reservada en `progress/orden-api.md:55`; última actual en `todo-union`: `0016_enlaces.sql`) | **No existe** (Parte 1) |
| Columnas manuales de GPS | `db/migrations/0001_base.sql:215-216,368-369` (`gps_estado`, `gps_timestamp`) | Existen (de la 13; **no** son la ingesta de la 20) |

### API (Rust)
| Pieza | Dónde está hoy (archivo:línea, firma) | Estado |
|---|---|---|
| Extractores de sesión/rol | `api/src/domain/roles.rs:82` `pub struct Usuario { id, rol, clientes }`; `api/src/routes/auth.rs:45` `impl FromRequestParts<AppState> for Usuario`, `:89 UsuarioMonitoreo`, `:93 UsuarioAdmin`, `:97 UsuarioCliente` | Existen |
| Sesiones SQL con RLS | `api/src/db/sesion.rs:50-57` (`SET LOCAL ROLE tracker_app`) y `api/src/db/seguimiento_publico.rs:36` (`SET LOCAL ROLE tracker_servicio`) | Existen |
| Respuesta `no_store`, errores y 405 | `api/src/routes/respuestas.rs:16-21` (`solo_get`), `api/src/error.rs` (`AppError` con `{ error: { code, message } }`) | Existen |
| Registro de rutas y OpenAPI | `api/src/routes/mod.rs:60` `pub fn router(state: AppState)`, `api/src/routes/openapi.rs:32` `#[derive(OpenApi)]` | Existen |
| `tracking` público (`mostrar_mapa`, `tramo_en_curso`) | En `enlace-19`: `api/src/routes/seguimiento_publico.rs:104-105` (`pub mostrar_mapa: bool`, `pub tramo_en_curso: Option<i64>`) | En `enlace-19` (pendiente de unir a `todo-union`) |
| `ProveedorGps`, `ReporteGps`, `domain/eta.rs`, rutas `/seguimiento-vivo`, `/viajes/{id}/mapa`, `/ubicaciones` | — | **No existen** (Partes 1 y 2) |
| Canal SSE de la 18 | `progress/orden-api.md:34` asigna SSE a la 18 (en paralelo) | **No existe** (la 20 arranca con sondeo 30 s) |

### Web (React + Vite)
| Pieza | Dónde está hoy (archivo:línea, firma) | Estado |
|---|---|---|
| `maplibre-gl` (6.22.0 en `docs/stack.md:115`) | No figura en `web/package.json` | **No instalada** (Parte 3) |
| Umbral «Sin GPS» parametrizado | `web/src/lib/dominio/estados.ts:20` `export function estadoViaje(..., umbralMinutos = 30)` | Existe |
| Componentes UI base | `Segmentado.tsx:18`, `Dialogo.tsx:15`, `Filtros.tsx:20`, `Esqueleto.tsx:3`, `Vacio.tsx:4`, `ChipEstado.tsx:27`, `Avatar.tsx`, `EnlaceBoton.tsx:62`, `EncabezadoPagina.tsx`, `web/public/tracto.webp`, `shadow-flotante` en `tokens.css:111` | Existen |
| `Tabla` de viajes | `web/src/lib/ui/Tabla.tsx:15` `export function Tabla({ viajes }: PropsDeTabla)` — específica de viajes, no de unidades | Existe (no sirve para unidades) |
| Destinos de navegación | `web/src/lib/navegacion.ts:21` `DESTINOS_DE_MONITOREO`, `:66` `destinosDeMonitoreo(...)` (sin «Seguimiento en vivo» / `MapPinned`) | Existe (falta destino en Parte 3) |
| Huecos en rutas existentes | `despacho.tsx:57` (`Vacio` reservado para mapa), `inicio.tsx:131,151` (`TarjetaViajeDestacado`, `CronogramaOperadores`), `viajes.index.tsx:80` (`ListaViajesPaginada` + `Tabla`), `viajes.$viajeId.tsx:189` (`TarjetaViajeDestacado`), `ResumenMisViajes.tsx:22`, `VistaPublica.tsx:125` (y `enlace-19:web/src/routes/s.$token.tsx:16`) | Existen |
| Presupuesto de paquete principal | Límite 500 000 B en `web/src/salida-del-build.test.ts`; medición base actual ≈ 492 378 B (`progress/preparacion/paquete-web.md:7`) | Crítico: `maplibre-gl` debe ir fuera del chunk principal |

---

## 2. Contradicciones entre la spec y el código (con corrección exacta)

- **C1 · `requirements.md:55` (R7) asume que la 18 ya existe.** Hoy la 18 va en paralelo y no hay flujo SSE. **Corrección aplicada en encargos:** la 20 arranca con sondeo de 30 s en TanStack Query y encapsula la invalidación en un único hook (`useActualizacionMapa`) para enchufar el SSE de la 18 sin tocar pantallas.
- **C2 · `design.md:49,51` y `requirements.md:70` (R11) chocan con `Tabla` y con `enlace-19`.** `Tabla.tsx` es exclusiva de viajes; en R11 (ya enmendado) se usa una tabla propia de unidades sobre `shadcn/table` dentro de `web/src/lib/ui/`. Y los campos `mostrar_mapa` / `tramo_en_curso` de la 19 están hoy en el worktree `enlace-19`, no todavía en `todo-union`. **Corrección:** la Parte 4 toma como base el contrato de `enlace-19` para `/s/$token` y la Parte 3 crea `TablaUnidades.tsx` en `web/src/lib/ui/`.
- **C3 · `design.md:28` vs. `requirements.md:33` en el rango 2–10 km/h.** Ya enmendado (`enmiendas-17-20.md` 20-C6): `> 10 km/h` usa velocidad reciente; `<= 10 km/h` usa el promedio operativo de `60 km/h`.
- **C4 · «Sin GPS» en vista pública.** `estadoViaje()` en `web/src/lib/dominio/estados.ts` puede devolver «Sin GPS» cuando no hay reporte reciente; en `/s/$token` (`VistaPublica.tsx`) la pantalla **nunca** debe mostrar el texto «Sin GPS» al destinatario externo (ni siquiera en estado de carga/vacío o cuando el viaje esté en curso sin reporte): mostrar «En ruta» o el estado del viaje sin exponer falta de señal GPS.
- **C5 · Receptor externo de GPS no puede usar `Usuario` ni `EscrituraNativa`.** R2 exige autenticación propia del proveedor (token/secreto compartido en cabecera o firma HMAC) sin sesión de Clerk, con límites propios de tamaño y frecuencia, y sin `EscrituraNativa` (corre también en convivencia).

---

## 3. Decisiones pendientes (con recomendación)

1. **Variable de entorno del receptor GPS (técnica):** usar `GPS_INGESTA_SECRETO` (opcional en arranque si solo se usa proveedor falso en dev; obligatoria en producción al activar el receptor HTTP) y `GPS_PROVEEDOR` (`apagado` | `http` | `falso`, por omisión **`apagado`**; `falso` solo se acepta en pruebas y en compilaciones de desarrollo, y el arranque lo rechaza en una compilación de producción). Documentarlas en `docs/conventions.md` y `.env.example` en el cierre de la Parte 1.
2. **Ventana temporal de `ts` en ingesta GPS (técnica, seguridad):** rechazar timestamps `> ahora + 5 minutos` (futuro) o `< ahora - 30 días` (demasiado viejos) con `400 datos_invalidos` para evitar envenenar la última posición ni el historial inmediato.
3. **Límite de frecuencia y tamaño en el webhook GPS (técnica, seguridad):** máximo `64 KiB` por petición y límite de tasa por IP/unidad (`tower` / contador en memoria, p. ej. 60 req/min por fuente).
4. **Cargar `maplibre-gl` sin rebasar 500 000 B (técnica):** `MapaTracker.tsx` debe importarse con `React.lazy` (o desde rutas diferenciadas + `import("maplibre-gl")` dinámico dentro de `useEffect`) para que `maplibre-gl` y su CSS queden en chunk aparte y el paquete principal no suba de ~492 378 B.

---

## 4. Dato que solo puede dar la persona dueña del proyecto (fuera del alcance local)

- **Proveedor real de GPS:**
  - Nombre del proveedor, contrato/credenciales y si tiene costo.
  - Endpoint/formato exacto (si empuja por webhook hacia `/api/v2/gps/ingesta` o si la API debe consultar un endpoint REST del proveedor) y frecuencia de reporte.
  - En producción: URL pública alcanzada por el proveedor (si es webhook) y salida de red de los navegadores hacia los tiles de OpenFreeMap.

*Todo lo demás (esquema PostGIS, `ProveedorGpsFalso`, receptor HTTP autenticado por secreto, purga 90 días, ETA/avance, endpoints protegidos, `MapaTracker`, `FichaUnidad`, `/seguimiento`, integración en las 5 pantallas y pruebas Playwright + axe con tiles simulados) se construye y prueba completo en local.*
