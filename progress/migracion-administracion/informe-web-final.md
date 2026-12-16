# Informe — las tres fallas de la verificación completa (14)

Fecha: 2026-12-16. Worktree: `.claude/worktrees/administracion-14`. Sin commits.
No se tocó `api/`, `db/` ni las specs. La prueba del presupuesto
(`salida-del-build.test.ts`) no se modificó y el límite tampoco subió.

## 1. Paquete principal de 534 724 bytes (R32) — causa y arreglo

**Causa.** Las tres rutas hijas de Administración exportaban, además de `Route`,
el componente de la vista que usan sus pruebas: `VistaResumenAdmin`
(`routes/_monitoreo/admin/index.tsx`), `VistaClientesAdmin`
(`routes/_monitoreo/admin/clientes.tsx`) y `VistaUsuariosAdmin`
(`routes/_monitoreo/admin/usuarios.tsx`). Con un export extra, el divisor de
TanStack Router (`autoCodeSplitting: true` en `vite.config.ts`) no saca la
vista del paquete principal: al construir con sourcemap, el chunk de entrada
(534 134 bytes en disco) contenía sin dividir los tres archivos de ruta,
`lib/ui/admin/{Resumen,Clientes,Usuarios}.tsx`, `lib/api/administracion.tsx` y
`lib/dominio/administracion.ts` (duplicados en los chunks perezosos pequeños).
En rutas normales (p. ej. `inicio.tsx`) esos componentes sí van solo al chunk
perezoso (`inicio-*.js`) y no aparecen en el principal.

**Arreglo.** Las tres vistas salieron de los archivos de ruta a
`web/src/lib/ui/admin/VistaResumen.tsx`, `VistaClientes.tsx` y
`VistaUsuarios.tsx` (mismo código, solo cambian las rutas relativas de import).
Cada archivo de ruta quedó exportando únicamente `Route`, como el resto de las
rutas. Las pruebas que importaban las vistas desde la ruta ahora las importan
desde `lib/ui/admin/`: `rutas.test.tsx` y `Usuarios.test.tsx`.

**Tamaño.**

| | Antes | Después |
|---|---|---|
| Chunk principal (medido por la prueba R32) | **534 724 bytes** (límite 500 000) | ≤ 500 000 (prueba en verde) |
| Archivo `index-*.js` en disco | 534 134 bytes | **485 159 bytes** |

Después, Administración vive en chunks perezosos que solo se cargan al abrir
`/admin`: `usuarios-*.js` (~16,4 kB), `clientes-*.js` (~10,5 kB),
resumen (~4,3 kB), `administracion-*.js` (~2,5 kB + ~1,7 kB) y el layout
`admin-*.js` (~1,6 kB), medidos en la construcción con sourcemap. El chunk
principal ya solo conserva las definiciones de ruta de admin (archivos
delgados de ~15 líneas), sin `lib/ui/admin/` ni `lib/api/administracion`.

Prueba: `salida-del-build.test.ts::R32: el bundle principal pesa 500 000 bytes
como máximo, sin Clerk, y Clerk va en otro chunk` — roja antes con
«el bundle principal pesa 534724 bytes (límite 500000)», verde después, sin
tocar la prueba.

## 2. Destino «Administración» en la lista del admin (R33)

`web/src/lib/auth/pantallas-existentes.test.tsx`: la lista esperada para
`admin` ahora termina con `"Administración"` (así llega en la práctica:
`DESTINOS_DE_ADMIN` en `web/src/lib/navegacion.ts:29-34`). La rama de
`cliente_lector` de esa misma prueba no cambió y sigue esperando solo
`["Mis viajes", "Mis solicitudes"]`.

«Monitorista y cliente no la ven» ya estaba cubierto y sigue en verde:
`navegacion.test.ts::R19: destino Administración > solo está en
DESTINOS_DE_ADMIN y solo llega al grupo administrador` afirma que
`DESTINOS_DE_MONITOREO`, `DESTINOS_DE_CLIENTE` y `destinosDeMonitoreo(false)`
no contienen «Administración». No hizo falta tocar código de destinos.

## 3. `marco-incidencias` no encontraba el enlace en 1 s (R32) — misma causa que en la 12

La primera prueba del archivo (`marco-incidencias.test.tsx:20-26`) espera el
enlace con `findByRole("link", { name: "Incidencias, 114 activas" })` sin
timeout explícito: el nombre accesible solo aparece cuando la consulta del
contador resuelve, y esa primera prueba paga el arranque de la aplicación. Es
el mismo mecanismo demostrado en la rama 12: el `asyncUtilTimeout` por defecto
de Testing Library es 1000 ms.

Medido aquí antes del arreglo (duración de esa primera prueba, reporte JSON):

