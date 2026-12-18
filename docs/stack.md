---
status: approved    # pending | proposed | approved | kept | completed (migracion terminada: ver §6.6)
mode: existing      # idea (desde cero) | existing (proyecto con base) | migration (migrar a un stack elegido)
fingerprint: 3857434259  # bash scripts/detect-stack --fingerprint
updated: 2026-12-11
tags: [harness, stack]
---

# Decisión de stack — tracker

> Lo mantiene la skill `harness-stack-advisor` (Modo C, migración dirigida). El
> destino lo eligió el equipo; este documento no reabre la decisión, la valida y
> prepara el camino. Ninguna feature pasa a `in_progress` mientras el estado sea
> `proposed`.
>
> Harness aplicado desde `AlexisSM377/harness-ssd-template` @ `fc0e258`.

## 1. Contexto

- **Idea:** una sola app para el centro de monitoreo y los clientes de TRACKER MEXICO GPS, que reemplaza a Bitácora y Planificador (ver `docs/product.md`).
- **Exposición:** `internal` (paneles con sesión) más un enlace público por viaje, que no se indexa.
- **Escala esperada:** decenas de usuarios internos simultáneos y cientos de usuarios cliente. Los volúmenes de viajes y tramos se miden en `migracion-preparacion` **(supuesto: miles de viajes al mes)**. Las posiciones GPS son el dato que más crece: una por unidad cada pocos minutos.
- **Equipo:** pocas personas con experiencia en PHP y JavaScript sin framework **(supuesto)**. El trabajo se apoya en agentes de IA con este harness.
- **Restricciones:**
  - Producción sigue funcionando durante toda la migración.
  - La base de producción es MariaDB 12.3.4 en Hostinger compartido, sin binlog: `u558294948_bitacora_dev` (el nombre dice dev, pero es la que usan las apps: confirmado por el humano el 2026-12-14). Su volcado de ese día (estructura y datos reales; no se guarda en el repo) se analizó en `progress/explore_dump-bitacora-dev.md`. Antes se creía que era `u558294948_main` con 11.8.6.
  - El mapa depende del proveedor GPS.
  - Despliegue en Dokploy.
- **Migración:**
  - **De:** PHP 8.2 (Apache, mysqli) + JavaScript sin framework en un solo `index.html` (Tailwind CDN, Chart.js, dayjs, SheetJS, jsPDF) + MariaDB 12.3.
  - **A:** Rust (Axum + SQLx) + React (Vite + TanStack) + PostgreSQL 18 con PostGIS.
  - **Motivo:** una sola API con la regla de oro aplicada en un lugar; quitar la lógica duplicada; seguridad (sesión httpOnly, CORS con lista blanca, RLS); mapa y ETA (PostGIS); tiempo real (SSE).
  - **Queda fuera:** reescribir la lógica de negocio con otras reglas. Primero paridad, después lo nuevo.
  - **Tiempo sin servicio tolerado:** cero para lectura; una ventana corta y anunciada para el corte de escrituras.
  - **¿Pueden convivir?** Sí, en lectura: la app nueva lee una copia importada mientras PHP escribe.
- **Supuestos:** los marcados en el texto. El tamaño de la base de producción define cada cuánto se refresca la copia.

## 2. Stack actual

`bash scripts/detect-stack --report` en este monorepo ve solo lo que hay en `legacy/` (submódulos de solo lectura):

| Pieza | Bitácora (`legacy/bitacora` @ `e642ebd`) | Planificador (`legacy/planificador` @ `9589aa6`) |
|---|---|---|
| Runtime | PHP 8.2.35 + Apache (`php:8.2.35-apache`) | PHP 8.2.35 + Apache |
| Datos | mysqli contra MariaDB 12.3.4 | mysqli contra la misma base |
| Frontend | `src/index.html` (unas 25,600 líneas), Tailwind CDN, Chart.js, dayjs, SheetJS, jsPDF | `src/index.html` (unas 7,700 líneas) |
| Integraciones | Google Sheets (respaldo), webhooks de Make, Sentry | Google Sheets |
| Despliegue | Docker en Dokploy | guías para Hostinger |

## 3. Diagnóstico

| Área | Estado actual | Problema o riesgo | Recomendación | Impacto | Esfuerzo | Tipo |
|---|---|---|---|---|---|---|
| Runtime PHP | 8.2.35 | **PHP 8.2 deja de recibir parches de seguridad el 31-12-2026** (php.net/supported-versions). Ya salió 8.2.36 (de seguridad) y los legacy no la tienen | En los repos legacy: subir a 8.2.36 ya y planear 8.3 o 8.4 mientras dure la convivencia | alto | bajo | conservar y endurecer (fuera de este repo) |
| Lógica duplicada | `actualizar_tramo`, `completar_tramo`, incidencias, GPS y solicitudes de edición en las dos APIs | cada regla se cambia dos veces | una sola API | alto | alto | migrar |
| Roles | `editor` es monitoreo en uno y cliente en otro | permisos ambiguos | `admin`, `monitorista`, `cliente_editor`, `cliente_lector` | alto | medio | migrar |
| CORS | `Access-Control-Allow-Origin: *` en 24 archivos PHP | superficie innecesaria | lista blanca ya en PHP y en la API nueva | medio | bajo | conservar y endurecer + migrar |
| Sesión | token en `localStorage` y en una cookie escrita por JS | lo lee un XSS | cookie httpOnly + Secure + SameSite=Strict + CSRF | alto | medio | migrar |
| Esquema | `operadores` no está en el esquema de desarrollo | desarrollo distinto de producción | esquema único en `db/migrations/` | medio | bajo | migrar |
| Coordenadas | origen, carga y destino son texto; `gps_estado` es TEXT | sin mapa ni ETA | `ubicaciones` y `posiciones_gps` con PostGIS | alto | alto | migrar |
| Base | MariaDB en hosting compartido | sin binlog ni réplica; respaldos del proveedor | PostgreSQL en Dokploy con respaldos propios | medio | alto | migrar |
| Frontend | archivos únicos enormes con CDN | difícil de mantener y de probar | SPA con componentes y pruebas | alto | alto | migrar |

