# Informe de trazabilidad — migracion-portal-cliente (15)

> **Cierre del 2026-12-16.** Los 24 puntos de abajo ya tienen prueba: los
> ajustes en curso en `3e9b6c8`, los de la API en `6e79fd6` y los de la web en
> `8ec3f39` (detalle en `informe-faltantes-web.md`). `traceability.md` ya trae
> esos nombres y sus hashes, sin filas pendientes. Lo que sigue es la foto del día en que se llenó la tabla.

Qué se hizo: se llenó `specs/migracion-portal-cliente/traceability.md`
(`status: draft`, formato y secciones conservados) abriendo cada prueba
citada en el árbol de trabajo, con `HEAD` en `24968d1` y los ajustes de la
API todavía sin commitear en `api/` (otro agente sigue trabajando ahí; las
pruebas de esos ajustes se citan con la nota «ajuste en curso»).

Verificación mecánica, al final: **67 filas (R1–R67, sin «pendiente»)**;
**191 citas `archivo::nombre` y ninguna falta** (grep del nombre exacto en
el árbol; en los `it.each`/plantillas web se comprueba el literal tal cual);
**17 hashes cortos y todos existen** en esta rama (`git cat-file`). Las
filas R28–R41, R44 y R47 que ya venían llenas se re-verificaron nombre a
nombre y por el contenido de sus aserciones; R45 y R46 traían comodines
(`r45_*`, `r45_r46_*`) y se expandieron a los 25 y 14 nombres exactos.

Criterio aplicado: una prueba solo cuenta si fallaría al romper lo que pide
el requisito (p. ej. `r10_el_mismo_folio_...` sí, porque intercala las dos
peticiones tras el bloqueo y exige un solo folio confirmado; los nombres con
R-id que solo ejercitan el camino feliz se anotaron solo donde sus
aserciones cubren la parte que se les atribuye).

## Lo que falta o es débil, por gravedad

### Media (bloquea cerrar esas partes)

1. **Ajustes en curso sin commitear (R5, R11, R16, R21, R23, R25, R30).**
   Las pruebas existen hoy en el árbol pero ningún commit las trae todavía
   al fechar esta tabla: tamaño máximo del cuerpo con 413
   (`r5_r11_el_viaje_valido_mas_grande...`, `r5_r23_el_tramo_valido_mas_grande...`,
   `r5_r25_la_correccion_valida_mas_grande...`), horarios fuera del
   calendario año 0/10000 (`r5_r16_un_horario_fuera_del_calendario...` en
   programar y en tramos) y firma de ruta de más de 700 caracteres
   (`r21_r30_una_firma_de_mas_de_700_caracteres_no_entra_al_catalogo`, con
   la enmienda ya reflejada en R21/R30 de `requirements.md`). Quedan
   anotadas con «ajuste en curso»; al commitearlas hay que ponerles su hash.
2. **R49 — el contrato del portal no tiene prueba propia.** Ninguna prueba
   enumera las operaciones del portal (rutas, cuerpos, cabeceras
   `Idempotency-Key`/`If-Match`, respuestas) en el OpenAPI.
   `lectura_openapi.rs::r27_el_contrato_de_la_web_esta_al_dia` solo compara
   el documento completo de la CLI contra `web/src/lib/api/openapi.json`
   (pasaría igual si una ruta del portal desapareciera del contrato en
   ambos lados), y `lectura_comun.rs::r1_otro_metodo_es_405...` cubre el
   405. Falta una enumeración como la que sí hace `r44_monitoreo_publica_...`
   para la 13.
3. **R10/R35 — alta simultánea de unidad con el mismo económico sin
   prueba.** La concurrencia está probada para folio (R19), unidad y
   operador por empalme (R17) y nombre de operador (R32), pero dos
   `POST /unidades` a la vez con el mismo económico normalizado solo
   tienen el caso secuencial (409 en `r35_da_de_alta_una_unidad_...`).
4. **R2 — el apagado de la fase entre la guarda y el COMMIT no se prueba
   por la API.** Sí están el extractor antes del cuerpo (503 con la fase
   apagada o ilegible) y las funciones `tracker_prog_*` con la fase apagada
   (`r2_r48_...`, 42501), pero ningún test apaga la fase a mitad de una
   petición real por HTTP para ver el 503 con reversión.
5. **R48 — la entrada de la 13 para el editor no se ejercita.** La suite
   prueba SQL directo (`DIRECTAS`/`DE_MONITOREO`) y las nueve
   `tracker_prog_*`, pero no llama el editor a las funciones de la entrada
   de monitoreo (las de la 13; la de la 16 aún no existe). La otra mitad de
   R48 (lector, monitoreo, admin y `tracker_servicio`) sí está completa.

