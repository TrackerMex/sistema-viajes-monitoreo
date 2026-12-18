# Architecture — tracker

> Este documento define qué significa "buen código" en este proyecto.
> Es la referencia obligatoria antes de implementar cualquier feature.

---

## Patrón base: Clean Architecture

Cada módulo/feature está dividido en 3 capas con dependencias unidireccionales:

```
domain (núcleo) ← application (casos de uso) ← infrastructure (ORM, HTTP, IO)
```

**Regla de dependencia**: siempre hacia adentro. La capa interna NO conoce a
las capas externas.

| Capa | Contiene | Reglas |
|---|---|---|
| `domain` | Entidades puras del negocio | Sin imports de ningún framework, ORM ni librería de infraestructura |
| `application` | Casos de uso / DTOs | Depende solo de interfaces definidas en `domain`, nunca de una implementación concreta |
| `infrastructure` | ORM, HTTP, colas, filesystem, integraciones externas | Implementa las interfaces de `domain`; es el único lugar que conoce el framework/ORM |

- El `domain` no sabe que existe una base de datos concreta.
- La `application` no sabe que existe un framework HTTP concreto.
- La `infrastructure` HTTP es reemplazable sin tocar `domain` ni `application`.
  Excepción consciente en este proyecto: los casos de uso (`api/src/casos/`)
  llaman a `api/src/db/` sobre PostgreSQL directamente (ver «Decisiones de
  arquitectura»); `domain` sí queda libre de base de datos.

---

## Estructura de módulo en Rust (Axum + SQLx) + React (Vite + TanStack) + PostgreSQL

### API (`api/`, crate binario)

```
api/src/
├── main.rs              ← arranque: config, pool, router, job de reglas, sync; subcomandos
│                           de operador (importar, accesos, clerk)
├── config.rs            ← variables de entorno tipadas (falla al arrancar si falta una)
├── clerk/               ← INFRASTRUCTURE: Clerk (migracion-auth-roles). Solo autentica:
│   ├── verificador.rs   ←   token de sesión (RS256) con el JWKS en caché → SesionClerk
│   ├── backend.rs       ←   Backend API para tracker-api clerk (importar y sincronizar usuarios)
│   ├── digest.rs        ←   bcrypt del PHP → password_digest de Clerk; huella del hash
│   └── http.rs          ←   cliente HTTPS (hyper + rustls) con límite de tiempo y de tamaño
├── cli/                 ← argumentos y salida de los subcomandos de operador (accesos, clerk)
├── error.rs             ← AppError → JSON { error: { code, message } }
├── domain/              ← DOMAIN: reglas puras, sin sqlx ni axum
│   ├── roles.rs         ←   Rol (admin, monitorista, cliente_editor, cliente_lector), Usuario;
│   │                        qué columnas puede escribir cada rol (regla de oro)
│   ├── estados.rs       ←   estados de viaje y tramo, transiciones válidas
│   ├── horarios.rs      ←   orden de horarios programados, empalme de unidad
│   └── reglas/          ←   motor de reglas: evaluar(entrada) → Vec<Disparo>
├── casos/               ← APPLICATION: un archivo por caso de uso
│   ├── auth/, accesos/, clerk/    (sesión actual, revisión de roles, sincronización con Clerk)
│   ├── reglas/          ←   motor-reglas: evaluar_reglas (job), listar/regla,
│   │                        resumen, aprobar/editar/descartar acción, actualizar_regla
│   └── viajes/registrar_real.rs   (valida con domain, escribe con db, registra evento)
├── db/                  ← INFRASTRUCTURE: consultas SQLx por recurso
│   ├── sesion.rs        ←   transacción de usuario: SET LOCAL ROLE tracker_app + tracker.usuario_id (RLS)
│   ├── reglas.rs        ←   reglas del motor: lectura y edición (admin)
│   ├── alertas.rs       ←   `crate::db::alertas` (no confundir con el emisor de Sentry,
│   │                        `crate::alertas`): entradas del job, disparos, listados y decisiones
│   └── viajes.rs, tramos.rs, eventos.rs, accesos.rs, vinculos.rs, …
├── routes/              ← INFRASTRUCTURE: handlers Axum, extractor Usuario y guardas
│                           (UsuarioMonitoreo, UsuarioAdmin, UsuarioCliente), DTO serde + utoipa
│   └── auth.rs, viajes.rs, tramos.rs, incidencias.rs, unidades.rs, operadores.rs,
│       contactos.rs, kpis.rs, reglas.rs, alertas.rs, acciones.rs, eventos.rs,
│       seguimiento_publico.rs, salud.rs
└── importador/          ← INFRASTRUCTURE: MariaDB → Postgres (solo hasta migracion-limpieza)
api/tests/               ← integración contra Postgres de prueba, paridad con PHP, aislamiento por cliente
db/migrations/           ← SQL numerado para `sqlx migrate` (0001_base.sql = esquema legacy traducido)
```

Regla de dependencia: `routes` → `casos` → `domain`, y `casos` → `db`.
`domain` no importa `sqlx`, `axum` ni `tokio`. `routes` no escribe SQL.

Autenticación (`migracion-auth-roles`): Clerk da la sesión; la API verifica su
token (`clerk/verificador.rs`) y el extractor `Usuario` busca el vínculo en
`vinculos_clerk` y el rol efectivo en PostgreSQL (vista `accesos_efectivos`).
Toda consulta de una ruta con sesión corre en la transacción de
`db/sesion.rs`, así RLS filtra por los clientes del usuario aunque la
consulta lo olvide.

