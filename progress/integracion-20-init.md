# Init completo de la unión 20 (`integracion/mapa-20`)

Corrida de verificación sobre la fusión `b507993`
(`feat/mapa-en-vivo` sobre `main`, con portal 0015, importar 0017 y
mensajes 0018 ya fusionados, más el mapa 0021/0022).

- Base creada para esta corrida: `tracker_dev_20_integracion` en la
  instancia `127.0.0.1:5437`, con las 20 migraciones de `db/migrations`
  (0001–0018, 0021, 0022) aplicadas y registradas en `_sqlx_migrations`
  con checksum SHA-384 por archivo (psiql con `ON_ERROR_STOP`, sin
  recrear contenedores).
- Comando:
  `DATABASE_URL=postgres://tracker:tracker@localhost:5437/tracker_dev_20_integracion E2E_PUERTO=4189 CARGO_TARGET_DIR=/home/pakotako/.cache/tracker-copias/mapa-20-integracion CARGO_BUILD_JOBS=4 ./init.sh`
- Log: `/home/pakotako/.cache/tracker-copias/mapa-20-integracion/init-20c.log`.

## Veredicto: salida 0, «Todo verde»

| Fase | Resultado |
|---|---|
| `cargo test` | 1173 pasan, 0 fallan, 6 ignoradas, en 100 suites |
| Vitest | 123 archivos, 1283 pruebas pasan |
| Lint (`clippy -D warnings` + oxlint) | En verde |
| Formato (`scripts/format --check`) | En verde |
| Typecheck (`tsc --noEmit`) | En verde |
| Auditoría de dependencias | Sin vulnerabilidades sobre el umbral (347 crates) |

La fase de pruebas tardó 5596 s. Hubo dos corridas previas sobre el mismo
árbol: la primera murió a los 3600 s por el timeout de la herramienta que
la lanzó (sin fallas registradas) y la segunda salió en 1 solo por
formato (los `mod.rs` resueltos y `db/migrations/README.md` aún no estaban
pasados por el formateador), con las pruebas ya en verde. Esta tercera
corrida, con el formato aplicado, es la que consta.

## Ajuste necesario para el verde (va en el mismo commit que este informe)

La primera corrida destapó un único rojo determinista, de la unión:

- `DialogoAvisoOperador.test.tsx::R11`: `campoListo()` buscaba el campo
  «Mensaje para el operador» al instante tras abrir el diálogo, pero la
  unión conserva el `Dialogo` diferido de la 20 (carga perezosa de
  `DialogoInterno`), así que el campo aún no existe en ese momento. En
  la rama de mensajes el diálogo era síncrono y la prueba pasaba. Se
  corrigió la prueba para esperar con `findByLabelText`, sin tocar el
  componente. Verificado aislado (11/11 en ese archivo) y en el init
  completo de arriba (Vitest 1283/1283).

El resto de archivos de este commit son solo formato
(`scripts/format`) sobre los `mod.rs` fusionados, `openapi.rs`,
`db/migrations/README.md`, las pruebas web tocadas por la unión y
`mis-viajes.tsx`: reordenan declaraciones y ajustan el formato que la
resolución de conflictos dejó, sin cambios de comportamiento.
