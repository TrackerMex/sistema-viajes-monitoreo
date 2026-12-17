# Informe — Vigencia y tipos del diálogo (19, parte 3)

Fecha: 2026-12-16. Worktree: `.claude/worktrees/enlace-19`. Encargo: `encargo-vigencia.md`.
Solo se tocaron `web/src/lib/api/enlaces.ts`, `web/src/lib/ui/DialogoCompartir.tsx`, sus pruebas
y `web/e2e/enlace-dialogo.spec.ts`. No se tocaron `api/`, `db/`, `publico.ts`,
`VistaPublica.tsx`, `aplicacion.tsx` ni `__root.tsx`. Sin commits. Ninguna conversión con `as`
para tapar diferencias con el contrato.

## 1. Vigencia (R3): solo se manda lo que la persona cambió

Antes, `guardar` mandaba siempre el cuerpo completo y la vigencia se deducía del tiempo que
faltaba (`vigenciaDesde`): con un enlace de 30 días creado hace 25, prender un permiso mandaba
`vigencia: "7d"` y la API respondía 400 sin cambiar nada. Ahora:

- Al cargar un enlace **vigente**, el selector de vigencia queda en «sin cambio»: muestra una
  opción deshabilitada `Sin cambio (vence el DD/MM/AAAA)` con la fecha real de vencimiento. El
  plazo que falta (25 días) no coincide con ninguna opción de creación (24h/7d/30d desde la
  creación), así que no se deduce ninguna: ver la fecha real es claro y guardar por un permiso
  no arrastra un cambio de vigencia que la persona no pidió.
- `PATCH` manda solo lo que cambió respecto del enlace cargado: permisos distintos del valor
  inicial y `vigencia` solo si la persona eligió una opción distinta de «sin cambio».
  «Guardar cambios» queda deshabilitado cuando no hay ningún cambio (con un enlace vencido o
  inexistente, al crear, la vigencia elegida —por defecto `24h`— sí se manda, como antes).
- Al desaparecer el enlace o vencer, el selector vuelve a las tres opciones de creación.

Pruebas nuevas en `web/src/lib/ui/DialogoCompartir.test.tsx` (rojas antes del cambio: la
vigencia deducida era `30d` en el selector y el cuerpo traía los cuatro campos):

- `R3: con un enlace de 30 días creado hace 25, prender un permiso manda solo ese permiso, sin vigencia`
  — selector en `""` con la opción «Sin cambio…» visible; al prender «Nombre del operador» y
  guardar, el cuerpo del PATCH es exactamente `{"mostrar_operador": true}`.
- `R3: cambiar solo la vigencia manda solo la vigencia`
  — cuerpo `{"vigencia": "7d"}` y ningún permiso.

## 2. Tipos del contrato

`enlaces.ts` ya no declara formas locales: `EnlaceDeViaje`, `VigenciaEnlace` y los cuerpos son
`components["schemas"]["EnlaceDelViaje"]`, `["VigenciaDeEnlace"]`, `["EnlaceNuevo"]` y
`["CambioDeEnlace"]` de `web/src/lib/api/tipos.ts`. El hook usa el cliente tipado
(`api.GET`/`POST`/`PATCH`/`DELETE` con `params.path`/`params.header` y `Idempotency-Key` donde
el contrato la pide; `DELETE` sin cabecera, como está en el contrato). El reintento tras un
fallo incierto repite la misma operación tipada con la misma clave y el mismo cuerpo.
No hizo falta ninguna conversión con `as`: el diálogo componía exactamente los campos de
`EnlaceNuevo` al crear y de `CambioDeEnlace` al guardar.

Las respuestas simuladas de las pruebas usan los tipos generados: el fixture del diálogo se
tipó contra el contrato al migrar el hook y, en el e2e, `web/e2e/enlace-dialogo.spec.ts`
declara su enlace simulado como `components["schemas"]["EnlaceDelViaje"]` (y el cuerpo de
crear/actualizar como `EnlaceNuevo`/`CambioDeEnlace`), de modo que un cambio del contrato que
rompa esas formas rompa la compilación de la prueba. El doble de API del arnés de Vitest ahora
responde también por `GET`/`POST`/`PATCH`/`DELETE` tipados (sustituye `{id}` y registra
cabeceras), sin tocar sus aserciones previas salvo la del 401, que ahora cambia un permiso
antes de guardar (con el botón deshabilitado sin cambios, ese clic ya no disparaba la petición).

## 3. Errores del contrato junto a donde ocurren

Cada código llega al `Aviso` del diálogo con el mensaje de la API, conserva lo capturado (el
interruptor cambiado sigue prendido) y no deja reintento pendiente bloqueante. Prueba:
`R11: un %i %s al guardar muestra su mensaje junto al diálogo y conserva lo capturado`, con los
casos 400 `datos_invalidos`, 403 `sin_permiso`, 404 `no_encontrado`, 409 `conflicto`,
413 `cuerpo_demasiado_grande`, 415 `tipo_no_admitido` y 503 `solo_lectura`. El 401 lo sigue
atendiendo el flujo global de sesión (prueba previa
`correccion-3/R16: un 401 con el cliente real lo atiende el flujo global de sesión, sin aviso local`,
sin renombrar y ahora cambiando un permiso antes de guardar).

## Resultados reales

- Rojo → verde: las dos pruebas de vigencia fallaron antes del cambio (selector deducido y
  cuerpo completo) y pasan después; la tabla de errores ya pasaba contra el aviso existente y
  quedó como regresión de cada código.
- `pnpm --dir web test src/lib/ui/DialogoCompartir.test.tsx` → **21 passed**.
- `E2E_PUERTO=4179 pnpm --dir web test:e2e e2e/enlace-dialogo.spec.ts` → **12 passed** (cuatro anchos: 1440/1024/768/390).
- `pnpm --dir web typecheck` → sin errores. `pnpm --dir web lint` → limpio.
- `bash scripts/format` sobre los archivos tocados → aplicado.
