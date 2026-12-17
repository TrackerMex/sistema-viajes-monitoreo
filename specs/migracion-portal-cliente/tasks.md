---
feature: "migracion-portal-cliente"
status: approved # draft | approved
tags: [harness, spec]
---

# Tareas — [[migracion-portal-cliente]]

> Disciplina TDD. Cada tarea corresponde a un requisito de [[requirements]] y
> tiene siempre los mismos 3 sub-items, en este orden.
>
> **Antes de R1:**
>
> - Las decisiones del 2026-12-16 («Decisiones (2026-12-16)» de [[requirements]] y `docs/product.md` §6), ya reflejadas en los requisitos.
> - Comprobar que están en la rama las piezas de sus dueños ([[../../progress/orden-api|orden de la API]] y [[../../progress/pantallas-componentes|reparto web]]): de la 11, la capacidad de escritura nativa, el extractor `EscrituraNativa`, `db::fase::confirmar_escritura`, `AppError::SoloLectura`, `GET /api/v2/fase` con `useFase()` y los roles `tracker_servicio` y de la API; de la 13, `UsuarioEditor`, `bitacora_eventos` con `db/eventos.rs`, los recibos, la `version` del viaje, `domain/horarios.rs` con `api/tests/fixtures/programacion/casos.json`, `db/programacion.rs`, el resolvedor de despacho, la grabación de escrituras, `Toast`, `Casilla`, `Campo` multilínea, TanStack Form y Zod; de la 7, `Dialogo`, `Vacio` y `Esqueleto`; de la 8, `Tabla`. Si falta una, se para y se avisa al leader: esta feature no la crea.
> - `docker compose -f compose.dev.yml down -v` y volver a levantar las bases cuando llegue la migración de esta feature.
> - Para R45: grabar los casos de escritura con `bash scripts/grabar-fixtures --solo '<ID>'` (necesita Docker y no corre en el CI).
>
> **Orden sugerido:**
>
> 1. R48: la migración de esta feature (funciones `tracker_prog_*`, permisos y políticas de catálogos y acciones del portal en `bitacora_eventos`), con sus pruebas en rojo primero.
> 2. R1, R2, R3, R4, R5 y R6: guarda, fase y errores.
> 3. R12, R13, R14, R15, R16 y R22: casos nuevos sobre `domain/horarios.rs` de la 13 y las restricciones de alta; después R17 y R28 (empalmes con `db/programacion.rs`).
> 4. R11, R18, R19, R20, R21, R7, R8, R9 y R10: el alta completa.
> 5. R23, R24, R25, R26, R27 y R43: agregar tramo y corregir.
> 6. R29 a R41: rutas frecuentes y catálogos.
> 7. R47, R44, R45, R46 y R49: aislamiento, paridad y contrato.
> 8. R42 y R50 a R64: fase en la web y pantalla Planificar; R65, R66 y R67: Unidades y Contactos.
> 9. Entregables de [[requirements]].
>
> Cada prueba aprobada que cambia de expectativa se anota con su motivo en
> `progress/impl_migracion-portal-cliente.md` (lista de partida en [[design]]).

## R1 — Guarda `UsuarioEditor` de la 13: solo `cliente_editor` escribe; los demás roles, 403 `sin_permiso`

- [x] (1) Escribir test que falla para R1
- [x] (2) Implementación mínima que lo pasa
- [x] (3) Refactor con tests verdes

## R2 — `EscrituraNativa` antes del cuerpo y `confirmar_escritura` en la transacción: 503 `solo_lectura` con la fase apagada; las lecturas siguen

- [x] (1) Escribir test que falla para R2
- [x] (2) Implementación mínima que lo pasa
- [x] (3) Refactor con tests verdes

## R3 — Recurso ajeno, inexistente, dado de baja o en la papelera: 404 indistinguible

- [x] (1) Escribir test que falla para R3
- [x] (2) Implementación mínima que lo pasa
- [x] (3) Refactor con tests verdes

## R4 — Campos reservados a monitoreo en el cuerpo: 403 `sin_permiso` antes que el 400

- [x] (1) Escribir test que falla para R4
- [x] (2) Implementación mínima que lo pasa
- [x] (3) Refactor con tests verdes

## R5 — Cuerpo o parámetros inválidos: 400 `datos_invalidos` sin repetir el valor

- [x] (1) Escribir test que falla para R5
- [x] (2) Implementación mínima que lo pasa
- [x] (3) Refactor con tests verdes

## R6 — Errores de la base: 503 o 500 sin texto interno y con todo revertido

- [x] (1) Escribir test que falla para R6
- [x] (2) Implementación mínima que lo pasa
- [x] (3) Refactor con tests verdes

