# review: pantalla-inicio

Fecha: 2026-12-16 11:14 CDMX

Veredicto: APROBADO

Rama `feat/pantalla-inicio`, entrega `4847134`.
Revisé el informe del implementador, el diff desde `d4bd971`, las pruebas y las capturas.

## C1 — Arnés

La revisión inicial del arnés no aplica a esta séptima entrega.

## C2 — Estado

- [x] Solo Inicio figura en curso en esta rama. `progress/current.md` recoge
  el reparto de trabajo y las pruebas. El arnés valida el estado del proyecto.

## C3 — Arquitectura

- [x] La ruta compone la pantalla. `lib/dominio` concentra fechas de CDMX,
  tramo en curso, estados y diferencias entre hitos sin llamadas de red.
- [x] `lib/ui` adapta y encapsula las primitivas de shadcn. La ruta y el
  buscador consumen el cliente tipado mediante la sesión y TanStack Query.
  Sin cambios en API, base de datos o tipos generados.

## C4 — Pruebas por requisito

- [x] Los 21 requisitos aparecen en nombres de pruebas. Revisé la secuencia
  de dominio y permisos (`b7593c9`), Playwright (`480e0c3`) y pantalla
  (`dff9fbf`). En los ajustes de C8 y del vacío comprobé primero cuatro
  fallos y después las mismas pruebas en verde.
- [x] Las pruebas distinguen dos tramos de un viaje, retraso en curso frente
  al total, dos incidencias en un solo viaje y las fronteras de 29:59,
  30:00 y 30:01 para la señal del proveedor.

## C5 — Trazabilidad

- [x] Cotejé 21 filas de `traceability.md`, 28 nombres de pruebas y seis commits
  de la rama. No quedan filas pendientes. El validador de cierre
  `bash scripts/validate-feature-gates pantalla-inicio done` terminó en 0.

## C6 — Especificación

- [x] `requirements.md` está aprobada con la delegación del 2026-12-16.
  Verifiqué las precisiones de R1, R3, R4, R5, R7, R15 y R17 y la aclaración
  de R6/R12 para días con viajes completados sin retraso.

## C7 — Sustituciones

- [x] Se retiró el texto provisional de Inicio y el comando de prueba vacío.
  Las pruebas previas de sesión esperan el saludo personalizado y conservan
  las comprobaciones de navegación, autorización y cierre de sesión.

## C8 — Seguridad

- [x] Ambos roles cliente reciben «Sin permiso» y el enlace a Mis viajes sin
  consultas de Inicio. Un 403 conserva la sesión. Ante tres respuestas 401
  se cierra una vez y se muestra el formulario para volver a entrar.
- [x] R3 y R5 comprueban el rechazo de entradas inválidas en `q` y `clientes`.
  `docs/security.md` documenta ambas. Las consultas se envían por el cliente
  con token de Clerk. Las simulaciones quedan en la configuración de Playwright.
- [x] `bash scripts/audit-deps` sin hallazgos en Cargo y pnpm. No hay Composer
  instalado para los dos submódulos PHP de solo lectura, excepción de
  `docs/security.md`. Gitleaks examinó 297 commits sin detectar secretos.

## C9 — Stack y dependencias

- [x] Playwright 1.66.0 (Apache-2.0) y axe para Playwright 4.14.1 (MPL-2.0)
  son dependencias de desarrollo fijadas en la misma revisión del manifiesto
  y el lockfile de pnpm (`ec4d804`). Coinciden con `docs/stack.md` §5,
  cumplen funciones diferentes y no exigen una nueva compilación nativa.
- [x] `bash scripts/stack-check` pasó sin avisos. Se conserva la fase de
  migración vigente. La entrega solo añade lectura en la web.

## C10 — Formato

- [x] `git diff --check` y `bash scripts/format --check` correctos para
  los cambios revisados. Sin reformateo de código ajeno a Inicio.

## C11 — Producto e interfaz

- [x] Comparé Inicio con `01-inicio.webp`, `16-movil-inicio.webp` y la
  estructura de `dashboard()`. Las capturas a 1440 y 1024 px muestran
  cinco indicadores junto a sus contextos, destacado y resumen en paralelo.
  A 768 y 390 px se apilan y los indicadores se reparten en 3 + 2.
  En móvil el final del cronograma queda por encima de la barra al bajar.
- [x] Las diferencias obedecen al alcance aprobado. Sin alta de viajes en
  monitoreo, riesgo inventado, mapa, ETA o causas del motor. La antigüedad
  de una validación se identifica como tal. El tracto coincide byte a byte
  con la ilustración aprobada.
- [x] Sin valores sueltos en el diff de la aplicación. El velo está documentado.
  La comprobación de `web-design-guidelines` cubrió el campo de búsqueda,
  desplazamiento del diálogo, foco, nombres accesibles, estados y controles.
- [x] Verifiqué el registro de Playwright del coordinador. Pasaron 28 casos
  en Chromium con datos sintéticos y sesiones simuladas, incluidos contraste
  con axe, ancho de la página, controles de 44 × 44, teclado y movimiento reducido.
  `4dfe7a8` amplió la comprobación de objetivos a botones y enlaces tras
  cargar el contenido y añadió la fecha y las exclusiones de R20.

## Observaciones

Los hallazgos de C8, R6/R12 y R20 quedaron resueltos. Las capturas
[sin viajes](pantalla-inicio/vacio-390.webp) y
[solo con completados](pantalla-inicio/terminados-390.webp) muestran
la distinción entre ambos casos. La navegación a Despacho y al detalle
se verificó hasta la URL que recibe cada pantalla. Los destinos corresponden
a las entregas 8 y 9.


## Output de `./init.sh`

Ejecución independiente desde un árbol limpio en `4847134`. Código de salida 0.
Rust sumó 327 pruebas aprobadas y cinco optativas omitidas (una de Clerk
real y cuatro de grabación de PHP). Extracto de mi ejecución:

```text
✅ Build exitoso (3 s)
 Test Files  39 passed (39)
      Tests  226 passed (226)
✅ Tests pasados (156 s)
✅ Lint sin errores
✅ Código con formato
✅ Typecheck sin errores
No known vulnerabilities found
✅ Sin vulnerabilidades sobre el umbral (o solo riesgos aceptados y vigentes)
✅ Todo verde. Listo para trabajar.
```
