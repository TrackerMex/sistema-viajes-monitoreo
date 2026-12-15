---
feature: "migracion-auth-roles"
status: approved # draft | approved
tags: [harness, spec]
---

# Tareas — [[migracion-auth-roles]]

> Disciplina TDD. Cada tarea corresponde a un requisito de [[requirements]] y
> tiene siempre los mismos 3 sub-items, en este orden.
>
> **Antes de R1:**
>
> - Las respuestas del humano a las preguntas de [[requirements]], ya reflejadas en la spec aprobada.
> - Las ayudas de `api/tests/comun/clerk.rs` ([[design]], «Pruebas sin Clerk real»): llaves generadas al empezar, JWKS local, firmador de tokens y Clerk falso. Ninguna llave privada se versiona.
> - `docker compose -f compose.dev.yml down -v` y volver a levantar, cuando llegue la migración `0004`.
>
> **Orden sugerido:**
>
> 1. R14, R16, R15, R17 y R18: la migración `0004` y RLS, la base de todo lo demás.
> 2. R8, R9 y R10: el rol efectivo y `tracker-api accesos`.
> 3. R5, R2, R3 y R4: configuración y verificador del token.
> 4. R6, R7, R11, R12, R1 y R13: extractor, guardas, `GET /api/v2/auth/yo` y paridad.
> 5. R21, R25, R19, R20, R22, R23 y R24: `tracker-api clerk`.
> 6. R35 y R26–R34: la web.
> 7. Entregables: la documentación y, con permiso del humano, la prueba real con un usuario.
>
> Cada prueba aprobada que cambia de expectativa se anota con su motivo en
> `progress/impl_migracion-auth-roles.md` (lista de partida en [[design]]).

## R1 — `GET /api/v2/auth/yo` devuelve nombre, correo, rol efectivo y clientes

- [ ] (1) Escribir test que falla para R1
- [ ] (2) Implementación mínima que lo pasa
- [ ] (3) Refactor con tests verdes

## R2 — Todo token que no cumple las condiciones recibe 401 `sin_sesion`, con el motivo en la traza y sin el token

- [ ] (1) Escribir test que falla para R2
- [ ] (2) Implementación mínima que lo pasa
- [ ] (3) Refactor con tests verdes

## R3 — JWKS en caché: una petición a la vez, 1 h de vida y una más por minuto ante un `kid` desconocido

- [ ] (1) Escribir test que falla para R3
- [ ] (2) Implementación mínima que lo pasa
- [ ] (3) Refactor con tests verdes

## R4 — JWKS que falla: llaves de menos de 24 h, o 503 `autenticacion_no_disponible`

- [ ] (1) Escribir test que falla para R4
- [ ] (2) Implementación mínima que lo pasa
- [ ] (3) Refactor con tests verdes

## R5 — El servidor no arranca sin `CLERK_ISSUER` y `CLERK_AUTHORIZED_PARTIES` válidas

- [ ] (1) Escribir test que falla para R5
- [ ] (2) Implementación mínima que lo pasa
- [ ] (3) Refactor con tests verdes

## R6 — Sin vínculo, sin usuario, inactivo o sin rol efectivo: 403 `sin_acceso`

- [ ] (1) Escribir test que falla para R6
- [ ] (2) Implementación mínima que lo pasa
- [ ] (3) Refactor con tests verdes

## R7 — El extractor `Usuario { id, rol, clientes }`

- [ ] (1) Escribir test que falla para R7
- [ ] (2) Implementación mínima que lo pasa
- [ ] (3) Refactor con tests verdes

## R8 — Rol efectivo: decisión vigente, `lector` con clientes, o pendiente con su motivo

- [x] (1) Escribir test que falla para R8
- [x] (2) Implementación mínima que lo pasa
- [x] (3) Refactor con tests verdes

## R9 — `tracker-api accesos lista [--pendientes]`

- [x] (1) Escribir test que falla para R9
- [x] (2) Implementación mínima que lo pasa
- [x] (3) Refactor con tests verdes

## R10 — `tracker-api accesos asignar` guarda la decisión con el rol legacy del momento

- [x] (1) Escribir test que falla para R10
- [x] (2) Implementación mínima que lo pasa
- [x] (3) Refactor con tests verdes

## R11 — Monitoreo sin segundo factor en `fva`: 403 `doble_factor_requerido`

- [ ] (1) Escribir test que falla para R11
- [ ] (2) Implementación mínima que lo pasa
- [ ] (3) Refactor con tests verdes

## R12 — Guardas de monitoreo, administración y cliente: 403 `sin_permiso`

- [ ] (1) Escribir test que falla para R12
- [ ] (2) Implementación mínima que lo pasa
- [ ] (3) Refactor con tests verdes

## R13 — Paridad de `GET /api/v2/auth/yo` con los usuarios del escenario

- [ ] (1) Escribir test que falla para R13
- [ ] (2) Implementación mínima que lo pasa
- [ ] (3) Refactor con tests verdes

## R14 — Roles `tracker_app` y `tracker_importador` con solo los permisos de la lista

- [x] (1) Escribir test que falla para R14
- [x] (2) Implementación mínima que lo pasa
- [x] (3) Refactor con tests verdes

