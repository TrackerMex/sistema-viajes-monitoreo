# Revisión cruzada — parte 3: diálogo «Compartir seguimiento» (19)

Revisado contra la spec (`specs/enlace-publico-seguimiento/requirements.md`,
`design.md:77-84,116-120`), `encargo-3.md` y el código sin commit de la parte 3
(`DialogoCompartir.tsx`, `Interruptor.tsx`, `api/enlaces.ts`, montajes en
`viajes.$viajeId.tsx` y `mis-viajes.tsx`, pruebas y e2e), en el estado del
árbol al escribir esto (archivos de las 16:58, sin cambios desde entonces).
Corrí las pruebas del diálogo en este árbol: 13/13 en verde. No se cambió
nada fuera de este informe.

## Hallazgos

### 1 · Media-baja · Un texto en voseo rompe el tuteo de producto

- **Dónde:** `web/src/lib/ui/DialogoCompartir.tsx:194` —«Si lo **desactivás**,
  dejará de funcionar al instante.».
- **Spec:** la 19 sigue el tuteo de `docs/product.md` §7 (los demás textos de
  este mismo diálogo van en tuteo: «Comparte el enlace por tu cuenta»,
  «Selecciónalo y usa Ctrl C»). R11 fija los textos visibles del diálogo.
- **Reemplazo:** «Si lo desactivas, dejará de funcionar al instante.»

### 2 · Baja · Un enlace que vence con el diálogo abierto se sigue ofreciendo para copiar

- **Dónde:** `web/src/lib/ui/DialogoCompartir.tsx:90,172-188` — `urlAbsoluta`
  se deriva del `enlace` cacheado sin mirar `vence_el`; «Copiar enlace» y
  «Vista previa» quedan habilitados con la URL vencida hasta que algo
  refetche. Al guardar, el servidor responde 404 y el aviso genérico hace su
  trabajo, pero quien copia en ese intervalo comparte un enlace muerto
  creyéndolo vivo.
- **Spec:** un enlace vencido no es activo (Términos, requirements.md:55) y el
  GET de R2 devuelve 404 si no hay activo (requirements.md:65); R16 exige
  decir qué pasó junto a donde ocurrió.
- **Reproducción:** abrir el diálogo con un enlace de 24 h, dejarlo abierto
  más allá de `vence_el` (o servir un `enlace` ya vencido en una segunda
  carga sin foco que refetche): el campo sigue mostrando la URL y «Copiar
  enlace» la copia. Mitiga parcialmente que al reabrir el diálogo la query se
  revalida (`enabled: abierto`, `staleTime` por defecto 0) y que al volver el
  foco TanStack refetche a un `null` (404 → sin enlace).
- **Reemplazo:** al pintar, tratar como sin enlace lo ya vencido:
  `const vigente = enlace && Date.parse(enlace.vence_el) > Date.now() ? enlace : null`
  y derivar de ahí `urlAbsoluta` y el aviso «Este enlace venció…» cuando
  existe enlace pero está vencido.

### 3 · Baja · La prueba del 401 no ejercita el cliente real: con 401 el texto del diálogo nunca se ve

- **Dónde:** `web/src/lib/ui/DialogoCompartir.test.tsx:235-245` inyecta un
  `ErrorDeApi(401)` por un cliente simulado hecho a mano, y
  `web/src/lib/ui/DialogoCompartir.tsx:124-128` tiene la rama «Tu sesión
  venció. Vuelve a entrar.» para ese estado.
- **Hecho:** en producción esa rama es inalcanzable: el cliente de sesión
  intercepta el 401, cierra la sesión y navega a `/entrar` (flujo de la 4), así
  que el diálogo se desmonta antes de pintar el aviso, y el usuario ve la
  pantalla de acceso, no ese texto junto al formulario. La prueba pasa en
  verde aunque en la app real el texto jamás aparezca tal cual — es el
  patrón aceptado en el resto de diálogos (14/15), pero aquí R16 lo pide
  expresamente («ante 401, «Tu sesión venció. Vuelve a entrar.»»).
- **Reemplazo:** o se acepta el flujo global y se quita la rama muerta con
  su prueba sustituida por una del cliente real (401 → fuera del diálogo y en
  `/entrar`), o se deja el texto solo para 401 que el cliente no intercepte y
  se anota la salvedad en el informe de la parte 3. No dejar la prueba como
  está: certifica un texto que el usuario no ve.

### 4 · Baja · La prueba de red caída no afirma el bloqueo de campos que exige el encargo

- **Dónde:** `web/src/lib/ui/DialogoCompartir.test.tsx:200-233`.
- **Spec/encargo:** «con un envío sin respuesta… los campos quedan
  bloqueados» (encargo-3.md:5; el gancho bloquea con `reintentoPendiente`,
  `enlaces.ts:117-118,DialogoCompartir.tsx:91`). La prueba afirma que el
  interruptor conserva `aria-checked="true"` y que «Reintentar» existe con la
  misma clave, pero nunca que el interruptor esté deshabilitado: una versión
  que dejara editar durante la espera —y al reintentar mandara el cuerpo
  viejo— pasaría en verde, que es justo el hallazgo 4 de la revisión web de
  la 15 que este encargo venía a evitar.
