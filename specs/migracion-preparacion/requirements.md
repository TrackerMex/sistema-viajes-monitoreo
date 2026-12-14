---
feature: "migracion-preparacion"
status: approved     # draft | approved
tags: [harness, spec]
---

# Requisitos — [[migracion-preparacion]]

> Notación EARS. Cada requisito tiene id único R<n>, inmutable una vez aprobado.
> Ver [[design]] para las decisiones técnicas y [[../../docs/architecture|architecture]]
> para las reglas de arquitectura que la implementación debe respetar.
> Usa el vocabulario y las reglas de [[../../docs/product|product]].
> Contexto: `docs/stack.md` §5 y §6.2, `docs/PLAN.md` §4 (Fase 0), `docs/PROMPTS.md` (Fase 0).

Esta feature no tiene interfaz de usuario: la web solo queda armada y probada,
sin pantallas (llegan con `sistema-de-diseno`).

## Requisitos funcionales

### Esquema en PostgreSQL

- **R1**: WHEN se aplican las migraciones de `db/migrations/` sobre una base PostgreSQL vacía THE SYSTEM SHALL crear cada tabla y cada columna que existe en la MariaDB de desarrollo (`legacy/bitacora/docker/db/01_schema.sql` de la rama `feat/paginacion-notificaciones`), con los mismos nombres, claves primarias, claves únicas y claves foráneas (incluido su `ON DELETE`).
- **R2**: WHEN se aplican las migraciones THE SYSTEM SHALL traducir los tipos según la tabla de [[design]] (ENUM → tipo enum con los mismos valores, `TINYINT(1)` → `boolean`, `DATETIME`/`TIMESTAMP` → `timestamptz`, `JSON` → `jsonb`, `AUTO_INCREMENT` → `identity`), de modo que cada columna de R1 acepte los valores del seed legacy.
- **R3**: WHEN se actualiza una fila de una tabla cuya columna `updated_at` tenía `ON UPDATE CURRENT_TIMESTAMP` en MariaDB THE SYSTEM SHALL poner `updated_at` a la hora de la actualización.
- **R4**: WHERE el código PHP de `legacy/` escribe o lee una tabla o columna que no está en `01_schema.sql` (al menos la tabla `operadores` y la columna `unidades.operador_id`) THE SYSTEM SHALL incluirla en las migraciones, y la lista de esas diferencias con el archivo y la línea PHP de donde sale cada una queda en `db/migrations/README.md`. Si el equipo entrega un volcado solo de estructura de producción, ese volcado manda sobre lo deducido del código **(supuesto: el volcado puede no estar disponible)**.
- **R5**: WHEN se aplican las migraciones THE SYSTEM SHALL crear la tabla `operadores` con `id`, `cliente_id` (FK a `clientes`), `nombre`, `telefonos`, `activo` (por defecto verdadero), `created_at` y `updated_at`.
- **R6**: WHEN se aplican las migraciones THE SYSTEM SHALL dejar habilitada la extensión PostGIS.
- **R7**: WHERE una columna de texto se busca o es única sin distinguir mayúsculas ni acentos en MariaDB (`utf8mb4_unicode_ci`), como `usuarios.email`, THE SYSTEM SHALL compararla igual en PostgreSQL (dos correos que solo difieren en mayúsculas chocan en la clave única).

### Entorno de desarrollo

- **R8**: WHEN se ejecuta `docker compose -f compose.dev.yml up -d db legacy-db` THE SYSTEM SHALL levantar PostgreSQL 18 + PostGIS 3.7 con las migraciones aplicadas y MariaDB 11.8.6 con `01_schema.sql` y `02_seed.sql` de `legacy/bitacora`, y las dos bases deben reportar estado sano en su healthcheck.

### API
  - _Modificado por `migracion-esquema-produccion` (aprobada el 2026-12-14): `legacy-db` pasa de `mariadb:11.8.6` a `mariadb:12.3.4`, la versión de producción (su R15)._

- **R9**: WHEN se pide `GET /api/v2/salud` y PostgreSQL responde THE SYSTEM SHALL responder 200 con `{"estado":"ok","base":"ok"}`.
- **R10**: IF PostgreSQL no responde en 2 segundos THEN THE SYSTEM SHALL responder a `GET /api/v2/salud` con 503 y `{"error":{"code":"base_no_disponible","message":"La base de datos no responde."}}`, sin detalles internos.
- **R11**: IF falta una variable de entorno obligatoria al arrancar (como `DATABASE_URL`) THEN THE SYSTEM SHALL terminar con código distinto de cero y un mensaje que nombre la variable faltante.

### Web

- **R12**: WHEN se formatea una fecha y hora guardada como `timestamptz` para mostrarla THE SYSTEM SHALL mostrarla en `America/Mexico_City` (por ejemplo, `2026-12-11T15:30:00Z` se muestra como 11/12/2026 09:30).

### Calidad y CI

- **R13**: WHEN se ejecuta `./init.sh` THE SYSTEM SHALL instalar, compilar, probar, revisar el lint, los tipos y el formato de `api/` y de `web/`, y terminar en verde.
- **R14**: WHEN se abre un PR o se hace push a `main` THE SYSTEM SHALL ejecutar en GitHub Actions lo mismo que R13 con las dos bases como servicios, además de `cargo audit` y `pnpm audit`.

## Entregables sin requisito EARS (los revisa el reviewer)

- Línea base de `docs/stack.md` §6.3 medida contra los PHP levantados en Docker, con el método anotado.
- `.env.example` y la tabla de variables de `docs/conventions.md` con las variables nuevas.
- Comandos reales en `init.config.sh` y `AGENTS.md` §9.4 actualizado si algo cambió.

## Fuera de alcance

- Login, roles, sesión y RLS (`migracion-auth-roles`).
- Importar datos de MariaDB a PostgreSQL (`migracion-importador`): aquí PostgreSQL queda vacío.
- Cualquier endpoint de negocio y cualquier pantalla.
- Dockerfile de producción, despliegue en Dokploy y servir `web/dist` desde el binario (`migracion-convivencia-lectura`).
- Tablas nuevas que no existen en legacy (`bitacora_eventos`, reglas, `posiciones_gps`…): llegan con la feature que las usa.

## Aprobación

- [x] Aprobado por humano (fecha: 2026-12-11) ← aprobado por Francisco en el chat de Claude Code («aprobado, sigue con las skills y la implementación»); la casilla la marcó el leader a su pedido

Al aprobar: marca la casilla con la fecha y cambia `status: draft` por `status: approved` en el frontmatter.
