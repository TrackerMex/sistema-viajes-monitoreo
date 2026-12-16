---
feature: "migracion-convivencia-lectura"
status: draft # draft | approved
tags: [harness, spec]
---

# Tareas — [[migracion-convivencia-lectura]]

> Disciplina TDD. Cada tarea corresponde a un requisito de [[requirements]] y
> tiene siempre los mismos 3 sub-items, en este orden.
>
> **Antes de R1:**
>
> - Las decisiones del 2026-12-16 ya están en [[requirements]] («Decisiones»). Los datos pendientes del humano (subdominio, Hostinger, plan de Sentry) no bloquean ninguna tarea: solo el despliegue y la prueba real.
> - `migracion-lectura-viajes` en `done` (rutas, `AppState.reloj`, OpenAPI y `base_no_disponible`) y `sistema-de-diseno` en `done` (`MarcoApp`, `Aviso`, `Boton`).
> - `docker compose -f compose.dev.yml down -v` y volver a levantar las bases cuando llegue la migración de esta feature.
>
> **Orden sugerido** (lo que reusan 13 y las demás va primero):
>
> 1. R11, R12, R13 y R25: la migración de esta feature (capacidad, `tracker_cambiar_fase`, `tracker_servicio`), `db/fase.rs`, la guarda, los códigos de los comandos y los roles.
> 2. R20 y R24: `GET /api/v2/fase`, OpenAPI, tipos y `useFase()`.
> 3. R19: el catálogo (7 → 5).
> 4. R14, R15, R16, R18 y R17: el refresco y sus alertas (con `api/src/alertas/` y el transporte de Sentry).
> 5. R21: la tarea de atraso y los errores 500.
> 6. R5, R6, R7, R8 y R9: servir la web, compresión y cabeceras.
> 7. R22 y R23: `EstadoDatos` en `MarcoApp`.
> 8. R3, R1, R2 y R4: `tracker-api salud`, `Dockerfile`, `.dockerignore` y `compose.produccion.yml`.
> 9. R27 y R26: los dos scripts; R29: el job del CI.
> 10. R10: al final, con la configuración de Playwright de `pantalla-inicio` (si esa feature no está en `done`, R10 es lo único que espera).
> 11. R28 y los entregables: `docs/despliegue.md` y los demás documentos de [[requirements]]; la prueba real en producción la hace el humano con el implementer después de aprobar la feature en el ensayo.

## Avance local del 16 de diciembre

La [trazabilidad](traceability.md) identifica la prueba y el commit de cada requisito.
Las casillas reflejan el último resultado local disponible para cada bloque. Las que
siguen abiertas requieren la comprobación indicada antes de dar por verificada la entrega.

- La ejecución de Rust anterior a la integración de Inicio registró 366 pruebas aprobadas,
  cinco ignoradas y una excluida. Se excluyó únicamente la comprobación de migraciones de
  `api/tests/entorno_dev.rs`. Las 30 pruebas de los siete archivos `convivencia_*.rs`
  pasaron, incluida la de cabeceras de R8.
- En el volumen sintético, el incremental terminó con código 0 en 11.2 s y un máximo de
  14 MiB. El ensayo aislado previo a Inicio pasó 30 comprobaciones según el registro
  de coordinación. La imagen de ese ensayo pesó 72 891 162 bytes. Los ocho casos con
  dobles de `scripts/prueba-convivencia` pasaron. Zizmor informó cero hallazgos y una
  supresión.
- Falta repetir la entrega integrada sin excluir migraciones, verificar los cambios de
  bloqueo, alertas y permisos, pasar Vitest y Playwright con Inicio, revisar la línea de
  datos a 390 y 1440 px y repetir la construcción y el ensayo con la misma versión.
- La prueba real se realiza por separado, con autorización y los datos de DNS, Hostinger,
  Dokploy, Clerk y Sentry. Se documentarán las verificaciones HTTPS con límite, diez ciclos
  de refresco, consumo en reposo, CSP con Clerk real, vuelta atrás y reactivación.
  El ensayo local y los dobles no demuestran estos resultados.

## R1 — Imagen de varias etapas, sin root ni shell, menos de 100 MB

- [x] (1) Escribir test que falla para R1
- [x] (2) Implementación mínima que lo pasa
- [ ] (3) Refactor con tests verdes

## R2 — Contexto de construcción por lista blanca, sin secretos en la imagen

- [x] (1) Escribir test que falla para R2
- [x] (2) Implementación mínima que lo pasa
- [ ] (3) Refactor con tests verdes

## R3 — `tracker-api salud` como chequeo del servidor

- [x] (1) Escribir test que falla para R3
- [x] (2) Implementación mínima que lo pasa
- [x] (3) Refactor con tests verdes

## R4 — `compose.produccion.yml`: servidor y refresco endurecidos

- [x] (1) Escribir test que falla para R4
- [x] (2) Implementación mínima que lo pasa
- [ ] (3) Refactor con tests verdes

## R5 — Servir `web/dist`: archivos, `index.html`, 404 y rutas que salen de `WEB_DIR`

- [x] (1) Escribir test que falla para R5
- [x] (2) Implementación mínima que lo pasa
- [x] (3) Refactor con tests verdes