- **Reemplazo:** agregar tras el fallo, antes de reintentar:
  `expect(interruptor.hasAttribute("data-disabled") || interruptor.getAttribute("aria-disabled") === "true").toBe(true)`
  y que el select de vigencia está `disabled`.

### 5 · Baja · El montaje en el detalle de monitoreo no tiene ninguna prueba

- **Dónde:** `web/src/routes/_monitoreo/viajes.$viajeId.tsx:165-173` monta
  `DialogoCompartir` sin condición; ni `detalleViaje.test.tsx` ni la e2e
  (`web/e2e/enlace-dialogo.spec.ts`, solo Mis viajes) afirman que el botón
  exista ahí, con qué subtítulo (`<folio> · <origen> → <destino>` del tramo
  elegido), ni que abra el diálogo.
- **Spec:** R14 exige colocar el botón en el detalle y en Mis viajes, y R11
  fija el subtítulo con folio, origen y destino (requirements.md:80,83).
  Mis viajes sí está cubierto (unitario con `puedeCompartir={false}` y e2e de
  lector); el detalle no.
- **Reemplazo:** una prueba e2e mínima en `enlace-dialogo.spec.ts` desde
  `/viajes/{id}` de monitoreo afirmando botón visible, subtítulo
  `«<folio> · <origen> → <destino>»` del tramo en curso y diálogo abrible; o
  una unitaria del montaje equivalente. Sin ella, un descuido en
  `rutaDeTramo(elegido)` (p. ej. subtítulo del tramo equivocado) no lo nota
  nadie.

## Lo comprobado sin falla

- **Crear/copiar/cambiar/desactivar (R11/R12):** POST sin `If-Match` y con
  clave UUID, PATCH conservando token y creación, DELETE con confirmación
  previa que avisa que dejará de funcionar («Desactivar enlace» pide
  confirmación antes de mandar nada), textos exactos de los cuatro `Toast`
  de R12 y alternativa de selección manual al fallar el portapapeles; todo
  cubierto por las unitarias en verde y por la e2e (alta con clave y sin
  `If-Match` afirmados sobre la petición real).
- **Red caída a medio envío y reintento (R16):** el gancho repite el mismo
  cuerpo serializado con la misma `Idempotency-Key` tras un fallo incierto,
  los campos se bloquean durante la espera (`DialogoCompartir.tsx:91`,
  `enlaces.ts:117-118`), «Seguir editando» descarta y recarga antes de
  desbloquear, y «Cancelar» funciona siempre — incluso abortando el intento
  en vuelo con el tope de 20 s (`enlaces.ts:50,139,204-212`).
- **`cliente_lector` (R6 en web):** en Mis viajes el slot `acciones` solo se
  pasa con `rol === "cliente_editor"` (`mis-viajes.tsx`, diff de la parte 3)
  y la e2e afirma cero botones para el lector; el detalle es ruta de
  monitoreo, donde ambos roles pueden compartir.
- **Escritura apagada:** con `solo_lectura` el diálogo muestra el enlace
  vigente, oculta Guardar/Desactivar y deshabilita interruptores y vigencia
  (unitario en verde); el aviso de solo lectura se muestra junto al enlace.
- **Token fuera de la URL y del almacenamiento:** el token solo vive en el
  valor del campo de solo lectura y en la caché de TanStack Query
  (`["enlace", viajeId]`); no hay `localStorage`/`sessionStorage` en
  `DialogoCompartir.tsx`, `enlaces.ts` ni `Interruptor.tsx` (verificado por
  búsqueda), la URL de la página nunca lo lleva (`window.open` solo en
  «Vista previa», pestaña nueva con `noopener,noreferrer`), y al cambiar o
  cerrar la sesión `con-clerk.tsx` vacía el `QueryClient` entero (líneas
  86-122), así que el enlace cacheado no sobrevive al cambio de cuenta.
- **Foco y textos (R15):** `Dialogo` devuelve el foco al botón que abrió
  (`devolverFoco={focoTrigger}`), `Esc` cierra por la misma vía de
  `alCambiar` → `cerrar()` (que además aborta un envío en vuelo), el error
  de guardado va en un `Aviso` con `role="alert"` (el `Aviso` de error sí lo
  lleva, `Aviso.tsx:2,57`) junto al formulario y el botón queda cargando sin
  perder lo capturado. El `Interruptor` cumple R13: `role="switch"` con su
  etiqueta visible, objetivo del *label* ≥ 44 px (`min-h-11`), foco visible
  `foco` de 2 px en acento y `motion-reduce` sin transición; su prueba
  afirma rol, etiqueta, `aria-checked` y estado deshabilitado.
- **390 px:** la e2e corre también a 390 (cuatro proyectos) con axe acotado
  al contenido del diálogo y sin desbordamiento horizontal de página
  (`enlace-dialogo.spec.ts:85-127`); el subtítulo y el enlace parten en
  líneas (`wrap-anywhere`/`min-w-0 flex-1`), sin truncar.
- **Sin filtraciones del token en trazas:** no hay capa de trazas HTTP en la
  app (sin `TraceLayer` en `api/src`); la ruta pública no registra el token
  (verificado en la revisión de la parte 2) y este diálogo no lo manda a
  ningún `href` fuera de la URL pública misma.
