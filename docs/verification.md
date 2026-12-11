# Verification — Cómo demostrar que una feature funciona

> El implementer entrega una feature verificada. El reviewer comprueba por su
> cuenta la misma versión antes de aprobarla.

---

## Qué ejecutar en cada momento

| Momento | Responsable | Verificación |
|---|---|---|
| Arranque de sesión | Leader | `./init.sh --harness-only` comprueba el entorno, las specs, la trazabilidad y el conteo de features. |
| Rojo, verde y refactor | Implementer | Ejecuta los tests del requisito y de los módulos afectados. |
| Entrega de la feature integrada | Implementer | Ejecuta una vez `./init.sh` sin argumentos. En el reporte registra el resultado del build y la suite de esa ejecución. |
| Revisión | Reviewer | Ejecuta personalmente `./init.sh` sin argumentos y registra su propio resultado antes de aprobar. |
| Cierre administrativo | Leader | Tras actualizar `feature_list.json` y `STATUS.md`, ejecuta `./init.sh --harness-only`. |

Configura en `init.config.sh` el build y la suite completa del proyecto. El
init completo mide instalación, build y tests por separado. Si faltan
dependencias para empezar el ciclo TDD, instálalas con el comando del proyecto.

Por ejemplo, con Jest puedes ejecutar `pnpm exec jest --runTestsByPath <archivo>`
desde el paquete de Nest o el de Expo. Si cambia el contrato de un endpoint,
incluye tanto las pruebas del servidor como las del cliente que lo consume.
Si hay cambios de código, tests o configuración después de la revisión,
verifica y revisa de nuevo la versión que se va a entregar.

---

## Disciplina TDD

Esta es la regla central de verificación de este harness, no una sugerencia:

1. **El implementer escribe el test ANTES que el código.** Por cada requisito
   `R<n>` de `specs/<feature>/requirements.md`: primero un test que falla
   (rojo), después la implementación mínima que lo pasa (verde), después
   refactor manteniendo los tests en verde. Esto es exactamente el checklist
   de `specs/<feature>/tasks.md`.
2. **Cada test nombra su requisito.** Convención: `describe('R1: ...', ...)`
   o el equivalente idiomático del framework de test de `Rust (Axum + SQLx) + React (Vite + TanStack) + PostgreSQL`
   (documentado en `docs/conventions.md`).
3. **El reviewer verifica en el diff/historia** que los tests existen y
   nombran los R-ids correctos — no le basta con que "algo" tenga cobertura.
   Si una feature no tiene tests que nombren sus requisitos, el reviewer
   **rechaza**, sin excepción.
4. **`specs/<feature>/traceability.md` se actualiza en cada commit**, nunca
   al final: cada fila pasa de "pendiente" a `test::nombre` + `hash commit`
   tan pronto ese requisito queda verde.

---

## Verificaciones propias de este proyecto

Además de los tests de cada requisito, toda feature que toque la API cumple
las que le apliquen:

| Verificación | Cuándo | Cómo |
|---|---|---|
| **Paridad con PHP** | toda feature `migracion-*` que porte un endpoint | misma consulta sobre el mismo seed: PHP contra MariaDB (`legacy-db`) y Rust contra Postgres importado; mismos datos (el mapeo de campos se documenta en `docs/api-v2.md`) |
| **Aislamiento por cliente** | toda ruta que un rol cliente puede llamar | un `cliente_*` con el cliente A no ve, no cuenta y no escribe nada del cliente B (404), con filtro en la consulta **y** con RLS (la prueba desactiva el filtro y comprueba que RLS lo detiene) |
| **Regla de oro** | toda ruta que escribe tramos | un rol cliente que manda una columna real, GPS, `operador_monitoreo` o una incidencia recibe 403 y la base no cambia |
| **Bitácora de eventos** | toda escritura | el evento existe con usuario, acción, antes y después |
| **Importador** | `migracion-importador` y cada sincronización | conteos y sumas de verificación por tabla iguales en MariaDB y Postgres; las fechas convertidas con `-06:00` |
| **Pantallas** | toda feature con interfaz | capturas con Playwright a 1440 y 390 px comparadas con `docs/referencia/`; estados de `docs/visual-direction.md` §6; contraste AA y teclado |

## Verificación por feature

### Feature 1 — migracion-preparacion

```bash
docker compose -f compose.dev.yml up -d --wait db legacy-db
cd api && cargo run &                                  # API en :8080
curl -s localhost:8080/api/v2/salud                    # {"estado":"ok", …}
./init.sh                                              # build, tests, lint, formato en verde
```

---

## Notas para el implementer

- No declares done solo porque el build pasa. Prueba los casos edge (errores,
  permisos, condiciones límite).
- Los scripts de verificación manual (curl, CLI, etc.) no sustituyen a los
  tests automáticos exigidos por la disciplina TDD.
- Si alguna verificación falla, documenta por qué en `progress/impl_<feature>.md`
  antes de reportar al leader.
