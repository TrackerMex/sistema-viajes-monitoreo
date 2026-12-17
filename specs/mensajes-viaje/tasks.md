---
feature: "mensajes-viaje"
status: draft        # draft | approved
tags: [harness, spec]
---

# Tareas — [[mensajes-viaje]]

> Disciplina TDD. Cada tarea corresponde a un requisito de [[requirements]] y
> tiene siempre los mismos 3 sub-items, en este orden.

## R1 — Validación de sesión, segundo factor y `no-store` en rutas de mensajes

- [ ] (1) Escribir test que falla para R1
- [ ] (2) Implementación mínima que lo pasa
- [ ] (3) Refactor con tests verdes

## R2 — Lectura de conversación por viaje con aislamiento y RLS

- [ ] (1) Escribir test que falla para R2
- [ ] (2) Implementación mínima que lo pasa
- [ ] (3) Refactor con tests verdes

## R3 — Envío de mensaje por monitoreo o cliente (incluido `cliente_lector`) + evento en bitácora

- [ ] (1) Escribir test que falla para R3
- [ ] (2) Implementación mínima que lo pasa, con `EnvioDeAlta` de la 14 (solo clave, sin `If-Match`) (enmienda técnica del leader, 2026-12-16).
- [ ] (3) Refactor con tests verdes

## R4 — Inmutabilidad de mensajes (sin edición ni borrado en API ni en PostgreSQL)

- [ ] (1) Escribir test que falla para R4, incluido el 405 en JSON con `Allow` siguiendo el patrón de la 12 y la 14 (`method_not_allowed_fallback` con `AppError::MetodoNoPermitido`); el `Allow: POST` de las rutas solo-POST lo agrega esta feature (enmienda técnica del leader, 2026-12-16)
- [ ] (2) Implementación mínima que lo pasa
- [ ] (3) Refactor con tests verdes

## R5 — Rechazo `403 sin_permiso` para clientes en rutas de avisos al operador

- [ ] (1) Escribir test que falla para R5
- [ ] (2) Implementación mínima que lo pasa
- [ ] (3) Refactor con tests verdes

## R6 — Registro de aviso al operador, generación de enlace `wa.me` y bitácora

- [ ] (1) Escribir test que falla para R6, incluida la cadena de teléfono `viaje → unidad → operador asignado → operadores.telefonos`, con respaldo en `unidades.telefonos` si no hay operador o teléfono (enmienda técnica del leader, 2026-12-16)
- [ ] (2) Implementación mínima que lo pasa, con `EnvioDeAlta` de la 14 (enmienda técnica del leader, 2026-12-16).
- [ ] (3) Refactor con tests verdes

## R7 — Lectura de campana de mensajes para la otra parte

- [ ] (1) Escribir test que falla para R7
- [ ] (2) Implementación mínima que lo pasa
- [ ] (3) Refactor con tests verdes

## R8 — Marcar mensajes como leídos por usuario (RLS)

- [ ] (1) Escribir test que falla para R8, con `EscrituraDeNotificaciones` de la 12 en las dos marcas, sin clave ni recibo, y `marcar-todas` con cuerpo vacío o `{}` (un campo de más es 400) (enmienda técnica del leader, 2026-12-16)
- [ ] (2) Implementación mínima que lo pasa
- [ ] (3) Refactor con tests verdes

## R9 — Punto de extensión `publicar_aviso_regla` para `motor-reglas`

- [ ] (1) Escribir test que falla para R9, con el evento de la regla con `actor_id` nulo y `regla_proponente` con valor, y el escritor y política solo para `tracker_servicio` de esta feature (enmienda técnica del leader, 2026-12-16)
- [ ] (2) Implementación mínima que lo pasa
- [ ] (3) Refactor con tests verdes

## R10 — Componente `ConversacionViaje` en detalle del viaje y en Mis viajes

- [ ] (1) Escribir test que falla para R10
- [ ] (2) Implementación mínima que lo pasa, con el área de texto de esta feature salvo la variante multilínea que la 15 ya haya dejado en `Campo.tsx` (enmienda técnica del leader, 2026-12-16).
- [ ] (3) Refactor con tests verdes

## R11 — Diálogo «Avisar al operador por WhatsApp» en monitoreo con apertura de `wa.me`

- [ ] (1) Escribir test que falla para R11
- [ ] (2) Implementación mínima que lo pasa
- [ ] (3) Refactor con tests verdes

## R12 — Campana de mensajes en `_cliente` y en `_monitoreo`

- [ ] (1) Escribir test que falla para R12
- [ ] (2) Implementación mínima que lo pasa
- [ ] (3) Refactor con tests verdes

## R13 — Estados cargando, vacío, error, texto largo, 44×44 y Playwright + axe

- [ ] (1) Escribir test que falla para R13
- [ ] (2) Implementación mínima que lo pasa
- [ ] (3) Refactor con tests verdes
