---
feature: "pantalla-bitacora"
status: approved        # draft | approved
tags: [harness, spec]
---

# Requisitos — [[pantalla-bitacora]]

> Notación EARS. Cada requisito tiene id único R<n>, inmutable una vez aprobado.
> Ver [[design]] para las decisiones técnicas y [[../../docs/architecture|architecture]]
> para las reglas de arquitectura que la implementación debe respetar.
> Usa el vocabulario y las reglas de [[../../docs/product|product]] (§4 T7, §5, §6 y §7),
> los tokens, estados y accesibilidad de [[../../docs/visual-direction|visual-direction]] (§3–§9),
> los compuestos de [[../../docs/DISENO|DISENO]], el reparto de piezas de
> `progress/pantallas-componentes.md`, la estructura de `bitacora_eventos` de
> [[../migracion-escritura-monitoreo/requirements|migracion-escritura-monitoreo]] (id 13),
> y las convenciones de API de [[../migracion-lectura-viajes/requirements|migracion-lectura-viajes]].
> Referencia visual: `docs/referencia/capturas/11-bitacora.webp`.

Esta feature implementa la página **Bitácora** de monitoreo (`/_monitoreo/bitacora`)
en **solo lectura**, junto con el endpoint `GET /api/v2/bitacora` e índices
sobre `bitacora_eventos` para consultar y filtrar los eventos de todos los viajes.
Un rol cliente recibe `403` en la API y no ve el destino en su navegación.
Reusa `Tabla` y `Filtros` de `pantalla-despacho` (8), y `Esqueleto`, `Vacio`,
`fechas.ts`, buscador ⌘K / Ctrl K y Playwright con axe de `pantalla-inicio` (7).

## Términos

- **Usuario de monitoreo:** usuario autenticado cuyo rol efectivo en PostgreSQL es `admin` o `monitorista` (`migracion-auth-roles`).
- **Evento de bitácora:** registro inmutable en `bitacora_eventos` (`migracion-escritura-monitoreo` R6) con instante, actor (`actor_id`, `actor_nombre`), `accion` (tipo), entidad e id, cliente (`cliente_id`), viaje (`viaje_id`, `folio`), `tramo_numero`, `antes`, `despues`, `motivo` y `regla_proponente`.

## Requisitos funcionales

### API `GET /api/v2/bitacora` y autorización

- **R1**: WHEN llega una petición a `GET /api/v2/bitacora` THE SYSTEM SHALL:
  - validar la sesión con el extractor `Usuario` (`migracion-auth-roles`), respondiendo `401 sin_sesion` o `403 doble_factor_requerido` cuando falte;
  - rechazar con `403 sin_permiso` a cualquier rol cliente (`cliente_editor`, `cliente_lector`) sin consultar `bitacora_eventos` (enmienda técnica del 2026-12-16: es el código de la guarda común `UsuarioMonitoreo`; `sin_acceso` queda para cuentas sin vínculo o sin rol);
  - permitir el acceso únicamente a `admin` y `monitorista`, ejecutando la consulta dentro de la transacción de usuario (`SET LOCAL ROLE tracker_app`) donde RLS de `bitacora_eventos` (`tracker_es_monitoreo()`) refuerza el aislamiento;
  - responder con `Content-Type: application/json` y `Cache-Control: no-store`, y `405` ante métodos distintos de `GET`.
- **R2**: IF `GET /api/v2/bitacora` recibe un parámetro de URL desconocido, repetido, vacío o fuera de formato THEN THE SYSTEM SHALL responder `400 datos_invalidos` con el formato de `migracion-lectura-viajes` R2 sin consultar la base. Los parámetros válidos son:
  - `desde`, `hasta`: fecha `AAAA-MM-DD` existente (`desde` no posterior a `hasta`);
  - `folio`: texto de 1 a 100 caracteres sin contar espacios de los lados;
  - `cliente`, `usuario`: entero de 1 a 9 223 372 036 854 775 807;
  - `tipo`: texto de 1 a 80 caracteres;
  - `incluir_facetas`: `true` o `false`;
  - `limite`: entero de 1 a 500 (por omisión 50); `pagina`: entero de 1 a 10 000 (por omisión 1).
