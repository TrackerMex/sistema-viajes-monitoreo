---
feature: "migracion-inventario-legacy"
status: approved     # draft | approved
tags: [harness, spec]
---

# Tareas — [[migracion-inventario-legacy]]

> Disciplina TDD. Cada tarea corresponde a un requisito de [[requirements]] y
> tiene siempre los mismos 3 sub-items, en este orden.
>
> **Antes de R1:** las ayudas de prueba de [[design]] («Pruebas»):
>
> - `api/tests/comun/inventario.rs`: lector del Markdown (secciones, tablas y campos en negritas);
> - `api/tests/comun/legacy.rs`: archivos PHP, sha256, selectores, inclusiones y escrituras SQL;
> - `api/tests/comun/maria.rs`: `ESCENARIO` y la carga con la fecha ancla;
> - `sha2` y `regex-automata` en `[dev-dependencies]` (ya están en `Cargo.lock`);
> - un `docs/api-legacy.md` con solo los encabezados de sección, para que las pruebas empiecen en rojo.
>
> **Rojo en una feature de documentación:** la prueba de cada requisito se
> escribe primero y falla contra el inventario vacío o incompleto. Después se
> llena la parte del inventario que la pone en verde.
>
> **Orden sugerido:**
>
> 1. R1–R4 (completitud): la tabla «Archivos» con huellas y clases.
> 2. R5–R9 (contenido): el índice y el detalle, por grupos en paralelo. Cada subagente escribe en `progress/inventario_<grupo>.md` y el implementer integra ([[design]], «Cómo recorrer legacy»).
> 3. R10–R14 (marcas y secretos).
> 4. R16 (guardas del script con `docker` falso), luego R15 (`compose.fixtures.yml`, escenario y reloj) y R24 (escenario importable).
> 5. R17–R19 (casos, formato y normalización); primera grabación.
> 6. R20 y R25 (lecturas que escriben, archivos que no son endpoints).
> 7. R21–R22 (consistencia con el inventario y datos del escenario).
> 8. R23 (`--verificar`).
> 9. Entregables de documentación de [[requirements]]: `docs/security.md`, `docs/verification.md`, `AGENTS.md`, `docs/stack.md` y `docs/PLAN.md`.

## R1 — Los archivos PHP de legacy y la tabla «Archivos» son el mismo conjunto

- [x] (1) Escribir test que falla para R1
- [x] (2) Implementación mínima que lo pasa
- [x] (3) Refactor con tests verdes

## R2 — Un sha256 distinto al de la tabla hace fallar la prueba y nombra el archivo

- [x] (1) Escribir test que falla para R2
- [x] (2) Implementación mínima que lo pasa
- [x] (3) Refactor con tests verdes

## R3 — La clase de cada archivo es coherente: `endpoint`, `biblioteca`, `sin-uso` o `consola`

- [ ] (1) Escribir test que falla para R3
- [ ] (2) Implementación mínima que lo pasa
- [ ] (3) Refactor con tests verdes

## R4 — Todo literal comparado con `$action`, `$accion` o `$tipo` está en un selector o justificado

- [ ] (1) Escribir test que falla para R4
- [ ] (2) Implementación mínima que lo pasa
- [ ] (3) Refactor con tests verdes

## R5 — El índice tiene ID únicos y bien formados, vocabularios cerrados y un detalle por fila

- [ ] (1) Escribir test que falla para R5
- [ ] (2) Implementación mínima que lo pasa
- [ ] (3) Refactor con tests verdes

## R6 — El detalle no deja campos vacíos, nombra tablas y columnas que existen y cita líneas reales

- [ ] (1) Escribir test que falla para R6
- [ ] (2) Implementación mínima que lo pasa
- [ ] (3) Refactor con tests verdes

## R7 — Toda tabla que el PHP escribe (o altera) aparece en algún Escribe (o efecto lateral)

- [ ] (1) Escribir test que falla para R7
- [ ] (2) Implementación mínima que lo pasa
- [ ] (3) Refactor con tests verdes

## R8 — La Feature de cada endpoint existe en `feature_list.json` o es `retiro-propuesto` con motivo

- [ ] (1) Escribir test que falla para R8
- [ ] (2) Implementación mínima que lo pasa
- [ ] (3) Refactor con tests verdes