## R7 — Un evento por entidad en `bitacora_eventos` de la 13, también del catálogo de rutas, en la misma transacción

- [x] (1) Escribir test que falla para R7
- [x] (2) Implementación mínima que lo pasa
- [x] (3) Refactor con tests verdes

## R8 — `Idempotency-Key` en toda escritura con los recibos de la 13: reautoriza y repite antes de la versión; con otra huella, 409 `conflicto`

- [x] (1) Escribir test que falla para R8
- [x] (2) Implementación mínima que lo pasa
- [x] (3) Refactor con tests verdes

## R9 — `If-Match` con la versión del viaje de la 13 o de la fila: sin versión, 400; con versión vieja, 409 `conflicto`

- [x] (1) Escribir test que falla para R9
- [x] (2) Implementación mínima que lo pasa
- [x] (3) Refactor con tests verdes

## R10 — Bloqueos de `db/programacion.rs` en el orden de la 13: solo se confirma la primera de dos que se empalman

- [x] (1) Escribir test que falla para R10
- [x] (2) Implementación mínima que lo pasa
- [x] (3) Refactor con tests verdes

## R11 — `POST /api/v2/viajes`: viaje planificado, tramos pendientes, despachos, catálogo, eventos y 201

- [x] (1) Escribir test que falla para R11
- [x] (2) Implementación mínima que lo pasa
- [x] (3) Refactor con tests verdes

## R12 — Campos obligatorios al programar

- [x] (1) Escribir test que falla para R12
- [x] (2) Implementación mínima que lo pasa
- [x] (3) Refactor con tests verdes

## R13 — Horarios de cada tramo en orden estricto

- [x] (1) Escribir test que falla para R13
- [x] (2) Implementación mínima que lo pasa
- [x] (3) Refactor con tests verdes

## R14 — Cada tramo sale después de la descarga del anterior; viajes de varios días

- [x] (1) Escribir test que falla para R14
- [x] (2) Implementación mínima que lo pasa
- [x] (3) Refactor con tests verdes

## R15 — Regreso a origen programado: opcional y posterior a la descarga; sin hora, la ocupación termina en la descarga

- [x] (1) Escribir test que falla para R15
- [x] (2) Implementación mínima que lo pasa
- [x] (3) Refactor con tests verdes

## R16 — Fecha mínima hoy solo en altas y horarios reprogramados; los que no cambian no se revisan

- [x] (1) Escribir test que falla para R16
- [x] (2) Implementación mínima que lo pasa
- [x] (3) Refactor con tests verdes

## R17 — Empalme por unidad o por operador: 409 `empalme`

- [x] (1) Escribir test que falla para R17
- [x] (2) Implementación mínima que lo pasa
- [x] (3) Refactor con tests verdes

## R18 — El operador elegido se asigna a la unidad y se revisan sus otros viajes

- [x] (1) Escribir test que falla para R18
- [x] (2) Implementación mínima que lo pasa
- [x] (3) Refactor con tests verdes

## R19 — Folio repetido en el cliente: 409 `folio_repetido`

- [x] (1) Escribir test que falla para R19
- [x] (2) Implementación mínima que lo pasa
- [x] (3) Refactor con tests verdes

## R20 — Un despacho por tramo con la fecha de su salida de patio, vinculable por el resolvedor de la 13, sin pisar otro

- [x] (1) Escribir test que falla para R20
- [x] (2) Implementación mínima que lo pasa
- [x] (3) Refactor con tests verdes

## R21 — La firma del tramo entra al catálogo sin reactivar rutas ocultas ni sumar usos

- [x] (1) Escribir test que falla para R21
- [x] (2) Implementación mínima que lo pasa
- [x] (3) Refactor con tests verdes

## R22 — `fecha_inicio` y `fecha_fin` salen de los horarios

- [x] (1) Escribir test que falla para R22
- [x] (2) Implementación mínima que lo pasa
- [x] (3) Refactor con tests verdes

## R23 — `POST /api/v2/viajes/{id}/tramos`: agregar un tramo validando el viaje completo

- [x] (1) Escribir test que falla para R23
- [x] (2) Implementación mínima que lo pasa
- [x] (3) Refactor con tests verdes

## R24 — Viaje terminado, cancelado o sin tramos vivos: 409 `estado_no_permite`

- [x] (1) Escribir test que falla para R24
- [x] (2) Implementación mínima que lo pasa
- [x] (3) Refactor con tests verdes

## R25 — `PATCH /api/v2/viajes/{id}`: corregir folio y tramos en una sola transacción

- [x] (1) Escribir test que falla para R25
- [x] (2) Implementación mínima que lo pasa
- [x] (3) Refactor con tests verdes

