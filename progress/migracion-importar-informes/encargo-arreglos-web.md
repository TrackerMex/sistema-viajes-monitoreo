# Encargo: arreglar lo que hallaron las pruebas de huecos (16)

**Espera a que exista `listo-3h.md` y a que sus cambios tengan commit** (`git log --oneline -3`): tracker-oc3 edita ahora esos archivos.

**tracker-oc → `InformesPeriodo.tsx`:** los cuatro defectos de `informe-huecos-oc.md`. El 503 al guardar y al retirar actualiza el estado común de solo lectura, como ya lo hace otra pantalla (busca el patrón en `web/src/lib/api/fase*` y en Administración; no inventes otro). Los dos vacíos llevan su botón: «Cambiar filtros» lleva el foco al primer filtro y «Volver» regresa a Informes.

**tracker-agy → `ImportarExcel.tsx`:** los cuatro de `informe-huecos-agy.md`. Región de vista previa con espacio reservado y `aria-busy`; «Ver viajes» con `desde` y `hasta` del periodo afectado, usando los parámetros que Viajes ya entiende; si falla el refresco, aviso con «Reintentar» que repite la consulta y nunca la escritura; un 403 borra archivo, hoja, correspondencias y vista previa.

Las pruebas rojas pasan a verde sin cambiar lo que esperan; quita `it.fails` y el bloque de defectos. Unitarias completas, `typecheck`, `lint`, `build`. Playwright completo lo corre **solo tracker-oc** al final, con `E2E_PUERTO=4186` y cuando el otro haya terminado. Sin commit. Informes: `informe-arreglos-agy.md` + `listo-arreglos-agy.md`; `informe-arreglos-oc.md` + `listo-arreglos-oc.md`.