**Señales de alerta del destino** (`criteria.md`), con evidencia:

- **Crates 0.x como base:**
  - Las versiones verificadas el 2026-12-11: `axum` 0.8.9, `sqlx` 0.9.1, `tower-http` 0.7.1, `tracing` 0.1.44.
  - En Rust, 0.x es la convención de crates estables y muy usados: el cambio de minor equivale a un mayor. Axum, tower-http y tracing los mantiene la organización tokio-rs.
  - Mitigación: versiones fijadas en `Cargo.lock`, actualizaciones de minor como feature propia y el SQL encapsulado en `api/src/db/`.
  - **Alternativa en la misma dirección**, si no se acepta: `tokio-postgres` + `deadpool-postgres` en lugar de SQLx. Se pierde la verificación de consultas al compilar.
- **SQLx lo mantiene un equipo pequeño.** Mitigación: la misma de arriba; el acceso a datos queda detrás de `api/src/db/`.
- **Rust exige toolchain nativo.** Instalado con `rustup` de Debian (1.27.1, toolchain 1.100.1). En CI y Docker se usa la imagen oficial con la versión fijada en `api/rust-toolchain.toml`.

## 4. Opciones evaluadas

Notas de 0 a 5; criterios y pesos en `.claude/skills/harness-stack-advisor/criteria.md`. «Actual» = PHP + JS sin framework + MariaDB. «Destino» = la decisión del equipo.

| Criterio (peso) | Actual | Destino |
|---|---|---|
| Estabilidad (20) | 3 (PHP 8.2 sale de soporte en 20 días) | 4 (crates 0.x justificados arriba) |
| Mantenimiento y ecosistema (15) | 2 | 4 |
| Instalación sin fricción (15) | 4 | 3 (compilación de Rust, `sqlx prepare`) |
| Escalabilidad (15) | 2 | 5 |
| Rendimiento y optimización (15) | 3 | 5 |
| Adecuación (10) | 2 (sin mapa ni tiempo real) | 5 (PostGIS, SSE, una sola API) |
| Seguridad (10) | 2 | 5 |
| **Total (sobre 100)** | **53** | **87** |

El destino no tiene notas por debajo de 2 en Estabilidad ni en Instalación: se sigue sin proponer alternativas que no se pidieron.

## 5. Decisión propuesta

Versiones verificadas el 2026-12-11 (crates.io, registro de npm, Docker Hub). Se fijan exactas al crear cada manifiesto.

