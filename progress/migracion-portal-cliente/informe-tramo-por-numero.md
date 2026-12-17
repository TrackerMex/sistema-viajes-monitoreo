# Informe — El error de un tramo aparece en otro (15, web)

Fecha: 2026-12-16. Worktree: `.claude/worktrees/portal-15`. Encargo: `encargo-tramo-por-numero.md`.
Solo se tocó `web/` y este informe; sin commits.

## Confirmación en la API (punto 1)

La API identifica los tramos **por su número en las tres escrituras**, también en errores de
formato — no hay una regla por ruta que tratar aparte:

- **Crear** (`api/src/casos/viajes/programar_viaje.rs:111`): enumera `(1..).zip(tramos)` y
  nombra `error_de_tramo(numero, …)`; ese mismo número es el `tramo_numero` que se asigna al
  guardar, así que posición y número coinciden.
- **Corregir** (`api/src/casos/viajes/corregir_programacion.rs:261`): `error_de_tramo(propuesto.tramo.numero, …)`.
  Y en formato, la ruta (`api/src/routes/programacion.rs`, fn `correccion`) resuelve el número
  del viaje desde el `id` de cada tramo enviado (`numeros.get(&id).copied().unwrap_or(lugar)`)
  antes de nombrar el campo: el comentario del esquema lo dice explícito («Un 400 nombra cada
  tramo por su número en el viaje (`tramos[2]` es el tramo 2), no por su lugar en la lista»).
  Esto sustituye lo que decía `contrato-listo.md` («si el formato es incorrecto, es su posición»):
  el código actual ya no hace esa distinción.
- **Agregar** (`api/src/casos/viajes/agregar_tramo.rs:87`): el cuerpo es el tramo suelto y el
  error va **sin prefijo** (`AppError::datos(falla.campo, …)`), como ya se trataba: se queda en
  el tramo nuevo.

## Corrección (`web/src/routes/_cliente/-planificar/FormularioViaje.tsx`)

- `claveDesdeCampoApi` ya no recibe el mensaje ni distingue formato/reglas: busca siempre el
  número entre los `tramo_numero` del formulario (en corregir, los del viaje precargado; en
  crear/duplicar, 1..n, que es el número que se asignará) y devuelve la clave de ese índice.
  Si el número no está en el formulario, devuelve `null` y el mensaje se muestra arriba.
- El campo sin prefijo de agregar-tramo sigue cayendo en el tramo nuevo, como antes.
- Foco y asociación (punto 3): todo error de servidor pegado a un campo (`400` por campo,
  `folio_repetido`, `empalme`) lleva ahora el foco al primer campo con `aria-invalid` en el
  documento (mismo helper que ya usaba el portón de envío), y el mensaje queda asociado por el
  `aria-describedby` que `Campo` ya cablea al `FieldError`.
- De paso, un error del servidor ya no desaparece solo por salir del campo: se quita cuando el
  valor de **ese** campo cambia (`quitarErrorServidor` en los cambios de texto, horarios y datos
  generales; salir del campo solo marca el campo como tocado). Sin esto, el segundo envío de la
  prueba de dos errores borraba el primero al perder el foco el campo ya marcado.
- Otra pantalla del portal (punto 4): no hay otra que interprete `tramos[N]` de la API.
  `mis-solicitudes.tsx` solo reenvía `tramo_numero` como dato; el único mapeo índice↔error
  vivía en `FormularioViaje.tsx`.

## Pruebas nuevas (rojas primero)

En `web/src/routes/_cliente/-planificar/FormularioViaje.test.tsx`, descripción
«Tramo por número: el 400 cae en su tramo, no en su posición»:

- `corregir solo el tramo 3 de 3: el error de formato cae en su origen, asociado y con el foco ahí`
  — error de formato `tramos[3].origen` solo en el tercer tramo: `aria-invalid` solo ahí, el
  mensaje enlazado por `aria-describedby` y el foco en ese input.
- `dos tramos con error a la vez: cada mensaje cae en su tramo por número`
  — viaje con números 1, 3 y 4; dos envíos seguidos con errores `tramos[3]` y `tramos[4]`:
  ambos quedan visibles a la vez, cada uno en su campo.
- `un viaje al que se le quitó un tramo intermedio: el error del tramo 3 cae en su campo, no en el siguiente índice`
  — números 1 y 3 (el 2 no existe): el error del tramo 3 cae en el segundo campo del
  formulario, no en un índice inexistente.
- `un número que no está en el formulario muestra el mensaje arriba en vez de perderlo`
  — `tramos[9].origen` no existe en el formulario: el mensaje se ve arriba y ningún origen
  queda marcado.

Las cuatro fallaron antes del cambio (error en otro tramo o perdido, y sin foco) y pasan
después. Además se actualizó la prueba previa «400 PATCH por formato: el número es la posición
en la lista enviada», que afirmaba la regla anterior del contrato ya sustituida en la API:
ahora se llama «400 PATCH por formato: el número es el tramo del viaje, también en formato» y
espera `tramos[2].origen` sobre el tramo 2 del viaje.

## Resultados reales

- `pnpm --dir web test src/routes/_cliente/-planificar/FormularioViaje.test.tsx` → **38 passed**.
- `pnpm --dir web test src/routes/_cliente/-planificar src/lib/dominio/programacion.test.ts` → primera corrida bajo carga paralela con 2 fallos por tiempos (sin capturar nombres en esa corrida); repetición inmediata → **93 passed** (5 archivos).
- `pnpm --dir web typecheck` → sin errores. `pnpm --dir web lint` → limpio. `bash scripts/format` sobre lo tocado y `--check` posterior → «OK formato al día».
- `E2E_PUERTO=4178 pnpm --dir web test:e2e e2e/planificar.spec.ts` → **13 passed, 15 skipped** (los de flujo completo corren solo a 1440 por diseño).
