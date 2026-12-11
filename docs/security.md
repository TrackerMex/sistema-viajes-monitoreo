---
tags: [harness, security]
---

# Seguridad — tracker

> Lo usan el `reviewer` (checkpoint C8 de [[../CHECKPOINTS|CHECKPOINTS]]) y la
> skill `security-vuln-patch`. Mantenlo corto y verdadero.

## Exposición

Igual que `exposure` en `.claude/stack-profile.md`: `public` (internet,
indexable) o `internal` (uso propio o red privada). Cambia qué controles son
obligatorios abajo.

Exposición actual: `internal`, más una superficie pública sin sesión
(`/s/{token}`, enlace de seguimiento). El servidor está en internet, así que
cabeceras, HTTPS y límites de peticiones se tratan como **obligatorios**
aunque la exposición sea `internal`.

## Entradas externas

Todo lo que entra desde fuera del proceso y hay que validar en el borde
(`api/src/routes/`, ver [[architecture]]).

Todas las rutas `/api/v2/…` piden sesión salvo dos públicas:
`POST /api/v2/auth/login` y `GET /api/v2/salud`.

| Entrada | Tipo | Validación | Autorización |
|---|---|---|---|
| `GET /api/v2/salud` | endpoint público (`migracion-preparacion`) | sin parámetros ni cuerpo; solo GET (otro método: 405); respuesta fija `{"estado":"ok","base":"ok"}`, o 503 `base_no_disponible` sin detalles internos si Postgres no contesta en 2 s (R9, R10) | pública, sin sesión |
| `POST /api/v2/auth/login` | endpoint | serde + validator; límite de intentos por IP y por correo | pública |
| Demás rutas de monitoreo (`/api/v2/…`) | endpoint | serde + validator; horarios y estados en `domain` | sesión + rol `admin`/`monitorista` |
| Demás rutas de cliente (`/api/v2/…`) | endpoint | serde + validator; columnas permitidas por rol en `domain/roles.rs` | sesión + rol cliente + filtro por `usuario_clientes` + RLS |
| Variables de arranque (`DATABASE_URL`, `API_ADDR`, `RUST_LOG`) | configuración | `api/src/config.rs`: obligatorias presentes y no vacías; `DATABASE_URL` con esquema `postgres://` válido; `API_ADDR` como IP:puerto; el error nombra la variable sin mostrar su valor y la API no arranca (R11) | quien despliega (Dokploy) |
| `GET /s/{token}` | endpoint público | token de 32 bytes aleatorios; vencimiento; revocación; límite de peticiones | ninguna (solo lo que el enlace permite) |
| Importar programación (Excel) | archivo | tamaño máximo, tipo, filas validadas una por una con errores por fila | `admin` |
| Posiciones GPS del proveedor | webhook o API | firma o token del proveedor; coordenadas dentro de rango | servicio (por definir en `mapa-en-vivo`) |
| Base MariaDB legacy (importador) | origen de datos | conteos y sumas por tabla; tipos convertidos explícitamente | credencial de solo lectura |

## Controles mínimos

| Control | `internal` | `public` |
|---|---|---|
| Validación de entrada en el borde, con test de rechazo | obligatorio | obligatorio |
| Autorización por operación, con test de acceso denegado | obligatorio | obligatorio |
| Secretos solo en variables de entorno, nunca en el repo | obligatorio | obligatorio |
| Auditoría de dependencias (`AUDIT_CMD` en `init.config.sh`) | recomendado | obligatorio |
| Errores sin trazas ni detalles internos hacia el cliente | recomendado | obligatorio |
| Cabeceras HTTP de seguridad, HTTPS y límites de peticiones | opcional | obligatorio |

Controles propios de este proyecto (de `docs/PLAN.md` §7), todos obligatorios:

- [ ] CORS con lista blanca de dominios (la web se sirve desde el mismo origen; la lista cubre solo lo necesario).
- [ ] Sesión en cookie httpOnly + Secure + SameSite=Strict; token CSRF en POST, PUT, PATCH y DELETE.
- [ ] argon2id para contraseñas; las bcrypt `$2y$` de PHP se verifican y se rehashean al entrar (en columna aparte hasta `migracion-corte`).
- [ ] Filtro por cliente en cada consulta de un rol cliente **y** RLS en Postgres como segunda barrera, con pruebas por rol.
- [ ] El servidor rechaza (403) escrituras de reales, GPS, incidencias u `operador_monitoreo` de un rol cliente.
- [ ] Límite de intentos en login y de peticiones en el enlace público.
- [ ] Nada de SQL armado con texto.
- [ ] Toda escritura registra un evento en `bitacora_eventos` (quién, cuándo, antes, después, regla).
- [ ] Enlace público: token de 128 bits o más, vencimiento, revocable, sin IDs internos ni datos del operador por defecto.
- [ ] Secretos solo en variables de entorno de Dokploy; `cargo audit` y `pnpm audit` en CI.
- [ ] Cabeceras: CSP estricta, HSTS, X-Content-Type-Options, Referrer-Policy.

Fuera de este repo (sistemas legacy, mientras convivan): cerrar el CORS `*` de
la Bitácora, confirmar que `api/test.php` del Planificador ya no está
expuesto en producción y subir PHP 8.2.35 → 8.2.36 (y a 8.3 o 8.4 antes del
31-12-2026, cuando 8.2 deja de recibir parches de seguridad).

## Dependencias de legacy/

Decisión del humano (2026-12-11): la auditoría de las dependencias PHP de
`legacy/` (composer) **avisa y no bloquea**.

- **En cada PR** (`./init.sh`, `AUDIT_CMD` en `init.config.sh`) se audita solo
  lo propio, y bloquea: `cargo audit` sobre `api/Cargo.lock` y `pnpm audit`
  sobre el `pnpm-lock.yaml` de la raíz (cubre `web/`). `legacy/` no se audita.
- **Cada lunes** el job `audit` de `.github/workflows/harness.yml` corre esa
  misma auditoría (falla por `api/` o `web/`) y además `scripts/audit-deps`
  sobre `legacy/bitacora` y `legacy/planificador`, que solo deja un aviso en el
  resumen de GitHub.
- Los arreglos van en los repos originales (TrackerMex/Bitacora y
  AlexisSM377/planificador-flotas): aquí `legacy/` es de solo lectura.
- Estado conocido (revisión 1 de `migracion-preparacion`, consulta a OSV del
  2026-12-11): `legacy/planificador/composer.lock` tiene 19 avisos, 3 HIGH
  (`guzzlehttp/guzzle` 7.10.0: GHSA-v5mv-p594-2x33; `phpseclib/phpseclib`
  3.0.48: GHSA-3qpq-r242-jqj7 y GHSA-94g3-g5v7-q4jg).

## Riesgos aceptados

Solo los acepta un humano, siempre con fecha de revisión. `./init.sh` avisa
cuando una fecha vence y bloquea la entrega hasta revisarla. Formato de la
fecha: `revisar: AAAA-MM-DD`.

En la primera columna pon **todos** los IDs con los que el auditor muestra el
aviso (`GHSA-…`, `CVE-…`, `PYSEC-…`, `RUSTSEC-…`, `GO-…`). `scripts/audit-deps`
solo deja pasar un fallo si todos los IDs de la salida están en una fila con la
revisión vigente; si falta alguno, lo lista.

`AUDIT_CMD` de tracker llama a `cargo audit` y `pnpm audit` directamente (ver
«Dependencias de legacy/»), así que un riesgo aceptado de `api/` o `web/`
necesita, además de su fila aquí, el ID en la lista de ignorados de su
auditor: `[advisories] ignore` de `.cargo/audit.toml` o
`auditConfig.ignoreGhsas` de `pnpm-workspace.yaml`.

| Aviso (CVE/GHSA) o área | Paquete o módulo | Motivo | Mitigación aplicada | Aprobado por | Revisión |
|---|---|---|---|---|---|