| Capa | Elección | Versión | Por qué |
|---|---|---|---|
| Lenguaje y runtime (API) | Rust estable | 1.100.1, fijado en `api/rust-toolchain.toml` | un binario, poca memoria, sin intérprete |
| Framework HTTP | Axum + Tokio + tower-http | 0.8.9 · 1.54.1 · 0.7.1 | sin `unsafe` propio, ecosistema Tower (CORS, límites, compresión, trazas) |
| Acceso a datos | SQLx (driver postgres; `sqlx migrate`) | 0.9.1 | consultas verificadas contra la base al compilar |
| Lectura de MariaDB (importador) | SQLx con el driver mysql, con consultas en tiempo de ejecución (sin macros: no hay base que verificar en CI). Dependencia normal desde `migracion-importador` | 0.9.1 | un solo cliente SQL para las dos bases |
| Autenticación | **Clerk** (servicio), plan **Pro** (25 USD/mes; decisión del humano del 2026-12-15): `@clerk/react` (no `@clerk/clerk-react`, deprecado) y `@clerk/localizations` (`es-MX`) en la web; la API verifica el token de sesión de Clerk con sus llaves públicas (JWKS en caché, `jsonwebtoken` sin features por defecto y con `rust_crypto`), sin SDK de Rust. Usuarios de MariaDB importados a Clerk con su hash bcrypt (`tracker-api clerk`) | `@clerk/react` 6.22.1 · `@clerk/localizations` 4.29.5 · `jsonwebtoken` 12.0.0 (fijadas en `migracion-auth-roles`) | recuperación de contraseña y protección de login ya hechos; el doble factor, la sesión configurable y el baneo de usuarios **solo vienen en Pro** (Hobby, gratis hasta 50 000 usuarios, no los trae y fija la sesión en 7 días). Doble factor obligatorio para `admin` y `monitorista`. Decisión del humano del 2026-12-14. **Clerk solo autentica**: roles, clientes (`usuario_clientes`), regla de oro y RLS siguen en PostgreSQL |
| Contrato | `utoipa` (OpenAPI) → `openapi-typescript` + `openapi-fetch` | 6.0.0 → 7.13.0 + 0.17.0 | tipos de la web generados desde la API |
| Validación | `serde` + `validator` | 1.0.230 · 0.21.0 | entradas tipadas, sin SQL armado con texto |
| Errores y trazas | `tracing` + `tracing-subscriber` (feature `env-filter`) + `sentry` / `@sentry/react` | 0.1.44 · 0.3.23 · 0.49.6 / 11.27.0 | Sentry ya se usa en Bitácora; `tracing-subscriber` imprime las trazas según `RUST_LOG` |
| Excel (Fase de importar) | `calamine` (sin funciones por defecto) | 0.40.0 | leer la programación en Excel en el servidor, en un proceso aparte vigilado (`api/src/excel/`): el paquete se revisa antes con `zip` y `quick-xml` (abajo). Se descartó leer el libro en el navegador o confiar en filas JSON (el cliente podría omitir filas, fórmulas o columnas; design §Alternativas) y SheetJS en el navegador (stack §«Descartadas») |
| Paquete y XML del libro (`migracion-importar-informes`) | `zip` (solo `deflate`) + `quick-xml` (rasgo `encoding`) | 9.9.0 · 0.42.0 | `zip` abre el paquete `.xlsx` para contar entradas y tamaños y rechazar macros y vínculos antes de leer (`api/src/excel/paquete.rs`); `quick-xml` lee las partes XML para detectar fórmulas, constantes y referencias externas. En las mismas versiones y rasgos que ya trae calamine: no agregan crates nuevos al grafo |
| Firma de ruta (`migracion-importar-informes`, R16) | `sha1` | 0.11.0 | la huella SHA-1 de la etiqueta de la firma de ruta que genera el PHP al aplicar un lote (`api/src/casos/importaciones/aplicar.rs`); el mismo algoritmo que usa el catálogo del PHP, por eso no SHA-256 |
| Recepción del libro y proceso lector | `axum` con el rasgo `multipart`; `tokio` con el rasgo `process` | =0.8.9 · =1.54.1 | `multipart` recibe el `.xlsx` acotado en las rutas de importación; `process` lanza y vigila el proceso lector aparte. Rasgos sobre crates que ya estaban, sin dependencias nuevas |
| PDF de los informes (`migracion-importar-informes`) | `krilla` sin funciones por defecto + `skrifa`, e Inter 4.1 en `.ttf` estática (`rsms/inter`, licencia SIL OFL 1.1) dentro de `api/` | 0.8.2 · 0.42.1 | PDF en el servidor sin navegador: 5 000 filas en 1.1 s y 15 MiB, texto que se copia y solo los caracteres usados de la fuente. Se prefirió a `printpdf` 0.13.2, que trae una licencia MPL-2.0 y piezas de un marco de interfaces. Agrega BSD-2-Clause a `api/deny.toml`. Probado el 2026-12-16 (`progress/migracion-importar-informes/sonda-pdf.md`); decisión del leader con la aprobación general del humano del 2026-12-16. Uso en `api/src/pdf.rs`: `krilla` sin `simple-text` (solo texto y geometría, sin operadores concatenados, acciones, enlaces ni recursos remotos) y los glifos se dibujan con `skrifa` sobre la Inter 4.1 estática versionada en `api/assets/` (SHA-256 verificado en la sonda; su licencia OFL va al lado). Un carácter que la fuente no tiene se dibuja como «?» y el PDF lo declara al final (enmienda técnica del leader, 2026-12-17). Límites del diseño §9: 10 000 filas, 500 páginas, 25 MiB y 30 s por archivo, con una sola plaza de archivo compartida (429 si hay otro en proceso) |
| Base de datos | PostgreSQL + PostGIS | 18 + 3.7 (`postgis/postgis:18-3.7`) | `timestamptz`, RLS, índices parciales, geografía. Se elige 18 sobre 19 (ya publicada) por un año más de parches; soporte hasta nov-2030 |
| Base origen (solo hasta el corte) | MariaDB | 12.3.4 (`mariadb:12.3.4`), la versión de producción, en `legacy-db` de desarrollo, en `legacy-db-fixtures` y en el CI desde `migracion-esquema-produccion` (R15). La estructura de producción, sin filas, está en `db/dev/produccion/estructura.sql` | seed legacy para paridad e importador; estructura de producción para las pruebas de alineación |
| Gestor de paquetes | pnpm, con Node 26.14.0 (`.nvmrc`) | 12.26.0 (`packageManager` en el `package.json` de la raíz, que es el workspace con `web`) | regla del harness |
| Web | React + Vite | 19.3.1 · 8.4.2 | ecosistema de mapa, tablas y formularios; skills revisadas en el harness |
| Rutas y datos | TanStack Router (+ `@tanstack/router-plugin`) · TanStack Query | 1.171.0 (plugin 1.170.1) · 5.108.7 | rutas y filtros tipados en la URL; caché que los eventos SSE invalidan. El plugin no publicó una 1.171.0: la 1.170.1 es la última y declara `@tanstack/react-router ^1.171.0` |
| Tablas y formularios | TanStack Table · TanStack Form + Zod | 9.3.1 · 1.33.6 + 4.6.7 | Despacho, papelera, listados paginados; Planificar viaje |
| Estilos | Tailwind CSS (`@tailwindcss/vite`) | 4.3.5 | tokens de `docs/visual-direction.md` en `@theme` |
| Componentes de interfaz | **shadcn/ui** (decisión del humano del 2026-12-15): el CLI `shadcn` copia el código de cada componente a `web/src/lib/ui/shadcn/`. El proyecto adapta el código de Base UI a los tokens de Tracker | Desarrollo: `shadcn` 4.24.1 y `@testing-library/user-event` 14.6.15 (MIT). Aplicación: `@base-ui/react` 1.9.0 (MIT), `class-variance-authority` 0.7.1 (Apache-2.0), `clsx` 2.1.1 (MIT), `tailwind-merge` 3.7.3 (MIT), `lucide-react` 1.92.0 (ISC) y `@fontsource-variable/inter` 5.3.2 (OFL-1.1) | no hacer los componentes desde cero; accesibilidad de teclado y lector de pantalla probada. Reglas: el CLI es devDependency fijada y se corre con `pnpm exec shadcn` desde `web/` (nunca `npx` ni `@latest`); solo el registro oficial `@shadcn` (los de la comunidad se revisan como una dependencia); sin `shadcn mcp init`; sin `--overwrite` sin revisar el diff; el tema mapea las variables de shadcn a los tokens de `docs/visual-direction.md` y cumple sus reglas (44×44, foco, estados con texto). Skill `shadcn` instalada con parche (`.claude/stack-profile.md`) |
| Mapa | MapLibre GL JS + OpenFreeMap | 6.22.0 | sin API key; marcadores fuera del estado de React |
| Lenguaje (web) | TypeScript estricto | 7.0.2 | — |
| Tests (unitarios / e2e) | `cargo test` + pruebas de integración contra Postgres; Vitest + Testing Library; Playwright + `@axe-core/playwright` | — · 5.1.2 + 16.3.3 · 1.66.0 + 4.14.1 | paridad, aislamiento por cliente y pantallas |
| Lint y formato | `clippy -D warnings` + `rustfmt`; oxlint + oxfmt | toolchain · 1.97.0 + 0.82.0 | oxfmt es el formateador del harness |
| Tiempo real | Server-Sent Events desde Axum | — | un tablero que solo recibe cambios |
| Despliegue | una imagen Docker (binario Rust + `web/dist`) en Dokploy; Postgres de Dokploy con respaldos | — | — |
| CI | GitHub Actions (`.github/workflows/harness.yml`) | — | `./init.sh` completo más `cargo audit` y `pnpm audit`, que bloquean; antes, zizmor, gitleaks y cargo-deny, que también bloquean; `legacy/` se audita cada semana y solo avisa (`docs/security.md`) |
| Acompañantes (añadidos en `migracion-preparacion`) | `@vitejs/plugin-react` · `@types/react` · `@types/react-dom`; `tower` (feature `util`, pruebas de la API) | 6.3.1 · 19.3.3 · 19.3.0; 0.5.3 | JSX y fast refresh en Vite 8; tipos de React; `oneshot` sobre el router en las pruebas (ya es dependencia de axum). El driver mysql de SQLx pasó a dependencia normal en `migracion-importador`, que también agrega `serde_json` 1.0.157 como dependencia directa (reporte JSON del importador; ya estaba en `Cargo.lock` por axum y sqlx) |
| Dependencias de desarrollo de `api/` (añadidas en `migracion-inventario-legacy`) | `sha2` (sin features por defecto) · `regex-automata` | 0.11.3 · 0.4.19 | huellas sha256 de los PHP de `legacy/` y de las fotografías; expresiones regulares de las pruebas del inventario. Ya estaban en `Cargo.lock` como dependencias de otras: no agregan crates |
| Herramientas de desarrollo y CI | `sqlx-cli` (en la imagen `db/dev`, construida con `rust:1.100.1-slim-trixie`) · `cargo-audit` · `cargo-deny` · `gitleaks` · `zizmor` | 0.9.1 · 0.23.0 · 0.22.3 · 8.30.1 · 1.33.1 | aplicar las migraciones al levantar la base de desarrollo; auditoría de `api/`; licencias, duplicados y orígenes de `api/`; secretos en el historial; análisis de los workflows (`docs/security.md`, «Controles en el CI») |
| Dependencias de `api/` (añadidas en `migracion-auth-roles`) | `jsonwebtoken` (sin features por defecto; `rust_crypto`) · `base64` · `url` · `sha2` (pasa a dependencia normal) · cliente HTTPS: `hyper-util` (`client-legacy`, `http1`, `tokio`) + `hyper-rustls` (sin features por defecto; `http1`, `native-tokio`, `ring`, `tls12`) + `rustls` (sin features por defecto; `ring`, `std`, `tls12`) + `http-body-util`; para pruebas, `rsa` | 12.0.0 · 0.22.1 · 2.5.9 · 0.11.3 · 0.1.22 + 0.27.10 + 0.23.48 + 0.1.5; 0.10.0 | verificar el token de Clerk; leer la cabecera del JWT; validar `CLERK_ISSUER` y `CLERK_API_URL`; huella del hash; llamar al JWKS y a la Backend API de Clerk con 3 s / 10 s y límite de tamaño, sin redirecciones; generar llaves RSA al correr las pruebas (ninguna se versiona). **Desviación del diseño:** se pensó en `reqwest`, pero su verificador de certificados trae `webpki-root-certs` (CDLA-Permissive-2.0, licencia no aprobada en `api/deny.toml`, solo en wasm32); `hyper-util` + `hyper-rustls` con los certificados del sistema no la necesita. `rustls-webpki` y `untrusted` (ISC) y `ring` («Apache-2.0 AND ISC») traen ISC, aceptada por el humano el 2026-12-15 (pregunta 4) |
| Dependencias de prueba de `web/` (añadidas en `migracion-auth-roles`) | `@testing-library/react` · `@testing-library/dom` · `happy-dom` | 16.3.3 · 10.4.2 · 21.0.4 | pruebas de componentes y rutas con un `@clerk/react` falso; `happy-dom` como DOM de Vitest (menos dependencias que `jsdom`). Todas MIT |
| Dependencias añadidas en `migracion-lectura-viajes` | `utoipa` · `openapi-typescript` · `openapi-fetch` | 6.0.0 (MIT o Apache-2.0) · 7.13.0 (MIT) · 0.17.0 (MIT) | El generador necesita TypeScript 5.9.3 (Apache-2.0) en la raíz porque usa la API de compilador de TS 5. La aplicación conserva TypeScript 7.0.2. |
| Dependencias añadidas en `migracion-convivencia-lectura` | tower-http 0.7.1 (MIT) con fs, set-header, catch-panic, compression-br y compression-gzip. sentry 0.49.6 (MIT) con backtrace, contexts y panic, sin transporte predeterminado | SQLx 0.9.1 añade tls-rustls-ring-native-roots y Tokio 1.54.1 añade io-util (MIT o Apache-2.0 para SQLx, MIT para Tokio) | ring 0.17.14 (Apache-2.0 e ISC), percent-encoding 2.3.2 y async-compression 0.4.54 (ambas MIT o Apache-2.0, esta última solo en pruebas). Envío de alertas por el cliente HTTPS existente, con datos mínimos y sin integraciones automáticas |
| Dependencias previstas en `motor-reglas` | `tokio-stream` con feature `sync`, que pasa a dependencia directa; `tokio` 1.54.1 suma la feature `sync` | 0.1.19 (MIT) (enmienda técnica del leader, 2026-12-16) | flujo SSE de `GET /api/v2/eventos` (puente del `broadcast` a `Stream` de Axum). La versión ya estaba resuelta en `api/Cargo.lock` como transitiva: declararla directa con `sync` no agrega crates al árbol |