Motor de reglas (`motor-reglas`): el job de `main.rs` corre cada 60 s como
`tracker_servicio` (sin `SET LOCAL ROLE tracker_app`), toma el lado
compartido del bloqueo de fase y escribe solo por las funciones acotadas
`SECURITY DEFINER` de la 0019; el dominio (`domain/reglas/`) evalúa sin
SQL y la única parcial activa de `alertas` hace el dedupe. Tras cada
commit, lo confirmado se publica por `NOTIFY tracker_eventos`: un relevo
en `main.rs` lo reparte al canal `broadcast` de `AppState` y `GET
/api/v2/eventos` lo sirve como SSE a monitoreo (latido 15 s con
revalidación de sesión/rol; en las pruebas el canal se construye vacío).
La web invalida queries con `useEventos` (`web/src/lib/tiempo-real/`); la
fase nunca viaja por el SSE.

### Web (`web/`, SPA estática)

```
web/src/
├── routes/                       ← TanStack Router por archivo (rutas delgadas: datos + composición)
│   ├── __root.tsx                ← sin sesión de Clerk, todo lleva a /entrar (salvo /entrar)
│   ├── entrar.tsx                ← <SignIn /> de Clerk
│   ├── sin-acceso.tsx, doble-factor.tsx  ← sesión sin rol en Tracker; monitoreo sin doble factor
│   ├── index.tsx                 ← / lleva a /inicio o /mis-viajes según el rol de la API
│   ├── _monitoreo.tsx            ← layout y guarda de rol (admin, monitorista)
│   ├── _monitoreo/inicio.tsx, despacho.tsx, seguimiento.tsx, viajes.index.tsx, viajes.$viajeId.tsx,
│   │   incidencias.tsx, kpis.tsx, informes.tsx, importar.tsx, papelera.tsx, admin/…
│   ├── _cliente.tsx              ← layout y guarda de rol (cliente_editor, cliente_lector)
│   ├── _cliente/mis-viajes.tsx, planificar.tsx, unidades.tsx, contactos.tsx, mis-informes.tsx
│   └── s.$token.tsx              ← enlace público de seguimiento (sin sesión)
├── lib/
│   ├── ui/                       ← componentes del sistema visual (PascalCase, en español); solo tokens
│   │   └── shadcn/               ← código generado por el CLI de shadcn/ui (Base UI), tematizado con los
│   │                               tokens; solo lo importa lib/ui/ (specs/sistema-de-diseno R37)
│   ├── utils.ts                  ← cn() (clsx + tailwind-merge configurado con los tokens)
│   ├── auth/                     ← aplicacion.tsx carga con import() el módulo con-clerk.tsx (ClerkProvider,
│   │                               caché y router). Aquí viven el cliente con el token, la consulta de la
│   │                               sesión (GET /api/v2/auth/yo), las guardas y las pantallas de carga y falla
│   ├── api/                      ← tipos generados (openapi-typescript), cliente y queries de TanStack Query
│   ├── dominio/                  ← formato de fechas (America/Mexico_City), estado → etiqueta + tono
│   └── tiempo-real/              ← suscripción SSE que invalida queries
├── muestra/                     ← componentes y estados para web/muestra.html, solo en desarrollo
└── styles/tokens.css             ← @theme de Tailwind 4 (docs/visual-direction.md §3) y alias de shadcn
```

`web/components.json` configura el CLI de shadcn (alias `@/` → `web/src/`). El detalle está en
`specs/sistema-de-diseno/design.md`. El logo y favicon se sirven desde `web/public/marca/tracker.svg`.

El listado `/viajes` y el detalle `/viajes/$viajeId` son rutas hermanas.
Abrir un detalle no monta el listado ni solicita su página. El identificador
positivo selecciona la consulta y `?tramo` solo cambia la vista de sus datos.
`TablaProgramadoVsReal` usa `Segmentado` para elegir tramo. `BitacoraViaje`
agrupa incidencias por tramo. Ambos componentes reciben el alcance de vista
para ocultar al cliente la información interna que la API ya excluye.

En `/mis-viajes` la selección y los tramos pertenecen al listado paginado.
El portal no monta la ruta de monitoreo. Su resumen y su aviso de incidencias
reciben solo el viaje de la lista y el tramo seleccionado. La capa de sesión
desmonta el contenido de la cuenta anterior si Clerk cambia de sesión,
limpia la caché y vuelve a evaluar las guardas antes de montar el nuevo grupo.

La web no decide permisos: oculta lo que el rol no puede hacer, pero la regla
la aplica la API.

---

## Decisiones de arquitectura

**Por qué `domain` sin sqlx ni axum:** la regla de oro, los estados, el orden
de horarios y las reglas del motor se prueban con tests unitarios rápidos, sin
base de datos. Si cambia el motor de persistencia, `domain` no cambia.

**Por qué `casos` usa `db` directamente y no traits de repositorio:** la base
es parte del contrato (transacciones, RLS por cliente, restricciones). Un trait
por repositorio duplicaría cada consulta sin dar pruebas más confiables. Los
casos se prueban con integración contra Postgres real. Hay traits solo donde
existe un proveedor intercambiable: posiciones GPS, envío de avisos y el reloj
(para probar reglas en el límite del umbral).

**Por qué un caso de uso por archivo:** cada uno hace una sola cosa, registra su
evento en `bitacora_eventos` y es fácil de encontrar desde la ruta.

**Por qué un solo binario sirve la API y la web:** un despliegue, misma
política de seguridad (CSP) y sin CORS entre la web y la API.

**Por qué el token de Clerk viaja en la cabecera y no en cookie:** la API solo
acepta `Authorization: Bearer` e ignora las cookies, así que una petición que
arma otro sitio no lleva sesión y no hace falta token CSRF. El rol nunca viaja
en el token: lo da PostgreSQL (`docs/maps/secuencia-login.md`).

**Por qué el importador vive en la API:** comparte tipos y conversiones con
`db/`. Se elimina en `migracion-limpieza`.