## R26 — Matriz por tramo: cerrado, sin despacho vinculado u otro día de captura, 409 con su causa

- [x] (1) Escribir test que falla para R26
- [x] (2) Implementación mínima que lo pasa
- [x] (3) Refactor con tests verdes

## R27 — La corrección valida lo que cambia, vuelve a resolver el despacho y conserva lo real

- [x] (1) Escribir test que falla para R27
- [x] (2) Implementación mínima que lo pasa
- [x] (3) Refactor con tests verdes

## R28 — `GET /api/v2/empalmes`

- [x] (1) Escribir test que falla para R28
- [x] (2) Implementación mínima que lo pasa
- [x] (3) Refactor con tests verdes

## R29 — `GET /api/v2/rutas-frecuentes`

- [x] (1) Escribir test que falla para R29
- [x] (2) Implementación mínima que lo pasa
- [x] (3) Refactor con tests verdes

## R30 — `POST /api/v2/rutas-frecuentes/ocultar`

- [x] (1) Escribir test que falla para R30
- [x] (2) Implementación mínima que lo pasa
- [x] (3) Refactor con tests verdes

## R31 — `GET /api/v2/operadores`

- [x] (1) Escribir test que falla para R31
- [x] (2) Implementación mínima que lo pasa
- [x] (3) Refactor con tests verdes

## R32 — `POST /api/v2/operadores` y nombre repetido

- [x] (1) Escribir test que falla para R32
- [x] (2) Implementación mínima que lo pasa
- [x] (3) Refactor con tests verdes

## R33 — `PATCH /api/v2/operadores/{id}` y el nombre copiado a sus unidades

- [x] (1) Escribir test que falla para R33
- [x] (2) Implementación mínima que lo pasa
- [x] (3) Refactor con tests verdes

## R34 — `DELETE /api/v2/operadores/{id}` y 409 si está asignado a una unidad

- [x] (1) Escribir test que falla para R34
- [x] (2) Implementación mínima que lo pasa
- [x] (3) Refactor con tests verdes

## R35 — `POST /api/v2/unidades`: alta, económico repetido y reactivación

- [x] (1) Escribir test que falla para R35
- [x] (2) Implementación mínima que lo pasa
- [x] (3) Refactor con tests verdes

## R36 — `GET /api/v2/unidades` con `operador_id` y `version`

- [x] (1) Escribir test que falla para R36
- [x] (2) Implementación mínima que lo pasa
- [x] (3) Refactor con tests verdes

## R37 — `PATCH /api/v2/unidades/{id}`: económico repetido, empalme al cambiar el operador y 409 al quitarlo con viajes activos

- [x] (1) Escribir test que falla para R37
- [x] (2) Implementación mínima que lo pasa
- [x] (3) Refactor con tests verdes

## R38 — `GET /api/v2/contactos`

- [x] (1) Escribir test que falla para R38
- [x] (2) Implementación mínima que lo pasa
- [x] (3) Refactor con tests verdes

## R39 — `POST` y `PATCH /api/v2/contactos`: nombre y al menos un medio de contacto

- [x] (1) Escribir test que falla para R39
- [x] (2) Implementación mínima que lo pasa
- [x] (3) Refactor con tests verdes

## R40 — `DELETE /api/v2/contactos/{id}`

- [x] (1) Escribir test que falla para R40
- [x] (2) Implementación mínima que lo pasa
- [x] (3) Refactor con tests verdes

## R41 — `GET /api/v2/numeros-emergencia` solo para monitoreo

- [x] (1) Escribir test que falla para R41
- [x] (2) Implementación mínima que lo pasa
- [x] (3) Refactor con tests verdes

## R42 — La web usa `useFase()` (`GET /api/v2/fase` de la 11) y solo deja escribir con `escritura_nativa` en `true`

- [x] (1) Escribir test que falla para R42
- [x] (2) Implementación mínima que lo pasa
- [x] (3) Refactor con tests verdes

## R43 — `GET /api/v2/viajes/{id}` con `dia_captura` del resolvedor de la 13

- [x] (1) Escribir test que falla para R43
- [x] (2) Implementación mínima que lo pasa
- [x] (3) Refactor con tests verdes

## R44 — Paridad de lecturas contra las fotografías

- [x] (1) Escribir test que falla para R44
- [x] (2) Implementación mínima que lo pasa
- [x] (3) Refactor con tests verdes

## R45 — Paridad de escrituras: misma respuesta y mismas filas

- [x] (1) Escribir test que falla para R45
- [x] (2) Implementación mínima que lo pasa
- [x] (3) Refactor con tests verdes

## R46 — Diferencias intencionales con el PHP

