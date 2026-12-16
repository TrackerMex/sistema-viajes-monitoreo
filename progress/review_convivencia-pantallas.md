# Revisión incremental de las cinco pantallas en convivencia

Fecha: 2026-12-16 12:16 CDMX

**Resultado local de R24: conforme.** Esta revisión se limita al
cambio de sesión, permisos y copia en Inicio, Despacho, Viajes, detalle de
viaje y Mis viajes. La 11 sigue en curso. El cierre de R27 y R28 requiere
las verificaciones reales pendientes antes del anuncio y del corte.

Revisé la integración de `45bb95d` en `ff82bc5` y la corrección de R24
en `0716509`. El alcance complementa el
[informe de convivencia](review_migracion-convivencia-lectura.md).

## Hallazgos y correcciones

- **Cambio de rol o empresa conservando la sesión de Clerk.** Reproduje
  con TanStack Query 5.108.7 que invalidar una consulta de sesión sin
  observadores y llamar a `ensureQueryData` devolvía el rol anterior.
  Tras cambiar de administrador a cliente lector, seguía apareciendo
  administrador y solo se había llamado una vez a `/auth/yo`.
  La aplicación ahora oculta la vista protegida al cambiar la copia o
  la fase, descarta las consultas anteriores salvo la de fase y vuelve
  a ejecutar las guardas con la sesión consultada por `fetchQuery`.
  La ruta de monitoreo queda sin permiso antes de recargar los viajes.
- **Acceso revocado.** Comprobé que una consulta paginada conserva
  `data.pages` tras un 403, incluso si el reintento vuelve a fallar por
  otra causa. La corrección vacía páginas y parámetros del listado
  denegado. La prueba cubre la denegación al pedir la segunda página,
  un error de red al reintentar y el regreso a la primera página.
  Un fallo transitorio sin denegación conserva las filas previas.
- **Sesión y foco.** El cambio de cuenta retira el marco y limpia la
  caché. Al recuperar el foco o la conexión, la consulta de fase tiene
  prioridad sobre los recursos protegidos. Un 403 de sesión retira los
  datos y deriva al aviso de acceso o doble factor. Un 401 conserva el
  cierre de sesión. El servidor sigue comprobando permisos y clientes.

## Pruebas y alcance

- Los registros iniciales de Vitest mostraban los fallos por cambio de
  rol y empresa, sesión pendiente, permisos revocados y actualización de
  viajes antes de conocer la fase. Revisé las regresiones en
  `misViajes.test.tsx`, `seleccionCliente.test.tsx`, `despacho.test.tsx`
  y `detalleViaje.test.tsx`.
- El primer `./init.sh` pasó Rust y 412 pruebas web y se detuvo por
  formato en `misViajes.test.tsx` durante la edición. La repetición de `./init.sh` con
  `tracker_dev_11` terminó con código 0. Rust tuvo 373 correctas y seis
  omitidas. Pasaron 415 pruebas de Vitest en 55 archivos, lint, formato,
  tipos y auditoría.
- La segunda batería arrancó antes de registrar `0716509` y llegó a
  Vitest tras ese commit. Repetí además `pnpm --dir web build` sobre el
  commit final y confirmé que las fuentes y las pruebas coincidían.
- Pasaron `./init.sh --harness-only`, el formato sobre los 12 archivos
  de R24, `git diff --check` y Gitleaks en el intervalo revisado.
- No ejecuté Playwright ni manipulé Docker o servicios de producción.
  Comprobé los registros del equipo. Los dos recorridos de R24 pasaron
  en los cuatro anchos y pasaron los 20 de CSP. En la suite completa
  pasaron 159 de 160. La recarga de Despacho a 1440 px coincidió con
  nueve `ERR_NETWORK_CHANGED` en la traza del navegador. Pasaron los 40
  casos repetidos de Despacho y cambio de copia, incluida esa recarga.

Al cambiar la copia se conservan los filtros, el viaje y el tramo de la
URL. Las listas vuelven a la primera página. Si la selección está en una
página posterior, la persona tendrá que cargarla otra vez. Un viaje fuera
de la lista no se sustituye por el primero ni se consulta el detalle de
monitoreo desde el portal.
