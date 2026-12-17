# Informe — `entidad_nombre` en los eventos de catálogo del portal (R7, enmienda)

## Qué se hizo

**API** (`api/src/db/eventos.rs`, en la CTE `detalle` de la lectura global,
sin tocar el plan por fecha de `visibles` de B1): `entidad_nombre` pasa de
ser solo `usuarios.nombre` a un `COALESCE` sobre uniones que comparan
también la entidad, así un mismo número no cruza tablas:

- `entidad = 'usuario'` → `usuarios.nombre` (como ya estaba).
- `entidad = 'unidad'` → `unidades.economico`.
- `entidad = 'operador'` → `operadores.nombre`.
- `entidad = 'contacto'` → `directorio_monitoreo.nombre`.
- `entidad IN ('ruta', 'tramo_catalogo')` → `NULLIF(btrim(tramos_catalogo.etiqueta), '')`
  (etiqueta vacía o de puros espacios: el campo se omite, queda `null`).

Valores de `entidad` comprobados contra los escritores antes de escribir:
`unidad` (`casos/catalogos/unidades.rs:187,274`), `operador`
(`operadores.rs:104,177,245`), `contacto` (`contactos.rs:207,262,298`),
`ruta` (`casos/catalogos/rutas.rs:71`, `casos/viajes/programacion.rs:247`) y
`tramo_catalogo` (histórico de `uso_ruta`, migración `0008`). Solo se lee el
nombre/económico/etiqueta actuales: ningún teléfono ni correo puede salir
por ahí, y un registro que ya no existe deja el campo `null` (LEFT JOIN).

**Web:** la pantalla general ya mostraba `· {entidad_nombre}` junto a la
acción (`BitacoraGeneral.tsx:397-400`, prueba M2 de la 24), así que no hizo
falta tocar el componente: con el campo nuevo, una baja de operador se lee
«Operador dado de baja · Juan Pérez» aunque su cambio solo diga
`Activo: Sí → No`. No se repite nada en la misma línea: el nombre va junto
a la acción y los cambios van en su propia celda, igual que con las
cuentas. La bitácora **del viaje** no usa estos eventos de catálogo
(`viaje_id` nulo en ellos; allí mandan folio y tramo), así que no cambió.

**Contrato:** `entidad_nombre` ya existía en el esquema como opcional;
`pnpm generar:api` no dejó cambios en `openapi.json` ni `tipos.ts`.
Sí se actualizó la descripción de la ruta en `docs/api-v2.md` (antes decía
«solo cuando `entidad` es `"usuario"`»).

## Pruebas (primero en rojo)

- `api/tests/bitacora_global.rs::r7_union_entidad_nombre_en_eventos_de_catalogo`
  (nueva; dio rojo antes del cambio con `entidad_nombre = Null` para el
  operador): siembra el escenario de lectura y ocho eventos con la forma
  real de los escritores — `operador_baja` (3, Alberto Nava Ruiz),
  `contacto_baja` (Mariana Torres), `unidad_reactivada` (5, LB-209),
  `ruta_oculta` y `uso_ruta` (la ruta LEO-QRO, por `ruta` y por
  `tramo_catalogo`), referencia inexistente (999999 → `null`), ruta con
  etiqueta vacía (→ `null`), y el número `4` como unidad (LB-202) y como
  operador (Operador Dado de Baja) sin cruzarse — y afirma que ningún
  teléfono ni correo del escenario (`4775000010`,
  `embarques@example.com`, `4770000000`) aparece en la respuesta.
- `web/src/routes/_monitoreo/-bitacora.test.tsx::unión 15: una baja de operador del portal se lee con el nombre del operador, aunque el cambio no lo diga`
  (nueva): el evento `operador_baja` con `entidad_nombre` se muestra con
  «Operador dado de baja» y «· Juan Pérez».

## Resultados reales

- `CARGO_BUILD_JOBS=3 cargo test --test bitacora_global` (base de pruebas
  del puerto 5435, una corrida): **17/17** (16 de la 24 + la nueva).
  No se corrió la suite completa de Rust, como pide el encargo.
- `cargo clippy --all-targets -- -D warnings`: limpio. `cargo fmt --check`: 0.
- `pnpm typecheck`: 0. `pnpm lint`: 0. `pnpm test`: **921/921 en 89
  archivos**. `pnpm build`: ok, paquete principal 489,33 kB (< 500 000).
- `bash scripts/format --check`: exit 0.
- `generar:api`: sin cambios en el contrato.
- `specs/migracion-portal-cliente/traceability.md`: fila R7 actualizada con
  las dos pruebas nuevas y «pendiente» en el commit. Sin commit de nada.

Archivos tocados: `api/src/db/eventos.rs`, `api/tests/bitacora_global.rs`,
`web/src/routes/_monitoreo/-bitacora.test.tsx`, `docs/api-v2.md`,
`specs/migracion-portal-cliente/traceability.md` y este informe. Nada en
`legacy/`.