- [x] (1) Escribir test que falla para R46
- [x] (2) Implementación mínima que lo pasa
- [x] (3) Refactor con tests verdes

## R47 — Aislamiento por cliente con filtro y con RLS

- [x] (1) Escribir test que falla para R47
- [x] (2) Implementación mínima que lo pasa
- [x] (3) Refactor con tests verdes

## R48 — Regla de oro, escritura de cliente, entradas de otros roles y `tracker_servicio` impedidos también en la base

- [x] (1) Escribir test que falla para R48
- [x] (2) Implementación mínima que lo pasa
- [x] (3) Refactor con tests verdes

## R49 — OpenAPI y tipos de la web con las rutas nuevas

- [x] (1) Escribir test que falla para R49
- [x] (2) Implementación mínima que lo pasa
- [x] (3) Refactor con tests verdes

## R50 — Destinos del portal por rol y «Sin permiso» del lector en `/planificar`

- [x] (1) Escribir test que falla para R50
- [x] (2) Implementación mínima que lo pasa
- [x] (3) Refactor con tests verdes

## R51 — Encabezado y estructura de `/planificar`

- [x] (1) Escribir test que falla para R51
- [x] (2) Implementación mínima que lo pasa
- [x] (3) Refactor con tests verdes

## R52 — Datos generales

- [x] (1) Escribir test que falla para R52
- [x] (2) Implementación mínima que lo pasa
- [x] (3) Refactor con tests verdes

## R53 — Tarjetas de tramo, «Agregar tramo» y «Quitar tramo»

- [x] (1) Escribir test que falla para R53
- [x] (2) Implementación mínima que lo pasa
- [x] (3) Refactor con tests verdes

## R54 — Buscador de ruta frecuente y «Ocultar ruta»

- [x] (1) Escribir test que falla para R54
- [x] (2) Implementación mínima que lo pasa
- [x] (3) Refactor con tests verdes

## R55 — Validación en vivo con las reglas del servidor

- [x] (1) Escribir test que falla para R55
- [x] (2) Implementación mínima que lo pasa
- [x] (3) Refactor con tests verdes

## R56 — Resumen del viaje y validaciones con empalmes en vivo

- [x] (1) Escribir test que falla para R56
- [x] (2) Implementación mínima que lo pasa
- [x] (3) Refactor con tests verdes

## R57 — «Enviar a monitoreo»: foco en el primer error, o alta con toast y regreso a Mis viajes

- [x] (1) Escribir test que falla para R57
- [x] (2) Implementación mínima que lo pasa
- [x] (3) Refactor con tests verdes

## R58 — Errores del envío junto a donde ocurren

- [x] (1) Escribir test que falla para R58
- [x] (2) Implementación mínima que lo pasa
- [x] (3) Refactor con tests verdes

## R59 — Escritura apagada: botones deshabilitados con el texto neutro de solo lectura

- [x] (1) Escribir test que falla para R59
- [x] (2) Implementación mínima que lo pasa
- [x] (3) Refactor con tests verdes

## R60 — Diálogo al salir con cambios sin enviar

- [x] (1) Escribir test que falla para R60
- [x] (2) Implementación mínima que lo pasa
- [x] (3) Refactor con tests verdes

## R61 — «Duplicar viaje» desde Mis viajes

- [x] (1) Escribir test que falla para R61
- [x] (2) Implementación mínima que lo pasa
- [x] (3) Refactor con tests verdes

## R62 — «Agregar tramo» y «Corregir programación» desde Mis viajes

- [x] (1) Escribir test que falla para R62
- [x] (2) Implementación mínima que lo pasa
- [x] (3) Refactor con tests verdes

## R63 — Celular, textos largos y teclado

- [x] (1) Escribir test que falla para R63
- [x] (2) Implementación mínima que lo pasa
- [x] (3) Refactor con tests verdes

## R64 — Playwright a 1440 y 390 px contra la captura 14

- [x] (1) Escribir test que falla para R64
- [x] (2) Implementación mínima que lo pasa
- [x] (3) Refactor con tests verdes

## R65 — Pantalla Unidades con su catálogo de operadores, por rol

- [x] (1) Escribir test que falla para R65
- [x] (2) Implementación mínima que lo pasa
- [x] (3) Refactor con tests verdes

## R66 — Diálogos de unidad y de operador

- [x] (1) Escribir test que falla para R66
- [x] (2) Implementación mínima que lo pasa
- [x] (3) Refactor con tests verdes

## R67 — Pantalla Contactos de monitoreo

- [x] (1) Escribir test que falla para R67
- [x] (2) Implementación mínima que lo pasa
- [x] (3) Refactor con tests verdes
