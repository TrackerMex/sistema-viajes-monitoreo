---
feature: "mensajes-viaje"
status: approved        # draft | approved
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

- [ ] (1) Escribir test que falla para R3, incluido que el evento `mensaje_enviado` no lleva el texto del mensaje (enmienda técnica del leader, 2026-12-16)
- [ ] (2) Implementación mínima que lo pasa, con `EnvioDeAlta` de la 14 (solo clave, sin `If-Match`) (enmienda técnica del leader, 2026-12-16).
- [ ] (3) Refactor con tests verdes

## R4 — Inmutabilidad de mensajes (sin edición ni borrado en API ni en PostgreSQL)

- [ ] (1) Escribir test que falla para R4, incluido el 405 en JSON con `Allow` y los valores de R4 (`GET, POST` en mensajes con `HEAD` por `sin_head`, `POST` en avisos y marcas, `GET` en la campana) (enmienda técnica del leader, 2026-12-16)
- [ ] (2) Implementación mínima que lo pasa
- [ ] (3) Refactor con tests verdes

## R5 — Rechazo `403 sin_permiso` para clientes en rutas de avisos al operador

- [ ] (1) Escribir test que falla para R5
- [ ] (2) Implementación mínima que lo pasa
- [ ] (3) Refactor con tests verdes

## R6 — Registro de aviso al operador, generación de enlace `wa.me` y bitácora

- [ ] (1) Escribir test que falla para R6, incluida la cadena de teléfono `viaje → unidad → operador asignado → operadores.telefonos`, con respaldo en `unidades.telefonos` si no hay operador o teléfono, y que el evento no lleva teléfono, URL ni texto del aviso (enmienda técnica del leader, 2026-12-16)
- [ ] (2) Implementación mínima que lo pasa, con `EnvioDeAlta` de la 14 (enmienda técnica del leader, 2026-12-16).
- [ ] (3) Refactor con tests verdes

## R7 — Lectura de campana de mensajes para la otra parte

- [ ] (1) Escribir test que falla para R7, incluidos los campos de cada conversación de R7 y `solo_lectura` derivado en el servidor (también `true` con la fase ilegible) (enmienda técnica del leader, 2026-12-16)
- [ ] (2) Implementación mínima que lo pasa
- [ ] (3) Refactor con tests verdes

## R8 — Marcar mensajes como leídos por usuario (RLS)

- [ ] (1) Escribir test que falla para R8, con `EscrituraDeNotificaciones` de la 12 en las dos marcas, sin clave ni recibo, y `marcar-todas` con cuerpo vacío o `{}` (un campo de más es 400) (enmienda técnica del leader, 2026-12-16)
- [ ] (2) Implementación mínima que lo pasa
- [ ] (3) Refactor con tests verdes

## R9 — Punto de extensión `publicar_aviso_regla` para `motor-reglas`

- [ ] (1) Escribir test que falla para R9, con el evento de la regla con `actor_id` nulo y `regla_proponente` con valor, el escritor y política solo para `tracker_servicio` de esta feature, la clave y el nombre visible que recibe del llamador (sin consultar `reglas`), y la ejecución con la conexión del pool sin `SET LOCAL ROLE` (enmienda técnica del leader, 2026-12-16)
- [ ] (2) Implementación mínima que lo pasa
- [ ] (3) Refactor con tests verdes

## R10 — Componente `ConversacionViaje` en detalle del viaje y en Mis viajes

- [ ] (1) Escribir test que falla para R10
- [ ] (2) Implementación mínima que lo pasa, con el área de texto propia de esta feature dentro de `ConversacionViaje` (sobre el `textarea` de shadcn), sin tocar `Campo.tsx` (enmienda técnica del leader, 2026-12-16). En Mis viajes el panel va debajo de `ResumenMisViajes`, no en su slot `acciones` (enmienda técnica del leader, 2026-12-16).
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