- **R3**: IF PostgreSQL no responde o falla la consulta en `GET /api/v2/bitacora` THEN THE SYSTEM SHALL responder como `AppError::de_la_base` (`503 base_no_disponible` o `500 error_interno`) sin exponer SQL, nombres de tablas ni trazas al cliente.
- **R4**: WHEN `admin` o `monitorista` pide `GET /api/v2/bitacora` THE SYSTEM SHALL devolver `200` con `{ "eventos": [...], "total", "pagina", "limite" }` (y `facetas` si `incluir_facetas=true`), incluyendo tanto eventos de viajes como eventos administrativos sin `viaje_id` y con la misma visibilidad de campos para ambos roles de monitoreo, filtrando por todos los criterios enviados a la vez (`desde` y `hasta` en `America/Mexico_City`, `folio` sin distinguir mayúsculas ni acentos y con `%`, `_`, `\` escapados como texto literal, `cliente`, `usuario` y `tipo`), ordenado por `instante DESC, id DESC`. Cada evento incluye `id`, `instante` (RFC 3339 en `America/Mexico_City`), `actor_id`, `actor_nombre`, `accion`, `entidad`, `entidad_id`, `cliente_id`, `cliente_nombre`, `viaje_id`, `folio`, `tramo_numero`, `antes`, `despues`, `motivo` y `regla_proponente`; y, si la entidad es una cuenta de usuario que todavía existe, `entidad_nombre` con su nombre, nunca su correo (enmienda técnica del leader, 2026-12-16).

### Navegación, encabezado y filtros en la web (`/_monitoreo/bitacora`)

- **R5**: WHEN un usuario de monitoreo entra a `/bitacora` THE SYSTEM SHALL mantener la guarda de grupo `monitoreo`, mostrar el destino «Bitácora» (ícono `BookOpen` de Lucide) en el riel y barra inferior de `MarcoApp` (y nunca en el menú de `_cliente`), y consultar `GET /api/v2/bitacora` con el cliente tipado `web/src/lib/api/cliente.ts` (nunca `fetch` manual).
- **R6**: WHEN se renderiza `/bitacora` THE SYSTEM SHALL mostrar `EncabezadoPagina` con miga «OPERACIÓN / BITÁCORA», título `h1` «Bitácora» y el buscador global ⌘K / Ctrl K (reusado de `pantalla-inicio`), sin selector de rol, sin botón «Nuevo viaje» y sin botón «Añadir nota» en esta vista de solo lectura.
- **R7**: WHEN se renderiza la barra de filtros de `/bitacora` THE SYSTEM SHALL ofrecer controles de `Campo` para fecha (`desde`, `hasta`), `folio`, `cliente`, `usuario` y `tipo` sincronizados con los parámetros de búsqueda de la URL, junto con un `Boton` (variante `borde`) «Limpiar filtros» cuando haya algún filtro activo.

### Tabla de eventos, detalle de cambios y paginación

- **R8**: WHEN `GET /api/v2/bitacora` devuelve eventos THE SYSTEM SHALL dibujarlos en `Tabla` (reusada de `pantalla-despacho`) con encabezado en `tarjeta`, separadores `separador` y columnas:
  - «Hora»: `instante` formateado en `America/Mexico_City` con `tabular-nums`;
  - «Folio»: `EnlaceBoton` (variante `enlace`) con el `folio` hacia el detalle del viaje cuando `viaje_id` existe, o «—» cuando no hay viaje asociado;
  - «Cliente»: `cliente_nombre` (o «—» si no aplica);
  - «Evento»: etiqueta legible de `accion`, `tramo_numero` si existe y `regla_proponente` si una regla propuso el cambio, y el nombre de la cuenta afectada si el evento es de un usuario (`entidad_nombre`; enmienda técnica del leader, 2026-12-16);
  - «Usuario»: `Avatar` de iniciales y `actor_nombre`;
  - «Cambios»: resumen legible de `antes`, `despues` y `motivo`, escapando todo texto literalmente (sin interpretar HTML).
- **R9**: WHEN `total` es mayor que los eventos mostrados en `/bitacora` THE SYSTEM SHALL ofrecer paginación («Página anterior» / «Página siguiente» o «Mostrar más») sincronizada con `pagina` en la URL, y mostrar el conteo `"{total} eventos"`.

### Estados de pantalla, texto largo, rendimiento y verificación

- **R10**: WHILE `GET /api/v2/bitacora` está cargando inicialmente THE SYSTEM SHALL mostrar `Esqueleto` (reusado de `pantalla-inicio`) reservando el espacio de los filtros y de `Tabla` sin saltos de layout.
- **R11**: WHILE la consulta devuelve 0 eventos sin filtros activos THE SYSTEM SHALL mostrar `Vacio` con «Aún no hay eventos registrados en la bitácora.»; y WHILE los filtros activos no devuelven resultados THE SYSTEM SHALL mostrar `Vacio` con «No hay eventos que coincidan con estos filtros.» y el botón «Limpiar filtros».
- **R12**: IF `GET /api/v2/bitacora` falla por error de red o respuesta distinta de 401/403 THE SYSTEM SHALL mostrar un `Aviso` de error (`role="alert"`) con «No pudimos cargar la bitácora. Revisa tu conexión o vuelve a intentarlo.» y un `Boton` «Reintentar».
- **R13**: WHILE un texto de `antes`, `despues`, `motivo` o `actor_nombre` es largo THE SYSTEM SHALL partirlo en líneas sin truncarlo con «…» ni desbordar horizontalmente (`visual-direction` §6 y §8); `Tabla` usará desplazamiento horizontal interno en pantallas angostas (`< 768 px`).
- **R14**: WHEN se aplica la migración de índices sobre `bitacora_eventos` THE SYSTEM SHALL crear los índices necesarios para los filtros de R4 (`instante`, `cliente_id`, `actor_id`, `accion`, `folio`), justificados con `EXPLAIN` en `db/migrations/README.md`.
- **R15**: WHEN se verifica `/bitacora` a 1440 px y 390 px con Playwright (reusado de `pantalla-inicio`) THE SYSTEM SHALL comprobar la equivalencia estructural con `docs/referencia/capturas/11-bitacora.webp`, contraste AA con axe, ausencia de desbordamiento horizontal de página, objetivos de 44 × 44 px y uso exclusivo de tokens y componentes de `web/src/lib/ui/`, guardando las capturas como artefacto para el reviewer (C11).

## Fuera de alcance

- Crear, editar o borrar eventos o notas manuales desde `/bitacora` (`migracion-escritura-monitoreo` R8–R9; las notas viven en el detalle del viaje).
- Exportar la bitácora a CSV/PDF (`migracion-importar-informes`).
- Selector de vista «Monitoreo / Vista cliente» y botón «Nuevo viaje» (`docs/visual-direction.md` §9, `docs/product.md` §6).
- Actualización automática por SSE en `/bitacora` (el usuario refresca o cambia filtros; puede añadirse después si se solicita).

## Decisiones (2026-12-16)

1. **Decidido el 2026-12-16** (recomendación aceptada, `progress/preguntas-negocio.md` N14): la Bitácora global incluye también eventos administrativos sin `viaje_id`, mostrando «—» en Folio.
2. **Decidido el 2026-12-16** (recomendación aceptada, `progress/preguntas-negocio.md` Técnicas): se omite el botón «Añadir nota» en `/bitacora` (solo lectura; las notas se añaden dentro del detalle del viaje).
3. **Decidido el 2026-12-16** (recomendación aceptada, `progress/preguntas-negocio.md` N5): `admin` y `monitorista` ven exactamente los mismos eventos y campos en `/bitacora`.

## Aprobación

- [x] Aprobado por humano (fecha: 2026-12-16) — aprobada por el leader con la aprobación general del humano del 2026-12-16 (AGENTS.md §3): las preguntas quedaron decididas con la recomendación de `progress/preguntas-negocio.md`
- [x] Enmienda técnica del 2026-12-16 (código `sin_permiso` de R1) aprobada por el leader con la aprobación general del humano del 2026-12-16 (AGENTS.md §3)