## R15 — Transacción de usuario: `SET LOCAL ROLE tracker_app` y `tracker.usuario_id`, que no sobreviven a la transacción

- [x] (1) Escribir test que falla para R15
- [x] (2) Implementación mínima que lo pasa
- [x] (3) Refactor con tests verdes

## R16 — RLS en las 26 tablas, y ninguna tabla con cliente o con permisos de `tracker_app` fuera de la lista

- [x] (1) Escribir test que falla para R16
- [x] (2) Implementación mínima que lo pasa
- [x] (3) Refactor con tests verdes

## R17 — Una consulta sin filtro no devuelve filas de otro cliente

- [x] (1) Escribir test que falla para R17
- [x] (2) Implementación mínima que lo pasa
- [x] (3) Refactor con tests verdes

## R18 — `tracker.importando` solo la usa el importador; los demás reciben `42501`

- [x] (1) Escribir test que falla para R18
- [x] (2) Implementación mínima que lo pasa
- [x] (3) Refactor con tests verdes

## R19 — `tracker-api clerk importar --usuario <id>` crea o vincula un usuario

- [ ] (1) Escribir test que falla para R19
- [ ] (2) Implementación mínima que lo pasa
- [ ] (3) Refactor con tests verdes

## R20 — `tracker-api clerk sincronizar`: altas, reactivaciones, correos, claves y bajas

- [ ] (1) Escribir test que falla para R20
- [ ] (2) Implementación mínima que lo pasa
- [ ] (3) Refactor con tests verdes

## R21 — Solo bcrypt `$2y$`/`$2a$`/`$2b$` de coste 04–15, enviado como `$2b$`

- [ ] (1) Escribir test que falla para R21
- [ ] (2) Implementación mínima que lo pasa
- [ ] (3) Refactor con tests verdes

## R22 — Sincronizar dos veces no cambia nada en Clerk la segunda vez

- [ ] (1) Escribir test que falla para R22
- [ ] (2) Implementación mínima que lo pasa
- [ ] (3) Refactor con tests verdes

## R23 — Ningún hash, correo, secreto ni cuerpo de Clerk en las salidas

- [ ] (1) Escribir test que falla para R23
- [ ] (2) Implementación mínima que lo pasa
- [ ] (3) Refactor con tests verdes

## R24 — 429 con reintento, error por usuario con código 2, Clerk caído con código 1, otra corrida con código 4

- [ ] (1) Escribir test que falla para R24
- [ ] (2) Implementación mínima que lo pasa
- [ ] (3) Refactor con tests verdes

## R25 — Variables y argumentos de `tracker-api clerk` validados antes de conectarse

- [ ] (1) Escribir test que falla para R25
- [ ] (2) Implementación mínima que lo pasa
- [ ] (3) Refactor con tests verdes

## R26 — Sin sesión, cualquier ruta lleva a `/entrar` con el inicio de sesión de Clerk en `es-MX`

- [ ] (1) Escribir test que falla para R26
- [ ] (2) Implementación mínima que lo pasa
- [ ] (3) Refactor con tests verdes

## R27 — Cada petición lleva `Authorization: Bearer`; un 401 cierra la sesión sin ciclo

- [ ] (1) Escribir test que falla para R27
- [ ] (2) Implementación mínima que lo pasa
- [ ] (3) Refactor con tests verdes

## R28 — `/` lleva a `/inicio` o a `/mis-viajes` según el rol de la API

- [ ] (1) Escribir test que falla para R28
- [ ] (2) Implementación mínima que lo pasa
- [ ] (3) Refactor con tests verdes

## R29 — Estado «Sin permiso» en las rutas del otro grupo

- [ ] (1) Escribir test que falla para R29
- [ ] (2) Implementación mínima que lo pasa
- [ ] (3) Refactor con tests verdes

## R30 — Pantalla «Tu cuenta no tiene acceso»

- [ ] (1) Escribir test que falla para R30
- [ ] (2) Implementación mínima que lo pasa
- [ ] (3) Refactor con tests verdes

## R31 — Pantalla «Activa el doble factor»

- [ ] (1) Escribir test que falla para R31
- [ ] (2) Implementación mínima que lo pasa
- [ ] (3) Refactor con tests verdes

## R32 — Estado «Cargando tu sesión…» sin saltos de layout

- [ ] (1) Escribir test que falla para R32
- [ ] (2) Implementación mínima que lo pasa
- [ ] (3) Refactor con tests verdes

## R33 — Errores de Clerk y de la sesión con «Reintentar»

- [ ] (1) Escribir test que falla para R33
- [ ] (2) Implementación mínima que lo pasa
- [ ] (3) Refactor con tests verdes

## R34 — «Cerrar sesión» vacía la caché y lleva a `/entrar`

- [ ] (1) Escribir test que falla para R34
- [ ] (2) Implementación mínima que lo pasa
- [ ] (3) Refactor con tests verdes

## R35 — Solo `VITE_CLERK_PUBLISHABLE_KEY` llega al navegador

- [ ] (1) Escribir test que falla para R35
- [ ] (2) Implementación mínima que lo pasa
- [ ] (3) Refactor con tests verdes
