# Implementación de migracion-lectura-viajes

16 de diciembre de 2026 · Entrega integrada con sistema-de-diseno.

## Archivos creados

- `api/src/casos/`, `api/src/db/`, `api/src/domain/` y `api/src/routes/` incorporan listado y detalle de viajes, despachos, seguimiento, origen y destino, unidades y KPI. El contrato HTTP está en `docs/api-v2.md`.
- `db/migrations/0005_lectura_viajes.sql` ajusta los índices y las políticas de lectura. Los planes de consulta están en `db/migrations/README.md`.
- `api/tests/lectura_*.rs`, `viajes_listado.rs`, `esquema_indices.rs` y `comun/lectura.rs` cubren las respuestas, la paridad y el aislamiento. `api/examples/medir_lectura.rs` mide por HTTP contra el volumen sintético local.
- `web/scripts/generar-api.mjs` y `web/src/lib/api/` generan y prueban el contrato, los tipos y el cliente de sesión.

## Archivos modificados y expectativas anteriores

- En `api/tests/esquema_paridad.rs` se actualizan las listas de índices por R24. Se restauran `idx_despachos_created_by`, `idx_origen_destino_cliente`, `fk_viajes_created_by` e `idx_informes_cliente`. Se quita `idx_viaje_tramos_viaje_numero` porque `uq_viaje_tramo` cubre el mismo orden. R25 añade `idx_viajes_fin` para viajes vigentes.
- En `api/tests/auth_rls.rs` el cálculo independiente de filas permitidas incluye las filas sin cliente asociadas a un despacho visible según R21. El caso de seguimiento sin dueño exige que también falte el despacho. Se mantienen los casos de exclusión de clientes ajenos. Una FK explícita exige el mismo despacho. Para una coincidencia textual se exige que el usuario tenga acceso a todos los clientes posibles.
- En `api/tests/comun/clerk.rs` y `salud.rs` se provee el reloj de AppState. En `web/src/lib/auth/prueba/entorno.tsx` el doble de fetch admite un objeto Request. Se conservan las expectativas de sesión anteriores.
- Se actualizaron `api/src/error.rs`, sesión, auth, arranque, manifiestos, archivos de bloqueo, generación y formato. Las decisiones y comandos quedaron en AGENTS §9.4, convenciones, seguridad, stack y verificación. No se introdujeron variables de entorno.

## Requisitos cubiertos

La [matriz de trazabilidad](../specs/migracion-lectura-viajes/traceability.md) registra prueba y commit por cada R1–R28 y E1–E4.

- R1–R4. Método antes de autenticar, token antes de validar la URL, URL antes de consultar permisos. Un método no permitido devuelve 405, una URL inválida devuelve 400 y un pool cerrado devuelve 503. El orden también se comprueba para OpenAPI.
- R5–R18. Paginación estable, filtros, reloj de México, facetas, viajes con tramos y las demás lecturas. El detalle se consulta por id.
- R19–R21 y E1–E3. SQL filtra por cliente además de RLS. Se verifican los dos mecanismos por separado, los vínculos inconsistentes y la función privilegiada. Para un vínculo de seguimiento inválido se exigen las claves de despacho y tramo con valor nulo.
- R22–R23 y E4. Se compararon 52 fotografías de siete endpoints PHP. Los empates solo se normalizan dentro de grupos contiguos. Los seis casos afectados son `lector-un-cliente` y `editor-un-cliente`, cada uno en `obtener_viajes`, `obtener` y `obtener_seguimiento`. Para ambos roles la incidencia solo contiene tipo, severidad y fecha. Se excluyen id, created_at, dirección y notas internas. También se excluyen operador de monitoreo y observaciones de seguimiento. Se conservan las notas del viaje e instrucciones del cliente. La prueba verifica las claves antes de normalizar la foto. El estado de la incidencia se incorpora en la 13.
- R24–R25. Con el índice parcial se reduce el coste del listado. El detalle reutiliza el plan de la consulta que comprueba visibilidad y recupera el viaje. El ajuste `force_generic_plan` es local a la transacción de detalle.
- R26–R28. utoipa 6.0.0 (MIT o Apache-2.0), openapi-typescript 7.13.0 y openapi-fetch 0.17.0 (MIT). El generador usa TypeScript 5.9.3 de desarrollo en la raíz por compatibilidad. La web conserva TypeScript 7.0.2. Se verifican contrato y tipos generados y un solo cierre de sesión ante varios 401.

## Verificación de la entrega

Se midió con el binario de release en Ryzen 5 7535U, 22 GiB y 73 154 viajes sintéticos. Se hizo un calentamiento y 200 peticiones secuenciales por ruta para el 11 de diciembre, con 200 viajes distintos en detalle. Antes del ajuste, el detalle superaba 4 ms de p95. Comando desde `api/` con conexión local a `tracker_volumen` según la guía de medición de `docs/stack.md` §6.3.

```text
cargo run --release --example medir_lectura -- --dia 2026-12-11 --peticiones 200
Listado con tramos y resumen    p50 34.19 ms   p95 35.49 ms   límite 122 ms
Detalle por id                  p50  2.31 ms   p95  2.99 ms   límite   4 ms
cargo test --example medir_lectura    2 aprobadas
```

En `48c57f4`, `./init.sh` terminó con código 0. Pasaron el build, 327 pruebas Rust, 197 pruebas Vitest, lint, formato, typecheck y la auditoría. Cinco pruebas Rust se excluyen por defecto, una contra Clerk real y cuatro de regrabación del PHP. El arnés de entrega integra también el presupuesto de tamaño web de la 6.

### Comprobación de R5–R10 tras el relevo

En una copia temporal de `48c57f4` se cambió una regla de `api/src/db/viajes.rs` por ejecución. Se corrió cada caso de `cargo test --test viajes_listado` con su cambio activo. Las seis pruebas fallaron por la aserción prevista. Con los cambios desactivados pasaron las seis juntas. El informe permite repetir el experimento. El orden histórico de implementación y pruebas de Claude sigue sin verificarse.

| Caso | Cambio temporal | Fallo en viajes_listado.rs |
|---|---|---|
| R5 | Devolver folio vacío | Línea 550, se esperaba TN-0102 |
| R6 | Omitir el filtro de papelera del viaje | Línea 87, aparecieron también 7 y 8 |
| R7 | Buscar siempre texto vacío | Línea 300, q=bajio devolvió ocho viajes en vez de 3, 5 y 6 |
| R8 | Ordenar por fecha de inicio ascendente en reciente | Línea 376, primero 4 en vez de 9 |
| R9 | Fijar el desplazamiento en cero | Línea 472, segunda página de tamaño uno repitió 9 en vez de 1 |
| R10 | Devolver falso para todo retraso de tramo | Línea 199, faltaron 4, 6, 9, 11, 12 y 20 |

## Notas para la revisión

Al retomar la rama de Claude ya existía parte de la implementación de R11–R23. Se completó la cobertura sin atribuirle un ciclo rojo previo que no se pudo verificar. Se reprodujeron fallos de orden de validación, vínculos de origen y destino, campos internos, contrato y latencia antes de sus correcciones. La comprobación usa JWKS simulado y las fotografías existentes. No se usó Clerk real ni se volvió a grabar el PHP. No hay pantallas nuevas en esta entrega.