## R9 — «Integraciones» lista cada host, variable de servicio y webhook de legacy

- [ ] (1) Escribir test que falla para R9
- [ ] (2) Implementación mínima que lo pasa
- [ ] (3) Refactor con tests verdes

## R10 — `duplicada` en las acciones con el mismo nombre en los dos repos, y siempre simétrica

- [ ] (1) Escribir test que falla para R10
- [ ] (2) Implementación mínima que lo pasa
- [ ] (3) Refactor con tests verdes

## R11 — `sin-filtro-cliente` si y solo si un rol de cliente entra sin filtro (`ninguno` o `parcial`)

- [ ] (1) Escribir test que falla para R11
- [ ] (2) Implementación mínima que lo pasa
- [ ] (3) Refactor con tests verdes

## R12 — `regla-de-oro` si y solo si un `editor` o `lector` puede escribir una columna de monitoreo

- [ ] (1) Escribir test que falla para R12
- [ ] (2) Implementación mínima que lo pasa
- [ ] (3) Refactor con tests verdes

## R13 — `sin-sesion`, `cors-abierto`, `diagnostico` y `escala-privilegios` según sus reglas

- [ ] (1) Escribir test que falla para R13
- [ ] (2) Implementación mínima que lo pasa
- [ ] (3) Refactor con tests verdes

## R14 — Ni hashes, ni JWT, ni secretos, ni webhooks, ni claves de Google en inventario, casos o fotografías

- [ ] (1) Escribir test que falla para R14
- [ ] (2) Implementación mínima que lo pasa
- [ ] (3) Refactor con tests verdes

## R15 — Grabación con MariaDB propio, apps sin cambios, escenario nuevo y reloj fijo en la fecha ancla

- [ ] (1) Escribir test que falla para R15
- [ ] (2) Implementación mínima que lo pasa
- [ ] (3) Refactor con tests verdes

## R16 — El script no admite otro destino; una opción desconocida sale con 1 sin llamar a `docker`

- [x] (1) Escribir test que falla para R16
- [x] (2) Implementación mínima que lo pasa
- [x] (3) Refactor con tests verdes

## R17 — Casos mínimos por endpoint de lectura (y por login), una fotografía por caso

- [ ] (1) Escribir test que falla para R17
- [ ] (2) Implementación mínima que lo pasa
- [ ] (3) Refactor con tests verdes

## R18 — Formato completo de cada fotografía y huellas al día del escenario y del PHP

- [ ] (1) Escribir test que falla para R18
- [ ] (2) Implementación mínima que lo pasa
- [ ] (3) Refactor con tests verdes

## R19 — Normalización cerrada (JWT, hora de PHP, BOM, lo declarado) y anotada

- [ ] (1) Escribir test que falla para R19
- [ ] (2) Implementación mínima que lo pasa
- [ ] (3) Refactor con tests verdes

## R20 — Una lectura que cambia la base hace fallar la grabación; las lecturas con escritura se graban sobre base restaurada

- [ ] (1) Escribir test que falla para R20
- [ ] (2) Implementación mínima que lo pasa
- [ ] (3) Refactor con tests verdes

## R21 — Sesión, roles y CORS del inventario coinciden con lo que respondió el PHP

- [ ] (1) Escribir test que falla para R21
- [ ] (2) Implementación mínima que lo pasa
- [ ] (3) Refactor con tests verdes

## R22 — El escenario tiene datos para cada lectura y solo correos de dominios reservados

- [ ] (1) Escribir test que falla para R22
- [ ] (2) Implementación mínima que lo pasa
- [ ] (3) Refactor con tests verdes

## R23 — `--verificar` regraba en una carpeta temporal y solo sale con 0 si todo es igual

- [ ] (1) Escribir test que falla para R23
- [ ] (2) Implementación mínima que lo pasa
- [ ] (3) Refactor con tests verdes

## R24 — El escenario con la fecha ancla se importa con `importar completo` y código 0

- [ ] (1) Escribir test que falla para R24
- [ ] (2) Implementación mínima que lo pasa
- [ ] (3) Refactor con tests verdes

## R25 — Bibliotecas, `sin-uso` y `consola` responden por HTTP lo que dice su clase

- [ ] (1) Escribir test que falla para R25
- [ ] (2) Implementación mínima que lo pasa
- [ ] (3) Refactor con tests verdes
