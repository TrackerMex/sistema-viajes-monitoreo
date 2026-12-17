# Revisión cruzada — Planificar viaje y Mis viajes (15)

Revisión realizada en el worktree `portal-15` sin modificar código fuente. Las 10 mutaciones se ejecutaron en una copia temporal aislada con su propio `node_modules` (`pnpm install --frozen-lockfile --offline`). No se repiten los hallazgos ya corregidos en `bd75fd5` ni `d42c0a4`.

---

## 1. Qué se ejecutó vs. qué solo se leyó

### Ejecutado en el worktree (solo lectura)
- `pnpm --dir web exec vitest run src/routes/_cliente/-planificar/ src/lib/ui/misViajes.test.tsx src/lib/dominio/programacion.test.ts`: **8 archivos, 191 pruebas pasadas**.
- `E2E_PUERTO=4183 pnpm --dir web test:e2e e2e/planificar.spec.ts e2e/mis-viajes.spec.ts`: **42 pasadas, 38 omitidas** (por ancho de viewport), **0 fallidas**.

### Ejecutado en copia temporal aislada
- 10 mutaciones (`P1`..`P10`) contra `src/routes/_cliente/-planificar/` y `src/lib/ui/misViajes.test.tsx` (§4).

### Solo leído (no reproducido con prueba dedicada)
- `FormularioViaje.tsx`, `DatosGenerales.tsx`, `ResumenViaje.tsx`, `captura.ts`, `planificar.tsx`, `mis-viajes.tsx`, `programacion.ts` para revisar secuencias raras, errores de red/403/409, disponibilidad y permisos.

---

## 2. Hallazgos encontrados (fuera de lo ya corregido)

### H1. Elegir una ruta frecuente no limpia `erroresServidor` en los campos rellenados
- **Gravedad:** `medio`
- **Archivo y línea:** `web/src/routes/_cliente/-planificar/FormularioViaje.tsx:554-560`
- **Cómo se reproduce (leído):**
  1. Enviar el formulario y recibir un `400 datos_invalidos` sobre `tramos[1].origen` o `destino` (que queda en `erroresServidor`).
  2. Abrir el buscador «Ruta frecuente» y seleccionar una ruta guardada.
  3. `alElegirRuta` llama a `fijar(...)` para `ruta`, `origen`, `lugar_carga`, `destino` e `instrucciones`, pero no llama a `quitarErrorServidor(...)` para ninguno de ellos. El mensaje de error del servidor anterior sigue visible hasta que el usuario edite manualmente el texto.
- **Arreglo sugerido:** dentro de `alElegirRuta(indice, ruta)` llamar a `quitarErrorServidor(`${claveDe(indice)}:${campo}`)` para `ruta`, `origen`, `lugar_carga`, `destino` e `instrucciones`.

### H2. Cambiar de cliente en `DatosGenerales` no limpia `erroresServidor` de `unidad_id` ni `operador_id`
- **Gravedad:** `medio`
- **Archivo y línea:** `web/src/routes/_cliente/-planificar/FormularioViaje.tsx:1056-1061`
- **Cómo se reproduce (leído):**
  1. Con un usuario editor que tiene dos clientes, provocar un error de servidor `400`/`409` en `unidad_id` u `operador_id` para el Cliente 1.
  2. Cambiar el selector «Cliente» al Cliente 2: `alCambiarCliente` limpia `cliente_id` de `erroresServidor` y vacía `unidad_id` y `operador_id`, pero no llama a `quitarErrorServidor("unidad_id")` ni `quitarErrorServidor("operador_id")`, ni limpia `empalmeDelEnvio`.
- **Arreglo sugerido:** llamar a `quitarErrorServidor("unidad_id")`, `quitarErrorServidor("operador_id")` y `setEmpalmeDelEnvio(null)` dentro de `alCambiarCliente`.