### Baja (partes concretas sin aserción; el comportamiento puede estar bien)

6. **R1**: `doble_factor_requerido` y `autenticacion_no_disponible` sin
   prueba en rutas del portal (se heredan de la guarda de auth-roles; la
   suite del portal cubre sin sesión, sin acceso y sin permiso).
7. **R5**: el parámetro de URL no válido (query) en rutas de escritura no
   tiene prueba propia del portal; la cabecera repetida solo se prueba en
   el unitario de `envio.rs`.
8. **R15**: requerido el regreso sin hora se acepta, pero el borde de
   ocupación («termina en su descarga») no se aserta contra un empalme.
9. **R21**: completar una ruta activa solo se aserta en `ruta` e
   `instrucciones`; que origen/destino crudos se completen no se comprueba.
10. **R23**: al agregar, regreso inválido (R15) y fecha pasada (R16) sin
   caso 400 commiteado (el de calendario queda en el ajuste en curso).
11. **R28**: `estimada=true` en la respuesta HTTP nunca se aserta (solo
    `false`); la estimación en sí está en el unitario de `horarios.rs`.
12. **R51/R52**: la miga «PORTAL DEL CLIENTE» con varios clientes, la ayuda
    «Se asignará a la unidad <económico>…», el campo sin unidades/operadores
    que enlaza a «Unidades» y la ausencia del selector «Cliente» con un solo
    cliente no tienen aserción (el `min` de «Fecha de inicio» solo se ve en
    el e2e). El resumen «a la derecha desde 1024 px» queda en capturas.
13. **R53**: la casilla de regreso, la fecha propuesta de cada horario y el
    tope de 20 al agregar en la web no se asertan.
14. **R54**: el texto sin resultados («Escribe la ruta a mano.») y la
    espera exacta de 300 ms no se asertan (sí el estado de carga al
    teclear otra vez y el botón «Ocultar la ruta <etiqueta>»).
15. **R56**: la ocupación estimada en vivo («ocupa el día completo»), el
    contenido completo del Resumen (folio/tramo a tramo), el anuncio
    `aria-live` y la espera exacta de 400 ms sin aserción; el empalme en
    vivo probado es por unidad, no por operador.
16. **R57**: el foco al primer campo con error al enviar (validación
    propia) no se aserta; el foco sí ante un 400 del servidor al corregir.
17. **R58**: el 403 y el 503 `solo_lectura` **como respuesta al envío** (la
    fase se apaga con el formulario abierto) no tienen prueba web; al abrir
    la pantalla sí (R50/R59).
18. **R60**: Esc como «Seguir capturando» y el foco inicial en ese botón
    no se asertan (el e2e usa clics).
19. **R61**: la precarga campo a campo (tramos, regreso, instrucciones) al
    duplicar se aserta solo en folio vacío, aviso y el corrimiento de
    fechas.
20. **R62**: que el folio solo sea editable si todos los tramos lo son, que
    al cambiar el día con el formulario abierto el 409 se muestre como en
    R58 y la pantalla recargue, y la aparición positiva del enlace
    «Corregir programación» (sí está el caso negativo en el e2e:
    sin `dia_captura` no aparece).
21. **R63**: textos largos sin truncarse en `/planificar` no se prueban
    (sí en Mis viajes); el apilado <768 px queda en las capturas del e2e.
22. **R65/R67**: el `Esqueleto` al cargar y la selección de cliente con más
    de uno en Unidades/Contactos no se asertan; en Contactos tampoco el
    vacío ni el error al recargar.
23. **R66**: los textos exactos de los `Toast` («Unidad 101 guardada»,
    «Operador Juan Pérez dado de baja») existen en el código pero ninguna
    prueba los aserta.
24. **R67**: las listas de opciones del PHP (área, prioridad, acciones) en
    el diálogo no se asertan (sí los formatos y el 400 por campo).

## Notas de método

- Las pruebas de los ajustes en curso se abrieron y se tuvieron por
  válidas en contenido (p. ej. `r5_r16_un_horario_fuera_del_calendario...`
  recorre año 0, año 10000 y regreso en programar/agregar/corregir con la
  foto de la base intacta); lo que falta es su commit, no su lectura.
- No se corrió ninguna suite: el encargo era de lectura y `api/` lo está
  escribiendo otro agente. La existencia de cada nombre citado se verificó
  por grep sobre el árbol al cerrar; si el otro agente renombra alguna
  prueba antes de commitear los ajustes, los nombres de esas seis filas
  hay que re-verificarlos.
- `status` se queda en `draft`, como manda el encargo.
