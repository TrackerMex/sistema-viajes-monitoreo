# Informe — Trazabilidad de la 19 (enlace público)

Fecha: 2026-12-16. Worktree: `.claude/worktrees/enlace-19`. Encargo: `encargo-trazabilidad.md`.
Solo se escribieron `specs/enlace-publico-seguimiento/traceability.md` (con el formato y las
secciones que ya traía, `status` en `draft`) y este informe. Código y pruebas, de solo lectura.
Cada prueba citada se abrió antes de anotarla; cada nombre se comprobó con `grep` tal cual
(43 citas `archivo::nombre`, todas existen) y cada hash con `git cat-file` (los cinco existen en
esta rama). Los informes de las partes sirvieron solo para encontrarlas.

## Lo que falta, por gravedad

1. **R1–R6 y R19, «parte 1 en curso» (esperado, no es un hueco nuevo).** Sus filas quedaron como
   manda el encargo: los manejadores de la parte 1 siguen provisionales (contrato y migración en
   `b8d1f0c`, handlers 404 hasta su siguiente commit). Ojo: en el árbol ya existen pruebas de API
   de esas rutas (`api/tests/enlaces_*.rs`); cuando la parte 1 cierre, esas filas se llenan con
   ellas sin cambiar el criterio (abrirlas y comprobar que muerden).
2. **R10, segunda frase sin prueba (depende de la 20).** El mapa con leyenda y la ETA cuando
   exista `mapa-en-vivo` no tienen prueba porque la 20 aún no está; lo probado es el interino
   (ruta, folio, económico, chip, tabla y el `Vacio` «El mapa en vivo todavía no está
   disponible.»). La fila lo dice con «falta: …» en vez de darse por cumplida.
3. **R15/R17, la parte medible de accesibilidad está floja.** Ninguna prueba de esta feature
   mide los 44 × 44 px (ni en el diálogo ni en la vista pública), ni el foco de 2 px en `acento`,
   ni `Esc` devolviendo el foco en el diálogo, ni `prefers-reduced-motion`. Lo que sí muerde:
   axe completo en ambos e2e, sin desbordamiento a 390 px y la tabla alcanzable por desplazamiento
   dentro de su tarjeta. El `Dialogo` base (de la 7) ya trae su comportamiento, pero R15 pide
   estas comprobaciones para el diálogo y la vista de esta feature. Queda anotado como «falta» en
   R15 y R17.
4. **R13, `Interruptor` solo prueba rol y comportamiento.** `Interruptor.test.tsx` demuestra que
   se lee como interruptor con su etiqueta, que cambia al pulsarlo y que deshabilitado no cambia;
   no afirma los tokens (borde `borde-control` apagado, `acento` encendido), el objetivo de
   44 × 44 ni el foco visible de 2 px que pide R13. Una regresión de tokens en el componente
   seguiría en verde.
5. **R12, el Toast de «Cambios guardados en el enlace.» no está afirmado.** Crear, copiar (y su
   fallo) y desactivar sí tienen su Toast asertado; guardar con cambios se prueba por el cuerpo
   del PATCH (R3), pero nadie afirma ese texto. Si el aviso de guardado se perdiera, ninguna
   prueba de la 19 caería.
6. **R14, «no se dibuja» en papelera y para otro cliente sin prueba directa.** Lo probado es el
   lector (prop `puedeCompartir` en falso, en montaje directo y en e2e) y que el botón abre el
   diálogo en detalle y Mis viajes. Que un `cliente_editor` no vea el botón en un viaje de otro
   cliente, y que un viaje en papelera no lo ofrezca, hoy se sostiene solo en que esas pantallas
   montan el diálogo con viajes visibles/propios; no hay un caso que lo fije.

## Pruebas débiles (existen, pero muerden menos de lo que su nombre promete)

- **R13 (arriba):** la prueba del `Interruptor` pasaría con los tokens cambiados o con un
  objetivo de 20 px; solo cambiándola por una aserción de clases/medida quedaría completa.
- **R18, «no consulta `/api/v2/fase` en `/s/<token>`»:** se cubre en negativo (el e2e recoge
  todas las peticiones a `/api/v2/` y afirma que son solo el `GET` público). Es suficiente contra
  una regresión que llame a la fase, pero una futura petición a otra ruta con sesión solo caería
  si alguien la busca por esa lista; la fila lo deja anotado como «falta» menor.
- **R14 (arriba):** la aserción «sin permiso no dibuja el botón» ejercita la prop
  `puedeCompartir`, no la decisión en las pantallas huésped (detalle/Mis viajes).

## Sin faltas en lo demás

R7 (lista cerrada de claves en ambos sentidos de permisos, en API), R8 (los cuatro casos con el
cuerpo idéntico byte a byte, en API, cliente y vista), R9 (cabeceras, 429 a la petición 121 con
`Retry-After`, XFF de confianza y sin bitácora), R11, R16 y R3-en-la-web (PATCH solo con lo
cambiado) tienen pruebas que fallan si se rompe lo que piden, verificadas una a una al llenar
la tabla.