### H3. Un `403` al enviar (pérdida de permiso) solo muestra aviso y no ofrece recargar ni revalida la sesión
- **Gravedad:** `bajo`
- **Archivo y línea:** `web/src/routes/_cliente/-planificar/FormularioViaje.tsx:747-750`
- **Cómo se reproduce (leído):** si durante la captura se revoca el rol de editor o el acceso al cliente, el envío recibe `403`; `tratarErrorDeEnvio` solo hace `setAvisoEnvio({ mensaje: message })` sin `accion: "recargar"` ni invalidar `/auth/yo` (la sesión se refrescará aparte, pero el usuario queda con el botón de envío activo).
- **Arreglo sugerido:** al recibir `403`, conservar el borrador y ofrecer `accion: "recargar"` o invalidar `["auth", "yo"]` según el código (`sin_acceso` vs `sin_permiso`).

---

## 3. Aspectos revisados sin hallazgos bloqueantes

- **Lo que se envía vs. lo que se ve, y fechas (`FormularioViaje.tsx:454-512`, `captura.ts:25-36`, `programacion.ts:139-148`):** `moverTramoDias` opera por días de calendario sobre fechas `AAAA-MM-DD`, conservando horas, cruces de medianoche, cambios de mes/año y 29 de febrero; `alCambiarFechaInicio` ignora años a medio teclear y fechas `< hoy` sin mover propuestas ni pisar fechas cambiadas a mano.
- **Disponibilidad en desorden (`FormularioViaje.tsx:321-406`):** el debounce de 400 ms, la inclusión de `JSON.stringify(parametrosConfirmados)` en `queryKey` y la guarda `claveConfirmada !== claveParametros` evitan mostrar resultados de una combinación anterior.
- **Permisos y aislamiento (`planificar.tsx:52-64`, `mis-viajes.tsx:159-186`):** `cliente_lector` ve «Sin permiso» en `/planificar` sin montar `<Editor>` ni consultar catálogos, y no tiene enlaces de alta/edición en Mis viajes; `BuscadorRutaFrecuente` limpia búsqueda y ocultas al cambiar de cliente.
- **Teclado y accesibilidad (`e2e/planificar.spec.ts`, `e2e/mis-viajes.spec.ts`):** los flujos E2E pasan `axe` y medidas de 44 px en los cuatro anchos (1440, 1024, 768, 390 px).

---

## 4. Punto 7 — Mutaciones sobre la copia temporal (10 puntos)

Ejecutado contra `src/routes/_cliente/-planificar/` y `src/lib/ui/misViajes.test.tsx`:

| # | Mutación | Resultado | Qué prueba falló / nota |
|---|---|---|---|
| P1 | `FormularioViaje.tsx`: quitar reutilización de `clavePara(huella)` | Detectada | `FormularioViaje.test.tsx` (reintento con misma clave) |
| P2 | `FormularioViaje.tsx`: quitar `valor < hoy` en `alCambiarFechaInicio` | Detectada | `captura.test.tsx` |
| P3 | `FormularioViaje.tsx`: quitar `escrituraHabilitada` en `procesar()` | **NO DETECTADA** | Pasan todas; las pruebas confían en que el botón esté deshabilitado, sin forzar `submit` con escritura apagada |
| P4 | `FormularioViaje.tsx`: quitar `claveConfirmada !== claveParametros` en disponibilidad | Detectada | `FormularioViaje.test.tsx` (`REV-G/7`) |
| P5 | `FormularioViaje.tsx`: quitar tope `tramos.length >= 20` en `alAgregarTramo` | **NO DETECTADA** | Pasan todas; ninguna prueba unitaria comprueba que al llegar a 20 tramos no agregue el 21 |
| P6 | `BuscadorRutaFrecuente.tsx`: quitar `setTexto("")` al cambiar de cliente | Detectada | `BuscadorRutaFrecuente.test.tsx` (`R52/REV-H`) |
| P7 | `planificar.tsx`: quitar bloqueo `sesion.rol !== "cliente_editor"` | Detectada | `planificar.test.tsx` |
| P8 | `mis-viajes.tsx`: forzar `viajeAbierto = true` (permitir en `completado`) | Detectada | `misViajes.test.tsx` (`R61/R62`) |
| P9 | `captura.ts`: ignorar `cambiadaAMano` en `moverFechasPropuestas` | Detectada | `captura.test.tsx` (`R53`) |
| P10 | `ResumenViaje.tsx`: quitar `Tramo {indice + 1}:` del título | **NO DETECTADA** | Pasan todas; ninguna prueba aserta el prefijo `Tramo N:` en el resumen |