## R6 — Compresión brotli y gzip

- [x] (1) Escribir test que falla para R6
- [x] (2) Implementación mínima que lo pasa
- [x] (3) Refactor con tests verdes

## R7 — Nonce por respuesta y CSP de `index.html`

- [x] (1) Escribir test que falla para R7
- [x] (2) Implementación mínima que lo pasa
- [x] (3) Refactor con tests verdes

## R8 — Cabeceras de seguridad en toda respuesta

- [x] (1) Escribir test que falla para R8
- [x] (2) Implementación mínima que lo pasa
- [x] (3) Refactor con tests verdes

## R9 — Sin CORS

- [x] (1) Escribir test que falla para R9
- [x] (2) Implementación mínima que lo pasa
- [x] (3) Refactor con tests verdes

## R10 — La web pasa el nonce a Clerk y a Base UI, sin violaciones de CSP (Playwright)

- [x] (1) Escribir test que falla para R10
- [ ] (2) Implementación mínima que lo pasa
- [ ] (3) Refactor con tests verdes

## R11 — Capacidad de escritura nativa apagada, `tracker_cambiar_fase` y bloqueo de fase

- [x] (1) Escribir test que falla para R11
- [x] (2) Implementación mínima que lo pasa
- [x] (3) Refactor con tests verdes

## R12 — Guarda común 503 `solo_lectura` con mensaje neutro y relectura en la transacción

- [x] (1) Escribir test que falla para R12
- [x] (2) Implementación mínima que lo pasa
- [x] (3) Refactor con tests verdes

## R13 — Comandos heredados con bloqueo de fase: códigos 1, 4 y 5

- [x] (1) Escribir test que falla para R13
- [x] (2) Implementación mínima que lo pasa
- [ ] (3) Refactor con tests verdes

## R14 — `tracker-api refrescar`: argumentos, entorno y TLS

- [x] (1) Escribir test que falla para R14
- [x] (2) Implementación mínima que lo pasa
- [x] (3) Refactor con tests verdes

## R15 — Arranque del refresco: migraciones y cuenta de MariaDB de solo `SELECT`

- [x] (1) Escribir test que falla para R15
- [x] (2) Implementación mínima que lo pasa
- [x] (3) Refactor con tests verdes

## R16 — Ciclo: incremental, completo ante 2, Clerk y limpieza

- [x] (1) Escribir test que falla para R16
- [x] (2) Implementación mínima que lo pasa
- [ ] (3) Refactor con tests verdes

## R17 — Alertas del ciclo, sin datos personales

- [x] (1) Escribir test que falla para R17
- [x] (2) Implementación mínima que lo pasa
- [ ] (3) Refactor con tests verdes

## R18 — SIGTERM: lo confirmado queda, Clerk no se deshace y se concilia

- [x] (1) Escribir test que falla para R18
- [x] (2) Implementación mínima que lo pasa
- [ ] (3) Refactor con tests verdes

## R19 — `despachos` y `unidades` por `updated_at`

- [x] (1) Escribir test que falla para R19
- [x] (2) Implementación mínima que lo pasa
- [ ] (3) Refactor con tests verdes

## R20 — `GET /api/v2/fase`

- [x] (1) Escribir test que falla para R20
- [x] (2) Implementación mínima que lo pasa
- [x] (3) Refactor con tests verdes

## R21 — Alertas del servidor: atraso del refresco y errores 500

- [x] (1) Escribir test que falla para R21
- [x] (2) Implementación mínima que lo pasa
- [ ] (3) Refactor con tests verdes

## R22 — Línea de solo lectura con la hora de los datos

- [x] (1) Escribir test que falla para R22
- [x] (2) Implementación mínima que lo pasa
- [ ] (3) Refactor con tests verdes

## R23 — Estados de la línea: atrasado, sin copia, cargando, error y contenido largo

- [x] (1) Escribir test que falla para R23
- [x] (2) Implementación mínima que lo pasa
- [ ] (3) Refactor con tests verdes

## R24 — `useFase()`: una sola consulta, invalidación y 503

- [x] (1) Escribir test que falla para R24
- [x] (2) Implementación mínima que lo pasa
- [ ] (3) Refactor con tests verdes

## R25 — Rol de la API y `tracker_servicio`: identidad dentro y fuera de sesión

- [x] (1) Escribir test que falla para R25
- [x] (2) Implementación mínima que lo pasa
- [ ] (3) Refactor con tests verdes

## R26 — `scripts/ensayo-convivencia`

- [x] (1) Escribir test que falla para R26
- [x] (2) Implementación mínima que lo pasa
- [ ] (3) Refactor con tests verdes

## R27 — `scripts/convivencia-verificar`

- [x] (1) Escribir test que falla para R27
- [x] (2) Implementación mínima que lo pasa
- [ ] (3) Refactor con tests verdes

## R28 — Volver atrás durante la convivencia

- [ ] (1) Escribir test que falla para R28
- [ ] (2) Implementación mínima que lo pasa
- [ ] (3) Refactor con tests verdes

## R29 — Job `imagen` en el CI

- [x] (1) Escribir test que falla para R29
- [x] (2) Implementación mínima que lo pasa
- [ ] (3) Refactor con tests verdes