## 6. Plan

Las features ya están en `feature_list.json` como `pending`, en este orden. Cada una pasa por spec y gate.

| Orden | Feature | Qué incluye | Esfuerzo | Riesgo |
|---|---|---|---|---|
| 1 | `migracion-preparacion` | monorepo `api/` + `web/`; `db/migrations/0001_base.sql` (esquema de la rama traducido a Postgres + `operadores`); `compose.dev.yml` con Postgres y MariaDB; `GET /api/v2/salud`; CI; comandos en `init.config.sh`; línea base de métricas | M | bajo |
| 2 | `migracion-importador` | MariaDB → Postgres repetible y validado (completo e incremental) | M | medio |
| 3 | `migracion-inventario-legacy` | `docs/api-legacy.md` y fixtures de paridad | M | bajo |
| 3b | `migracion-esquema-produccion` (id 22) | alinear PostgreSQL y el importador con la estructura real de producción (`progress/explore_dump-bitacora-dev.md`): `0003`, exclusiones, restricciones, huérfanas, `mariadb:12.3.4` | M | medio |
| 4 | `migracion-auth-roles` | login con Clerk (importación de usuarios con su bcrypt y sincronización hasta el corte), verificación del token en Axum, roles, extractor `Usuario`, RLS | M | medio |
| 5 | `migracion-lectura-viajes` | GET de viajes (paginado), tramos, incidencias, unidades, KPIs; paridad | M | medio |
| 6 | `sistema-de-diseno` | tokens en código, componentes base | S | bajo |
| 7–10 | `pantalla-inicio`, `pantalla-despacho`, `pantalla-detalle-viaje`, `pantalla-mis-viajes` | pantallas de lectura | M c/u | bajo |
| 11 | `migracion-convivencia-lectura` | despliegue en Dokploy en solo lectura, sincronización periódica y subdominio propio | M | medio |
| 12 | `migracion-notificaciones` | planificaciones registradas (lo nuevo de la rama) | S | bajo |
| 13 | `migracion-escritura-monitoreo` | reales, estados, reaperturas, incidencias, papelera, solicitudes de edición; bitácora de eventos | L | alto |
| 14 | `migracion-administracion` | usuarios, clientes, asignación de clientes | M | medio |
| 15 | `migracion-portal-cliente` | crear y duplicar viaje con tramos, conflictos de unidad, rutas frecuentes, operadores, unidades, contactos | L | alto |
| 16 | `migracion-importar-informes` | importar Excel, informes PDF, KPIs | M | medio |
| 17 | `migracion-corte` | ventana: importación final, se activan las escrituras, PHP a solo lectura; Sheets y Make | M | alto |
| 18 | `motor-reglas` | reglas, alertas, acciones propuestas, SSE | L | medio |
| 19 | `enlace-publico-seguimiento` | token, vencimiento, revocación, límite de peticiones | M | medio |
| 20 | `mapa-en-vivo` | `ubicaciones`, `posiciones_gps`, MapLibre, ETA | L | alto (proveedor GPS) |
| 23 | `mensajes-viaje` | conversación por viaje monitoreo ↔ cliente, aviso al operador por WhatsApp (wa.me), campana | M | bajo |
| 24 | `pantalla-bitacora` | página de eventos de todos los viajes para monitoreo, con filtros | S | bajo |
| 21 | `migracion-limpieza` | apagar PHP, retirar la sincronización, archivar MariaDB, quitar `legacy/` | S | bajo |