- Sola ×3: pasa 3/3, en 576 / 669 / 929 ms.
- 4 procesos propios en paralelo (prueba sola) ×2 rondas: pasa 8/8, en
  928–1159 ms — ya rozando el segundo de la espera.
- 4 procesos en paralelo (archivo completo) ×2 rondas: pasa 8/8, primera
  prueba en 853–1246 ms.

No reproduje el fallo en esas corridas (la máquina estaba menos cargada que en
el `./init.sh` del registro, cuyo import tracked 248 módulos en 89,7 s), pero
la firma es idéntica a la de la 12 y a la del log: primera prueba del archivo,
espera por defecto de 1 s, pantalla ya montada con el contador aún sin
resolver («Unable to find role="link" and name "Incidencias, 114 activas"»).

**Arreglo:** el cambio exacto de la rama 12 en
`web/src/lib/auth/prueba/entorno.tsx` (`configure({ asyncUtilTimeout: 4000 })`
en `usarEntornoDePrueba()`, con su comentario). Tras aplicarlo, el archivo
quedó **byte a byte idéntico** al de `feat/migracion-notificaciones` (diff
vacío), así que ambas ramas se unen sin choque en este archivo.

## Archivos

- Nuevos: `web/src/lib/ui/admin/VistaResumen.tsx`, `VistaClientes.tsx`,
  `VistaUsuarios.tsx` (las vistas que salieron de las rutas).
- Modificados: `web/src/routes/_monitoreo/admin/{index,clientes,usuarios}.tsx`
  (solo exportan `Route`), `web/src/lib/ui/admin/rutas.test.tsx` y
  `Usuarios.test.tsx` (imports nuevos), `web/src/lib/auth/pantallas-existentes.test.tsx`
  (lista del admin), `web/src/lib/auth/prueba/entorno.tsx` (timeout, idéntico
  a la rama 12).
- Sin cambios: `web/src/routeTree.gen.ts` (las rutas no cambiaron de path),
  `api/`, `db/`, specs y `salida-del-build.test.ts`.

## R-ids y pruebas

- R32 (presupuesto): `salida-del-build.test.ts::R32: el bundle principal pesa…`
  (roja 534 724 → verde). R20/R21/R22 (vistas movidas):
  `rutas.test.tsx::R20 R22: VistaResumenAdmin…`, `rutas.test.tsx::R21: VistaClientesAdmin…`,
  `Usuarios.test.tsx::R22: diálogo con salida cuando la red falla (hook real)`
  (renderiza `VistaUsuariosAdmin`).
- R33 (marco): `pantallas-existentes.test.tsx::R33: el layout de admin con
  MarcoApp…` (lista con «Administración»); `navegacion.test.ts::R19: destino
  Administración…` (monitorista y cliente sin el destino).
- R32 (incidencias): `marco-incidencias.test.tsx::R32: monitorista ve 99+ y el
  nombre accesible conserva el total`, con el entorno de la rama 12.

## Comandos corridos (resultados reales)

- `pnpm --dir web exec vitest run` (las 6 pruebas tocadas: salida del build,
  pantallas existentes, marco de incidencias, rutas y usuarios de admin,
  navegación) → **6 archivos, 55 pruebas, todas pasan**. Antes del arreglo,
  la de R32 fallaba con 534 724 bytes.
- `pnpm --dir web test` (suite completa) → **77 archivos, 647/647 pasan**
  (50,2 s).
- `pnpm --dir web typecheck` → exit 0. `pnpm --dir web lint` → exit 0.
- `bash scripts/format --check` → exit 0 («OK formato al día»).
- `pnpm --dir web build` → exit 0, sin aviso de chunk mayor de 500 kB;
  `index-*.js` = 485 159 bytes.
- `E2E_PUERTO=4173 pnpm --dir web test:e2e e2e/administracion.spec.ts` →
  **32/32 pasan** (cuatro anchos; incluye el R22 de cancelación con red caída
  y reintento con la misma clave, que ejercita las vistas movidas).

## Dudas y lo que falta

- La medición de la falla 3 no reprodujo el rojo en esta máquina (ver arriba);
  la evidencia es la firma idéntica, la proximidad al segundo en todas las
  corridas bajo carga y el precedente cerrado de la rama 12. Si volviera a
  aparecer en una verificación completa, el siguiente sospechoso sería el
  tiempo de import del primer archivo en el worker, no esta espera.
- Queda en el árbol el patrón gemelo preexistente en
  `web/src/routes/_monitoreo/papelera.tsx` (exporta `VistaPapelera` además de
  `Route`): no es de esta feature ni causaba el exceso en `main` (~484 000
  bytes según el encargo), así que no se tocó.
- `./init.sh` completo no se corrió (lo corre quien integra, según el reparto);
  sí se corrieron la suite de Vitest entera, build y el e2e de la feature.
