---
feature: "migracion-portal-cliente"
role: spec_author
status: draft
---

# Resumen de spec — `migracion-portal-cliente`

- **Requisitos escritos:** 67 (`R1`–`R67`) en `specs/migracion-portal-cliente/requirements.md` (`status: draft`, casilla de aprobación sin marcar). Grupos: reglas comunes de escritura (R1–R10), programar un viaje (R11–R22), agregar tramo (R23–R24), corregir el día de captura (R25–R27), empalmes y rutas frecuentes (R28–R30), catálogos y lecturas (R31–R43), paridad, aislamiento y contrato (R44–R49), pantalla Planificar (R50–R64), Unidades y Contactos (R65–R67).
- **Archivos:** `specs/migracion-portal-cliente/{requirements,design,tasks,traceability}.md`. No se tocó `feature_list.json` (el encargo lo prohíbe): el leader cambia el estado.
- **Validaciones:**
  - `bash scripts/format specs/migracion-portal-cliente` y `--check` → OK.
  - `bash scripts/validate-feature-gates migracion-portal-cliente spec_ready` → falla solo por la aprobación (`status: draft` y casilla sin marcar). En una copia con la aprobación simulada pasa, y la trazabilidad tiene una fila por requisito.
- **Los 21 endpoints PHP de la feature** quedan con ruta nueva (16) o con retiro propuesto (5: `read` de `clientes` y de `logistica`, `write` de `logistica`, `duplicar` y `actualizar`; pregunta 11). Tabla en `design.md` «Rutas».

## Dependencias con otras features

- **`migracion-auth-roles`** (done): sesión, guardas y RLS. Se agrega la guarda `UsuarioEditor`; cambian las listas de permisos y políticas de sus pruebas.
- **`migracion-lectura-viajes`** (in_progress): forma de `GET /viajes/{id}` y `GET /unidades` (esta feature las amplía, R36 y R43), OpenAPI, cliente de la web, mapeo de paridad y firma de ruta.
- **`sistema-de-diseno`** (in_progress): `Campo`, `Boton`, `Tarjeta`, `Aviso`, `EncabezadoPagina`, `MarcoApp`. TanStack Form + Zod y `CampoTextoLargo` llegan aquí si esta es la primera feature con formulario.
- **`pantalla-mis-viajes`** (10): esta feature le agrega «Planificar viaje» en el encabezado y «Duplicar viaje», «Agregar tramo» y «Corregir programación» en el viaje seleccionado.
- **Compartido con `migracion-escritura-monitoreo` (13), `migracion-notificaciones` (12) y `migracion-administracion` (14):** capacidad de escritura nativa y 503 `solo_lectura`, `bitacora_eventos`, la tabla de recibos de `Idempotency-Key`, `domain/horarios.rs` (orden, encadenado y empalmes), las llaves de bloqueo y las funciones `tracker_prog_*`, y la grabación de escrituras en `scripts/grabar-fixtures.mjs`. Lo introduce la primera que se implemente. Las solicitudes de edición fuera del día de captura son de 13 (R25–R27 de esa spec).
- **`migracion-importar-informes`** (16): reutiliza las reglas y las funciones de programación (agrega el camino de `admin`).
- **`migracion-corte`** (17): enciende la capacidad y confirma los retiros.
- **Componentes de otras features** (`Tabla`, `Vacio`, `Esqueleto`, `Dialogo`, `Toast`, `Casilla`): si no existen todavía, esta feature los agrega en `lib/ui`.

## Huecos de API

- `GET /api/v2/unidades` no trae `operador_id` ni versión → R36 (esta feature).
- `GET /api/v2/viajes/{id}` no trae versión ni día de captura → R43 (esta feature).
- La web no puede saber si la escritura nativa está encendida → `GET /api/v2/fase` (R42), salvo que otra feature lo exponga antes.
- Catálogo de operadores, rutas frecuentes, directorio de contactos y números de emergencia → esta feature (R29, R31, R38, R41).
- Pantalla de monitoreo con contactos y números de emergencia → queda para la feature que haga ese diálogo; aquí solo sus lecturas.

## Preguntas para el humano (con recomendación)

1. **¿Quién escribe unidades, operadores y contactos?** Recomiendo: solo `cliente_editor` de sus clientes; `admin`, `monitorista` y `cliente_lector` solo leen.
2. **Folio:** recomiendo que lo escriba el cliente y que no se repita entre los viajes del mismo cliente fuera de la papelera.
3. **Obligatorios al programar:** recomiendo folio, unidad, operador y, por tramo, origen, destino y los cuatro horarios; ruta, lugar de carga e instrucciones opcionales.
4. **Regreso a origen programado:** recomiendo que el cliente lo capture (opcional, después de la descarga) y que cuente para la ocupación.
5. **Operador con la unidad o con el viaje:** recomiendo con la unidad (como el PHP y las specs 13 y 16), con aviso en pantalla y revisión de empalmes de los viajes activos de la unidad.
6. **Qué cambia el cliente después de enviar:** recomiendo corregir folio y tramos pendientes o en curso solo el día de captura (hora de Ciudad de México); después, solicitud de edición (13); agregar tramos a viajes planificados o en curso; nunca unidad, estado ni quitar tramos.
7. **Duplicar:** recomiendo abrir Planificar ya lleno desde Mis viajes, con folio vacío y horarios movidos según la nueva fecha; se retira `duplicar` del PHP.
8. **Textos y botones de Planificar:** recomiendo sin borradores; «Enviar a monitoreo»; toast «Viaje <folio> enviado a monitoreo · aparece en Mis viajes y en Despacho»; aviso de solo lectura «Por ahora los viajes, unidades y contactos se capturan en el Planificador actual. Aquí podrás hacerlo cuando terminemos el cambio de sistema.»
9. **Pantallas por rol cliente:** recomiendo editor con Mis viajes, Planificar viaje, Unidades (con operadores) y Contactos; lector con Mis viajes, Unidades y Contactos en solo lectura, sin Planificar. Números de emergencia: solo lectura para monitoreo, sin pantalla aquí.
10. **Baja de un operador asignado a una unidad:** recomiendo impedirla (409) hasta que la unidad tenga otro operador.
11. **Retiros sin equivalente propio:** recomiendo retirar `planificador.php` `read` de `clientes` y de `logistica`, `write` de `logistica`, y `viajes.php` `duplicar` y `actualizar`.

## Decisiones técnicas tomadas en `design.md` (para la aprobación delegada)

Funciones `SECURITY DEFINER` pequeñas para escribir la programación (sin `UPDATE` directo de `tracker_app`) y permisos de columna con políticas para los catálogos; horarios en RFC 3339 con zona; `fecha_inicio` y la fecha de cada despacho derivadas de las salidas de patio; versión opaca desde `updated_at`; 409 `conflicto` como en 13; bloqueos consultivos por unidad, operador y folio; casos de validación compartidos entre Rust y Zod; `GET /api/v2/empalmes` como ruta propia; buscador de rutas en vez de `select`; fechas con `Intl` sin dependencias nuevas.