### 6.1 Equivalencias

| Pieza actual | Pieza destino | Equivalencia | Módulos afectados | Guía oficial |
|---|---|---|---|---|
| Endpoints PHP sueltos y `?action=` | rutas Axum en `api/src/routes/` | reescribir | todos | — (no hay guía PHP → Rust; la red de seguridad son los tests de paridad) |
| mysqli + SQL armado | SQLx con consultas verificadas en `api/src/db/` | reescribir | todos | — |
| Esquema MariaDB (26 tablas, 5 ENUM, 3 JSON, 14 `ON UPDATE CURRENT_TIMESTAMP`, 11 TINYINT) | `db/migrations/*.sql` en PostgreSQL | adaptar: ENUM → tipo enum o CHECK, `AUTO_INCREMENT` → `identity`, `ON UPDATE` → trigger, TINYINT → boolean, `DATETIME` con `-06:00` → `timestamptz`, JSON → `jsonb` | base | [pgloader: MySQL a PostgreSQL](https://pgloader.readthedocs.io/en/latest/ref/mysql.html) como referencia de conversión de tipos; la conversión se escribe a mano y se revisa |
| Datos de MariaDB | importador propio (`api/src/importador/`) | reescribir | base | — |
| `login.php` + JWT/sesión PHP | Clerk para autenticar + `auth` en Axum que verifica el token de Clerk y carga rol y clientes desde PostgreSQL | reemplazar (autenticación) · adaptar (roles) | auth | [Clerk: verificación manual del JWT](https://clerk.com/docs/guides/sessions/manual-jwt-verification) · [migrar usuarios](https://clerk.com/docs/guides/development/migrating/custom-source) |
| `index.html` con JS sin framework y Tailwind CDN | React + Vite + TanStack + Tailwind 4 | reescribir | web | [Tailwind con Vite](https://tailwindcss.com/docs/installation/using-vite) |
| Chart.js, dayjs, SheetJS, jsPDF en el navegador | gráficas en la web; Excel y PDF en el servidor (`calamine` y `krilla`) | reescribir | informes | `progress/migracion-importar-informes/sonda-pdf.md` |
| Google Sheets y webhooks de Make | **retirados en el corte** (decisión del leader 2026-12-17 por delegación; ver `docs/corte-decisiones.md`) | sin equivalente | integraciones | `migracion-corte` |
| Apache + `.htaccess` | binario Axum que sirve API y `web/dist` | reescribir | despliegue | — |

### 6.2 Estrategia

- **Estrategia:** estrangulamiento solo de lectura, más datos en una dirección (MariaDB → Postgres) y un corte único de escrituras.
- **Por qué no el estrangulamiento pantalla por pantalla del kit original:** con dos motores distintos, escribir en los dos haría divergir las bases, y Hostinger compartido no da binlog para replicar en vivo. «Expandir y contraer» con escritura doble tampoco aplica: PHP no se modifica.
- **Cómo:**
  1. El importador trae los datos con los mismos IDs. En desarrollo, sobre el seed legacy; en producción, con refresco periódico: incremental por `updated_at` más recarga completa de las 5 tablas con borrado físico (`migration_map`, `usuario_tabs`, `viaje_incidencias`, `seguimiento_incidencias`, `informes_guardados`). `despachos` y `unidades` pasan a la ventana por `updated_at` (decisión del humano del 2026-12-16, N60 de `progress/preguntas-negocio.md`; lo implementa `migracion-convivencia-lectura`): solo las borraba `limpiar_historico_google_sheets.php`, y si alguien lo corriera, la auto-recarga del importador lo resuelve en la misma corrida.
  2. La app nueva sale a producción en solo lectura (`migracion-convivencia-lectura`): los monitoristas la prueban con datos reales y siguen escribiendo en PHP. Vive en un **subdominio propio**, no en una ruta del dominio de Bitácora (decisión del humano del 2026-12-16, N58): así el PHP no se toca y su XSS no alcanza la sesión de Clerk de la app nueva. El nombre del subdominio, su DNS y si Hostinger permite MySQL remoto con TLS hacia el servidor de Dokploy son **datos pendientes antes del despliegue**: no bloquean la implementación, que se prueba en local y con el ensayo de esa feature.
  3. Todo lo que hoy escribe PHP se porta y se prueba en staging contra la copia.
  4. Corte: ventana anunciada, PHP en solo lectura, importación final, se activan las escrituras en la app nueva.
  5. Las tablas nuevas (`bitacora_eventos`, reglas, enlaces, `posiciones_gps`) viven solo en Postgres desde que se crean.
- **Este monorepo solo contiene el stack destino:** a diferencia de una migración en el mismo código, `docs/architecture.md`, `docs/conventions.md`, `init.config.sh` y el CI describen el destino desde `migracion-preparacion`, porque lo viejo vive en sus propios repos (`legacy/`).
- **Riesgos de la estrategia:**
  - Durante la convivencia, la app nueva muestra datos con unos minutos de atraso: se muestra la hora del último refresco.
  - Usuarios con Clerk: hasta el corte, el PHP sigue creando y editando usuarios en MariaDB, así que se sincronizan a Clerk (alta, baja y cambio de correo) para que nadie tenga dos logins; el rol y los clientes no viajan a Clerk, se leen de PostgreSQL.
  - Dependencia de Clerk 24/7: si cae, nadie entra a la app nueva (sus sesiones se renuevan contra Clerk). Mientras conviva el PHP, el PHP es el respaldo; antes del corte se decide el plan de contingencia.
  - El corte es un paso grande: se ensaya completo en staging antes.

- **Fase de escritura (decisión del leader del 2026-12-15, al revisar las specs de `migracion-notificaciones` y `migracion-administracion`):** la capacidad de escritura nativa es **una sola**, guardada en la base. Se instala apagada y solo el rol de despliegue la enciende, en `migracion-corte`. La API, la web y los comandos de operador consultan esa capacidad. El importador y `tracker-api clerk sincronizar` se niegan a correr si está encendida, para no pisar escrituras nativas. Con la capacidad apagada, toda ruta que escribe responde **503** `solo_lectura` con un mensaje claro. Pueden escribir siempre las tablas que solo existen en Postgres y que escribe un operador (`decisiones_rol`, `vinculos_clerk`). La introduce `migracion-convivencia-lectura` (dueña única, `progress/orden-api.md`; enmienda del 2026-12-16), junto con el bloqueo de fase y `GET /api/v2/fase`; las demás la reutilizan. No se controla con una variable de entorno, porque la API y el importador podrían leer valores distintos.

### 6.3 Red de seguridad y línea base

| Flujo crítico | Test de paridad (interfaz que no cambia) |
|---|---|
| Listado de viajes con filtros y paginación | JSON de `obtener_viajes.php` (seed en MariaDB) contra `GET /api/v2/viajes` (mismo seed importado), con mapeo de campos documentado |
| Detalle de viaje y tramos | `api/viajes.php` contra `GET /api/v2/viajes/{id}` y sus tramos |
| Seguimiento (reales) | `obtener_seguimiento.php` y `guardar_seguimiento.php` contra la ruta nueva: mismo estado final en la base |
| Crear viaje con tramos (Planificador) | `api/viajes.php` (crear) contra la ruta nueva: mismas filas, mismas validaciones |
| Aislamiento por cliente | por cada ruta, un usuario cliente nunca ve ni escribe datos de otro cliente |
| Importador | conteos y sumas de verificación por tabla iguales entre MariaDB y Postgres |

| Métrica | Línea base (peso en `migracion-preparacion`; latencia y memoria en `migracion-importador`) | Al terminar |
|---|---|---|
| Latencia p95 del listado de viajes del día | 122 ms (p50 118 ms), `obtener_viajes.php`, primera página de 50 con tramos y resumen del día pico; volumen sintético (nota 2) | 56.39 ms (nota 5; nota 4 midió 35.49 ms el 2026-12-16) |
| Latencia p95 del detalle de viaje | 4 ms (p50 3 ms), `api/viajes.php?action=obtener` del Planificador; volumen sintético (nota 2) | 7.21 ms (nota 5; nota 4 midió 2.99 ms el 2026-12-16) — **diferencia documentada**: peor que la línea base del PHP; su aceptación queda en la checklist de producción de la 21 (§6.6) |
| Peso del frontend al cargar (KB comprimidos) | Bitácora: ~1 030 KB (`index.html` 178 KB + 852 KB de JS de CDN); Planificador: `index.html` 45 KB más su CDN (nota 1) | 388.1 KB en la prueba local del 16 de diciembre de 2026. Carga fría de `/inicio` en Chromium a 1440 px con la web de Playwright servida por Rust. Se sumaron los `encodedBodySize` de 16 recursos locales (816.0 KB descomprimidos), sin respuestas de la API y con Clerk simulado. Pendiente medir con Clerk real. |
| Memoria en reposo del servidor | Bitácora 24.5 MiB, Planificador 17.7 MiB (contenedor PHP + Apache tras 5 min sin tráfico; nota 2) | Servidor Rust en reposo: `VmHWM` ~37 MiB (binario `--release`, 2026-12-17). Con la 16: el lector del libro permitido más pesado (23.6 MB, ~98 MiB descomprimidos, 2 000 filas) midió ~128 MiB por proceso (dos a la vez, ~250 MiB) y su tope quedó en 384 MiB (pico repetido ~128 MiB y una lectura aislada de 312 MiB); un PDF cercano a 500 páginas, ~22 MiB, y un CSV de 10 000 filas, ~13 MiB (en el proceso de la API). Con un millón de celdas los picos fueron menores (27–116 MiB según el tipo de celda) y un `Filas` exitoso de ~16 MiB de respuesta midió ~59 MiB. Los topes deben sumar (API ~37 MiB + 2 envíos de 26 MiB + 2 lectores a su tope de 384 MiB + un PDF ~25 MiB ≈ 882 MiB): el grupo API + los dos peores libros consumió 284.7M bajo `systemd-run` y murió por OOM con 256M, así que `servidor` quedó en `mem_limit: 1g` y `refresco` en 256m (`compose.produccion.yml`). Detalle en `progress/migracion-importar-informes/informe-memoria.md` |
| Importador con el volumen (no es del PHP: para `migracion-convivencia-lectura`) | `completo` 22.0 s y 21.6 s, pico 30 MiB; `incremental` sin cambios 10.7 s y 10.4 s, pico 27 MiB (nota 3) | El 2026-12-16, con la ventana nueva de despachos y unidades, el incremental sin cambios tardó 11.2 s con 14 MiB de pico y código 0. Medición local con el mismo volumen sintético mientras corrían otras pruebas. Pendiente medir en producción. |

Notas de la línea base (peso medido el 2026-12-11 en `migracion-preparacion`; latencia, memoria e importador el 2026-12-13 en `migracion-importador`):

1. **Peso del frontend.** `gzip -9` de `legacy/bitacora/src/index.html`
   (1 205 KB sin comprimir → 178 KB) y de cada script de CDN que carga
   (descargado y comprimido igual): xlsx 308 KB, cdn.tailwindcss.com 120 KB,
   lucide 119 KB, jspdf 112 KB, @tailwindcss/browser 71 KB, chart.js 68 KB,
   html2canvas 45 KB, y chartjs-plugin-datalabels más dayjs y sus plugins 11 KB.
   No incluye la fuente de Google Fonts ni el logo. Del Planificador solo se
   midió su `index.html` (327 KB → 45 KB).
2. **Latencia p95 y memoria** (2026-12-13, `migracion-importador`). No se
   pudieron medir en `migracion-preparacion` (sin app PHP levantada ni datos
   con volumen; el humano decidió el 2026-12-11 medirlas aquí). Método:
   - **Volumen sintético** (pregunta 1 de la spec: no sale nada de
     producción), con `bash scripts/volumen-sintetico --crear` y sus valores
     por defecto, que son el supuesto de §1 mientras no lleguen los números de
     `db/dev/volumen/conteos-produccion.sql`: 730 días hasta el 2026-12-11,
     100 viajes por día, 250 el día pico (el 2026-12-11), 3 tramos por viaje,
     40 clientes con 25 unidades cada uno y 60 usuarios. Con el seed, la base
     `bitacora_volumen` quedó con 73 154 viajes, 219 461 tramos y despachos,
     73 151 seguimientos, 7 316 incidencias, 1 003 unidades, 42 clientes y
     63 usuarios; el día pico tiene 251 viajes.
   - **Apps**: `legacy/bitacora` y `legacy/planificador` con sus Dockerfile
     sin cambios (`php:8.2.35-apache`), levantadas con
     `compose.linea-base.yml` sobre `legacy-db` (entonces MariaDB 11.8.6) en la misma
     máquina: AMD Ryzen 5 7535U (12 hilos), 22 GiB de RAM, Debian 13.
   - **Latencia**: `scripts/linea-base-php medir --dia 2026-12-11`, desde el
     servicio `medidor` (red del host). Inicia sesión como el admin del seed,
     hace una petición de calentamiento a cada endpoint y luego 200
     peticiones secuenciales a cada uno, cada una con su `curl -w
     %{time_total}`; p50 y p95 por rango más cercano. Todas respondieron 200
     con `success`/`ok`. Listado: lo que pide la pantalla de viajes del admin
     (`obtener_viajes.php?fecha_desde=2026-12-11&fecha_hasta=2026-12-11&con_tramos=1&incluir_resumen=1&limit=50&offset=0`).
     Detalle: `api/viajes.php?action=obtener&viaje_id=…` del Planificador
     (el `api/viajes.php` de Bitácora no tiene detalle) con 200 viajes
     distintos del día pico, uno por petición.
   - **Memoria**: `docker compose stats --no-stream` de cada contenedor
     después de 5 minutos sin tráfico.
   - Es una cota optimista frente a producción (Hostinger, red de por medio,
     datos reales con textos más largos): sirve para comparar con la app
     nueva medida igual, sobre el mismo volumen («Al terminar»), que se
     regenera idéntico con los mismos parámetros.
3. **Importador** (2026-12-13). `cargo run --release --manifest-path
   api/Cargo.toml --example medir_importador -- <modo>` (o `bash
   scripts/linea-base-php importador`), de `bitacora_volumen` a la base
   `tracker_volumen` del PostgreSQL de `compose.dev.yml`, en la misma
   máquina; dos corridas de cada modo. Duración de pared de la corrida
   completa (snapshot, carga, verificación por huellas y confirmación) y
   memoria máxima del proceso (`VmHWM`). El `incremental` sin cambios tarda
   la mitad que el `completo` porque las 17 tablas sin `updated_at` utilizable
   (entre ellas `despachos`, con 219 461 filas) se recargan siempre y todas
   las tablas se verifican con su huella.
4. **Lectura de viajes en Rust** (2026-12-16, R25). En la misma máquina AMD Ryzen 5
   7535U con 22 GiB de RAM se usó PostgreSQL 18 y el volumen sintético de la nota 2
   (73 154 viajes, 219 461 tramos). Tras el importador completo se ejecutó `ANALYZE`
   en `tracker_volumen`. Con `DATABASE_URL` apuntando solo a esa base local, desde
   `api/`, ejecutar `cargo run --release --example medir_lectura -- --dia 2026-12-11 --peticiones 200`.
   El ejemplo levanta Axum y el JWKS de prueba en localhost. Usa un admin con segundo
   factor y una petición de calentamiento por ruta, seguida de 200 GET secuenciales
   con HTTP sobre TCP. El listado de 50 con tramos y resumen dio p50 de 34.19 ms y p95
   de 35.49 ms. Los 200 detalles distintos dieron p50 de 2.31 ms y p95 de 2.99 ms.
   Son percentiles por rango más cercano en desarrollo, sin tráfico de producción.
5. **Remedición de cierre** (2026-12-18, `migracion-limpieza`, R6). Mismo método
    de la nota 4, antes de retirar el importador: volumen sintético regenerado
    con `bash scripts/volumen-sintetico --crear` (73 154 viajes en
    `bitacora_volumen`), importación completa a la base local `tracker_volumen`
    tras aplicar las migraciones, `ANALYZE`, y
    `DATABASE_URL=postgres://tracker:tracker@localhost:5433/tracker_volumen cargo run --release --example medir_lectura -- --dia 2026-12-11 --peticiones 200`
    (dos corridas: listado p50/p95 53.18/56.39 ms y 53.27/56.18 ms; detalle
    p50/p95 6.18/7.21 ms y 6.27/7.55 ms, 200 viajes distintos). El listado sigue
    muy por debajo de la línea base del PHP (122 ms); el detalle quedó por
    encima de los 4 ms del PHP y de la nota 4 (2.99 ms), diferencia que se
    documenta aquí y debe aceptar el responsable antes de cerrar (§6.6). El
    build de `web/` de esa fecha suma 1 254.7 KB comprimidos (gzip -9) sobre
    todo `dist/` (mapa y todas las rutas incluidos; no es comparable con la
    carga fría de `/inicio` de la fila de peso).

### 6.4 Fases

Las de la tabla de §6. Toda fase de la 2 a la 17 lleva el requisito: **WHEN** se ejecutan los tests de paridad **THE SYSTEM SHALL** producir los mismos resultados que el sistema PHP sobre el mismo seed.

### 6.5 Rollback

| Fase | Cómo se vuelve atrás |
|---|---|
| 1–10 (preparación, lectura, pantallas) | revertir el commit de la feature; nada está en producción |
| 11 (convivencia de lectura) | antes de la congelación, detener el compose en Dokploy, retirar su router de Traefik y comprobar que PHP sigue operativo. Tras congelar, aplicar el plan de corte. Ver [despliegue](despliegue.md) |
| 12–16 (escrituras, en staging) | revertir el commit; en producción la app nueva sigue en solo lectura |
| 17 (corte) | MariaDB queda congelada; dentro de la ventana de vuelta acordada se regresa el tráfico a PHP. Lo escrito en la app nueva después del corte se exporta con un script de reversa preparado y ensayado en esta misma feature |
| 18–20 (lo nuevo) | apagar la funcionalidad por configuración; sus tablas no afectan lo demás |
| 21 (limpieza) | antes de borrar, respaldo de MariaDB archivado y etiqueta del último commit con `legacy/` |

### 6.6 Criterios de terminado

- [ ] Sin piezas del stack viejo: PHP apagado, `legacy/` retirado, MariaDB archivada, sin sincronización.
- [ ] `bash scripts/stack-check` sin avisos.
- [ ] Tests de paridad en verde (se quedan como regresión).
- [ ] Métricas iguales o mejores que la línea base (o diferencia aceptada).
- [ ] Skills temporales y del stack viejo desinstaladas; mapas regenerados.

## 7. Aprobación

- Opción elegida: migración según §6 (Rust + React + PostgreSQL; convivencia de lectura y corte de escrituras)
- [x] Aprobado por humano (fecha: 2026-12-11) ← aprobado por Francisco en el chat de Claude Code («aprobado, sigue con las skills y la implementación»); la casilla la marcó el leader a su pedido
- Enmienda del 2026-12-15: el humano pidió en el chat de Claude Code usar **shadcn/ui** para los componentes («agrega la skill… y la librería de https://ui.shadcn.com/ para que uses los componentes»). Se agregó la fila «Componentes de interfaz» de §5.
