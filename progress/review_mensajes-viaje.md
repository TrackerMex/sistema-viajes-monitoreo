# review: mensajes-viaje

Fecha: 2026-12-17
Versión revisada: `feat/mensajes-viaje` en `ecd6225` (lo propio de la 23 es `e1d0865..ecd6225`)

**Veredicto: CAMBIOS** (rechazado en esta vuelta)

Bloquea un solo punto, en la web (R12). Si un cliente abre desde la campana un mensaje de un viaje que no está entre sus 50 más recientes, la app lo marca como leído **sin enseñárselo**: el aviso desaparece y el mensaje nunca se vio.

La API, los permisos, el aislamiento entre clientes, la regla de oro, la privacidad y la idempotencia salieron bien, por lectura, con pruebas propias y rompiendo el código. Todo lo automático está en verde. El defecto no lo detecta ninguna prueba, porque la de la campana usa un viaje que no existe.

## Lo que bloquea

### 1. La campana del cliente marca como leído un mensaje que no se llegó a ver (R12)

- **Dónde:** `web/src/lib/ui/CampanaMensajes.tsx:148-167` navega a `/mis-viajes?viaje={id}` y marca siempre. `web/src/routes/_cliente/mis-viajes.tsx:42-43` busca ese viaje solo entre los ya cargados: 50 por página, los de fecha más reciente primero (`api/src/db/viajes.rs:368-371`). Si no está, la pantalla dice «El viaje seleccionado no está entre los viajes cargados. Usa «Mostrar más» para continuar.» (`mis-viajes.tsx:207-221`) y no pinta la conversación.
- **Cómo lo reproduje:** navegador a 1440 y a 390 px, sesión de cliente, 55 viajes más nuevos que el 102 y un mensaje sin leer de monitoreo en el 102. Abrí la campana y pulsé ese mensaje. Resultado: ninguna conversación en pantalla, el texto no se ve, sale `POST /notificaciones/mensajes/marcar-leida {"viaje_id":102}` y la campana queda en cero.
- **Por qué bloquea:** es el paso central de R12 («navega al viaje correspondiente y marca la conversación como leída»). Con el volumen que supone `docs/stack.md` (unos 100 viajes al día entre 40 clientes), un cliente medio pasa de 50 viajes en unas tres semanas y uno grande en días. El aviso que se pierde puede ser un cambio de cita.
- **Por qué no lo vio la prueba:** el primer caso R12 de `web/e2e/mensajes-campana.spec.ts` usa `viaje_id: 42`, que no está en los datos simulados (101 a 104). Pasa con la pantalla diciendo «No encontramos ese viaje en esta lista».
- **Qué tiene que cumplirse:** al abrir el aviso, la conversación de ese viaje se ve aunque el viaje no esté en la primera página, y la marca sale solo si se ve. La prueba debe usar un viaje que exista y otro fuera de la primera página.
- En monitoreo no pasa: `/viajes/$viajeId` carga el viaje por su id.

## Conviene corregirlo en la misma vuelta (no bloquea por sí solo)

### 2. Un sondeo que falla borra la conversación de la pantalla

`web/src/lib/ui/ConversacionViaje.tsx:431-446`: con `consulta.isError` se pinta el error **en lugar** de la lista, aunque ya hubiera mensajes. Lo reproduje con 40 mensajes y la lista a media altura (`scrollTop` 600): al fallar un sondeo con 503 desaparece todo; al recuperarse, la lista vuelve arriba del todo (0 de 2320). El borrador sí se conserva. Con señal mala en el celular pasaría cada 30 segundos. La campana ya lo hace bien: conserva lo mostrado y agrega el aviso.

### 3. Al enviar con el teclado se pierde el foco

En `ConversacionViaje.tsx` y `DialogoAvisoOperador.tsx`, el botón de enviar lleva `cargando` y además `disabled` con la condición `bloqueado`, que incluye «enviando». Eso anula la protección del propio `Boton`. Reproducido en los dos: el foco queda en `BODY`. En el diálogo pasa cuando el envío falla (500), que es cuando hay que llegar a «Reintentar». Contradice `docs/visual-direction.md` §5 («cargando sin perder el foco»).

## Puede quedar anotado

| # | Gravedad | Qué pasa | Dónde | Comprobado |
|---|---|---|---|---|
| 4 | Baja | El diálogo de WhatsApp puede quedar atascado: 500 → Reintentar → 503 de solo lectura → Reintentar → Cancelar a medio envío → reabrir. Campo y botón deshabilitados, sin aviso ni «Reintentar». Se sale recargando | `DialogoAvisoOperador.tsx`, `alCerrar` y la rama `solo_lectura` de `enviar` | En navegador |
| 5 | Baja | 500 → Reintentar → 503 de solo lectura → «Seguir editando» → enviar el mismo texto: va con una clave nueva. Si el primer intento sí se guardó, el aviso queda dos veces. `ConversacionViaje` ya tiene resuelto este caso | Mismo archivo, rama `solo_lectura` | En navegador (2 claves en 3 envíos) |
| 6 | Baja | Dos huecos seguidos: si falla el relleno de un hueco y llega otro de más de 50 mensajes, el primero se olvida sin avisar. Con 200 mensajes se quedaron fuera del 11 al 50 aun tras tres sondeos buenos. Hace falta volver dos veces tras más de 50 mensajes nuevos: raro | `ConversacionViaje.tsx:244-246` | En navegador |
| 7 | Baja | Cinco cosas correctas que ninguna prueba vigila: el teléfono no sale de un operador de otro cliente (A18; lo comprobé: usó el de la unidad); la base no deja leer las marcas de otra persona (A26); el 503 de las marcas lleva su texto propio si la fase se apaga a media petición (A32); la marca no sale si la sesión cambia mientras se navega desde la campana (W25, `CampanaMensajes.tsx:160`); y ni el texto ni el teléfono llegan a las trazas. La primera y la última importan más: son de privacidad | `api/tests/mensajes_*.rs` y `CampanaMensajes.test.tsx` | Roturas y pruebas propias |
| 8 | Baja | La tarjeta «Mensajes» suma su propio relleno al de `Tarjeta`: el contenido queda 16 px más adentro que el de las tarjetas vecinas. Su título usa `text-seccion` y las vecinas `text-titulo-tarjeta` | `ConversacionViaje.tsx:423-424` | Capturas |
| 9 | Baja | La web cuenta los caracteres en UTF-16 y la API en Unicode: un texto con muchos emojis se rechaza en la web antes del tope real | `ConversacionViaje.tsx` y `DialogoAvisoOperador.tsx`, `validar` | Lectura |
| 10 | A decidir | Leer la conversación sin pasar por la campana no la marca. El mensaje ya visto sigue contando. R12 solo pide marcar al abrir el aviso | Spec | Lectura |
| 11 | A decidir | `marcar-leida` y `marcar-todas` marcan también lo que llegó después del último sondeo y todavía no se ve. El contrato de R8 no dice hasta qué mensaje marcar | Spec | Lectura |
| 12 | A decidir | Un teléfono guardado como `1 477 123 4567` o `Cel 1: 477 123 4567` sale como `14771234567`, un número de Estados Unidos. Es lo que dice R6, pero es el único caso que encontré en que WhatsApp abriría un número que no es el del operador | `api/src/domain/mensajes.rs` | Función real, 45 entradas |
| 13 | Para la 18 | Llamar dos veces a la función de la regla deja dos mensajes. R9 no pide otra cosa; quien la llame tiene que evitarlo | 0018 | Lectura |
| 14 | Menor | `recibos.rs` convierte en 403 cualquier permiso negado por la base, también uno mal configurado, sin dejar nada en la traza | `api/src/db/recibos.rs` | Lectura |
| 15 | Trivial | `etiquetaDeEntidad` solo se usa en pruebas; un `import` de `marco.tsx` queda detrás de un `lazy`; comentarios que dicen «migracion-mensajes-viaje»; un dato e2e con `origen: "monitorista"`; respuestas simuladas con `total` y `pagina`, la forma vieja; la prueba «R13: … conservando lo mostrado» de `CampanaMensajes.test.tsx` no comprueba que se conserve | Varios | Lectura |

Dos avisos para quien una las ramas:

- `d909921` corrige la **15**, no la 23 (el alta con un campo de monitoreo vuelve a dar 403). Quien revise la 15 debe saberlo; su informe dice que hizo el mismo cambio en `78b7c2a`.
- Aquí no está la migración 0017, que vive en la rama de la 16. Al unirlas hay que aplicar la 0017 antes que la 0018.

## Lo que me pidieron mirar con cuidado

| Tema | Resultado |
|---|---|
| Aislamiento entre clientes | Bien. La API filtra por cliente y la base lo refuerza por su cuenta: con la RLS de `viajes` apagada, la de mensajes sigue aislando. También lo probé con SQL directo como `tracker_app`: 15 sentencias con cada uno de cuatro usuarios. Un cliente obtiene 0 filas o permiso negado en mensajes de otro cliente, avisos, teléfonos, marcas ajenas, eventos y recibos de otros; nadie puede borrar marcas ni cambiar o borrar avisos, y nadie puede llamar a la función de la regla |
| Perder el rol o el cliente a media petición | Bien: 403 o 404, nunca 500, y no se guarda nada |
| Regla de oro | Bien. Un cliente no puede registrar avisos por la ruta, por el caso ni por SQL. La base fija autor y origen según el rol: nadie firma como la otra parte ni como una regla |
| `recibos_escritura` en la 0018 | Equivale a la de 0007 más `cliente_lector`, con su recibo atado a sus clientes |
| `db/recibos.rs`, 42501 → 403 | No daña a viajes, incidencias, papelera, solicitudes, catálogos, Administración ni enlaces: sus suites pasan enteras. Ver el 14 |
| `routes/notificaciones.rs` | Solo cambia la visibilidad de tres funciones |
| Función de la regla | `SECURITY DEFINER`, `search_path` fijo con `pg_temp` al final, sin permiso para nadie más que `tracker_servicio`, autor nulo y regla con valor |
| Datos privados | Ni el texto, ni el teléfono, ni la URL salen en eventos, recibos o errores. Provoqué fallos de la base con la fila dentro y revisé las 138 líneas de traza: solo sale el nombre de la restricción. Ninguna prueba del repositorio lo vigila (punto 7). Lo que escriben las personas se pinta como texto |
| Teléfonos | `+52 1`, `521`, `044`, `045` y `01` quedan bien; rechaza números pegados, dígitos de más y dígitos no latinos. Ver el 12 |
| Envíos dobles y reintentos | La misma clave devuelve el mismo mensaje, también con envíos simultáneos. 40 envíos a la vez de cuatro personas dejan 40 mensajes y 40 eventos, en orden. Ver el 5 |
| Cambio de viaje con un envío pendiente | Se descarta el borrador, el error y el envío; la respuesta tardía no toca el viaje nuevo |
| Eventos en Bitácora | `mensaje_enviado` y `aviso_operador_whatsapp` salen con nombre y sin datos privados |

### Capturas

Abrí las seis de `progress/mensajes-viaje/` y otras que saqué yo: detalle de monitoreo, diálogo antes y después del 201, las dos campanas y Mis viajes, a 1440 o 390 px. Los textos largos se parten, el HTML se ve como texto y el origen de cada mensaje va escrito. Lo único fuera de sitio es el punto 8.

- **«Marcar todas» sin mensajes sale deshabilitado**, no habilitado como dice `visual-23.md`. Se ve con fondo gris y texto tenue, igual que cualquier botón deshabilitado del sistema (`docs/visual-direction.md` §5). Se distingue. No hay nada que corregir.
- **Estados sin captura guardada:** cargando, error, solo lectura, conversación vacía, campana con mensajes, sección «Mensajes» de monitoreo y diálogo de WhatsApp. R13 pide cubrir los estados y validarlos con Playwright y axe a 1440 y 390 px, no una captura de cada uno. Las pruebas los cubren; no hace falta agregarlas para cerrar.

## Código roto a propósito

Trabajé en copias fuera del repositorio, una rotura cada vez, y cada copia volvió a su estado original después. Fueron 57 roturas: 53 las detecta alguna prueba y 4 no las detecta ninguna (A18, A26, A32 y W25). En las cuatro el código entregado es correcto; lo que falta es la prueba.

En R1, R4, R5, R6 y la primera versión de R10 a R13 no consta que las pruebas fallaran antes de escribir el código. Estas roturas muestran que hoy sí fallan cuando deben.

### API y base

| Id | Req. | Qué rompí | Qué cayó |
|---|---|---|---|
| A1 | R1 | Sin `Cache-Control: no-store` | `r1_todas_las_rutas_piden_sesion_y_nunca_se_guardan_en_cache` |
| A2 | R2 | El caso no filtra por cliente (queda solo la RLS) | `r2_r3_r7_r8_las_consultas_filtran_por_cliente_aun_sin_rls` |
| A3 | R2 | Política de lectura abierta a cualquiera | `r2_rls_aisla_la_conversacion_sin_ningun_filtro`, `r2_rls_de_los_mensajes_aisla_por_si_sola` |
| A4 | R2 | `antes_de` acepta un mensaje de otro viaje | `r2_un_parametro_invalido_o_un_mensaje_de_otro_viaje_da_400` |
| A5 | R3 | Un cliente puede firmar como monitoreo | `r3_rls_fija_autor_origen_viaje_y_fase_de_un_mensaje` |
| A6 | R3 | El reintento no busca lo ya guardado | `r3_envios_simultaneos_con_la_misma_clave_dejan_un_mensaje`, `r3_repetir_la_clave_devuelve_el_mismo_mensaje_sin_duplicarlo` |
| A7 | R3 | El evento lleva el texto del mensaje | `r3_los_cuatro_roles_envian_con_su_origen_y_dejan_un_evento`, `r3_un_evento_solo_puede_ser_de_un_mensaje_propio_y_sin_su_texto` |
| A8 | R3 | Recibos sin `cliente_lector`, como en 0007 | 8 pruebas `r3_` |
| A9 | R3 | Un permiso negado por la base vuelve a ser 500 | `r3_perder_el_acceso_tras_la_comprobacion_da_403` |
| A10 | R3 | No se compara el rol de la sesión con el de la base | `r7_rol_perdido_a_media_peticion_es_403_no_500` |
| A11 | R3 | El recibo no queda atado al cliente | `r3_rls_de_los_recibos_de_un_lector` |
| A12 | R4 | `tracker_app` puede editar y borrar mensajes | `r4_la_base_no_deja_editar_ni_borrar_un_mensaje_ni_a_un_admin` |
| A13 | R4 | Sin 405 ni `Allow` | `r4_los_demas_metodos_dan_405_con_sus_metodos_permitidos` |
| A14 | R5 | La ruta y el caso admiten a un cliente | `r5_cliente_recibe_403_sin_permiso_y_otros_metodos_405_con_allow` |
| A15 | R5 | La política de avisos admite a un cliente | `r6_rol_perdido_a_media_peticion_da_403_y_sql_directo_tracker_app_bloqueado` |
| A16 | R6 | Un cliente puede leer la tabla de avisos | La misma |
| A17 | R6 | La respuesta repite el teléfono | `r6_telefono_operador_respaldo_unidad_codificacion_y_evento_sin_telefono` |
| A18 | R6 | El teléfono puede salir de un operador de otro cliente | **Ninguna** (punto 7) |
| A19 | R6 | Con el teléfono del operador inválido se usa el de la unidad | `r6_telefono_operador_respaldo_unidad_codificacion_y_evento_sin_telefono` |
| A20 | R6 | El tramo puede ser de otro viaje | `r6_viaje_o_tramo_no_visible_responde_404_identico` |
| A21 | R7 | Monitoreo cuenta sus propios mensajes | `r7_monitoreo_ve_solo_mensajes_del_cliente_con_sus_campos_y_orden` y otra |
| A22 | R7 | La campana no filtra por cliente | `r2_r3_r7_r8_las_consultas_filtran_por_cliente_aun_sin_rls` |
| A23 | R7 | Avisa de viajes de un cliente dado de baja | `r7_r8_la_campana_ve_los_mismos_viajes_que_la_conversacion` |
| A24 | R8 | Una marca vieja hace retroceder a una nueva | `r8_una_marca_que_espera_a_otra_no_la_hace_retroceder` |
| A25 | R8 | Se puede guardar la marca de otra persona | `r8_marcar_una_y_todas_solo_tocan_lo_propio` |
| A26 | R8 | La política deja leer las marcas de otra persona | **Ninguna** (punto 7) |
| A27 | R9 | `tracker_app` puede llamar a la función de la regla | `r9_solo_el_servicio_puede_firmar_como_una_regla` |
| A28 | R9 | La función no fija `search_path` | `r9_una_tabla_temporal_no_engana_a_la_funcion` |
| A29 | R9 | La función no comprueba la fase | `r9_rechaza_textos_invalidos_viajes_ocultos_y_la_convivencia` |
| A30 | R3, R6 | `confirmar()` en `recibos.rs` vuelve a dar 500 | `r3_perder_el_acceso_mientras_escribe_da_403`, `r6_perder_el_acceso_a_media_peticion_da_403` |
| A31 | R3 | El envío no toma el bloqueo del viaje | `r3_perder_el_acceso_antes_de_escribir_da_403` |
| A32 | R8 | Si la fase se apaga a media petición, el 503 de las marcas no lleva su texto propio | **Ninguna** (punto 7) |

### Web

Cada rotura corrió contra las 966 pruebas de Vitest que tocan estas pantallas.

| Id | Req. | Qué rompí | Qué cayó |
|---|---|---|---|
| W1 | R10 | El cuerpo se pinta como HTML | 1: «un cuerpo con HTML se ve como texto literal…» |
| W2 | R10 | La conversación no se reinicia al cambiar de viaje o de sesión | 3 |
| W3 | R10 | «Reintentar» con clave nueva | 2 |
| W4 | R10 | No rellena el hueco entre sondeos | 2 |
| W5 | R10 | No ordena al juntar páginas | 3 |
| W6 | R10 | Otro texto reutiliza la clave | 1 |
| W7 | R10 | Deja enviar en solo lectura | 1 |
| W8 | R11 | Abre la pestaña antes del 201 | 3 |
| W9 | R11 | Sin `noopener` | 1 |
| W10 | R11 | Enseña la URL con el teléfono | 4 |
| W11 | R11 | Cancelar a medio envío olvida la clave | 2 |
| W12 | R11 | El botón de WhatsApp sale en Mis viajes | Ninguna en Vitest; **sí en Playwright** (`mensajes-viaje.spec.ts:306`), que `init.sh` no corre |
| W13 | R12 | Abrir no marca (cliente) | 1 |
| W14 | R12 | Abrir no marca (monitoreo) | 1 |
| W15 | R12 | La campana consulta sin sesión | 1 |
| W16 | R12 | Sondeo cada 5 minutos | 2 |
| W17 | R12 | La caché no distingue la sesión | 1 |
| W18 | R12 | Marca en solo lectura | 1 |
| W19 | R13 | Corta el texto largo | 2 |
| W20 | R13 | Error de campo sin asociar | 2 |
| W21 | R13 | Sin estado vacío | 4 |
| W22 | R13 | Sin «Reintentar» | 1 |
| W23 | R9 | Bitácora enseña texto, teléfono o URL | 2 |
| W24 | R9 | Eventos sin etiqueta | 2 |
| W25 | R12 | La marca sale aunque la sesión cambió al navegar | **Ninguna**, tampoco en Playwright (punto 7) |

## Corridas

| Comando | Resultado |
|---|---|
| `CARGO_BUILD_JOBS=6 DATABASE_URL=…/tracker_rev23 E2E_PUERTO=4181 ./init.sh` | **Sale en 0.** `cargo test`: 898 pasan, 0 fallan, 6 ignoradas (1 de Clerk real, 1 del build de Vite y 4 que graban fixtures). Vitest: 1104 pasan en 100 archivos. Lint, formato, tipos y auditoría en verde |
| `E2E_PUERTO=4181 pnpm --dir web test:e2e` | **Sale en 0.** 451 pasan, 53 omitidas, 0 fallan, ninguna inestable, 11.1 min |
| `bash scripts/stack-check` | Sin avisos |
| `bash scripts/format --check` | «OK formato al día»: 604 de JS/TS, 279 de Rust y 2 de Shell. La 0018 no tiene formateador: la leí entera y está ordenada |
| `bash scripts/audit-deps` | Sin hallazgos. `composer` no está instalado: los dos `composer.lock` de `legacy/` quedan sin auditar, como antes |
| Pruebas propias en la copia (`rev23.rs`) | 5 pasan: SQL directo, trazas y errores, 40 envíos simultáneos, perder el cliente y operador de otro cliente |

Ninguna prueba falló por la carga de la máquina, así que no hizo falta repetir ninguna. Playwright reescribió 25 capturas y las restauré.

## Checklist C1 — Harness
- [x] `init.sh` completo en verde. La 23 no toca archivos del harness

## Checklist C2 — Estado coherente
- [x] Solo 1 feature `in_progress` (la 23); 17 `done` y 6 `spec_ready`
- [x] `progress/current.md` describe la sesión de la 23

## Checklist C3 — Arquitectura
- [x] `domain/mensajes.rs` es puro: sin SQL ni HTTP
- [x] Rutas → casos → `db`, como los demás módulos; los casos reciben la transacción
- [x] `db/` solo consulta; las reglas están en `domain/`, `casos/` y la 0018
- [x] Sin `unwrap()` fuera de pruebas; los errores salen con `AppError`

## Checklist C4 — TDD
- [x] Cada R1 a R13 tiene pruebas que lo nombran
- [ ] El historial no muestra la prueba primero en R1, R4, R5, R6 ni en la primera versión de R10 a R13: pruebas y código llegan en el mismo commit, y el informe lo reconoce. No bloquea: las roturas de arriba cubren los trece requisitos
- [ ] La prueba principal de R12 usa un viaje inexistente y da por bueno el defecto que bloquea

## Checklist C5 — Trazabilidad
- [x] Sin filas «pendiente». Comprobé las 140 citas (todas existen en su archivo) y todos los commits
- [x] Los 24 commits tienen formato y R-ids
- Nota: el encabezado de `traceability.md` sigue en `status: draft`, como en otras features ya cerradas

## Checklist C6 — Spec aprobada
- [x] `status: approved` y casilla marcada el 2026-12-16, por la aprobación delegada de `AGENTS.md` §3. Las enmiendas posteriores (`25ae81f`, `d1005d5`) son técnicas y están fechadas en la spec

## Checklist C7 — Sin código huérfano
- [x] N/A: no reemplaza nada. Queda `etiquetaDeEntidad`, usada solo en pruebas (punto 15)

## Checklist C8 — Seguridad
- [x] `audit-deps` limpio
- [x] Sin secretos en el diff (búsqueda por patrones; `gitleaks` no está instalado)
- [x] Entradas nuevas validadas, con pruebas de rechazo, y anotadas en `docs/security.md`
- [x] Cada operación nueva tiene autorización y prueba de acceso denegado
- [x] Ningún control desactivado

## Checklist C9 — Stack y dependencias
- [x] N/A: no cambia dependencias ni lockfiles. `stack-check` sin avisos

## Checklist C10 — Formato del código
- [x] `format --check` al día; la 0018, revisada a ojo
- [x] Sin formateo masivo ajeno

## Checklist C11 — Producto y diseño propios
- [x] `docs/product.md` y `docs/visual-direction.md` aprobados; el vocabulario y las reglas se respetan
- [x] Solo tokens: sin colores ni tamaños sueltos en las líneas nuevas
- [x] Textos en español de México, claros y sin relleno
- [ ] Estados: un sondeo fallido reemplaza la lista por el error (punto 2)
- [ ] Accesibilidad (§5 y §8): axe pasa y los objetivos miden 44 px, pero se pierde el foco al enviar (punto 3)
- [x] Ningún patrón prohibido. Pasé la skill `web-design-guidelines`: lo único abierto es el foco y que el primer error del formulario no recibe el foco al enviar

## Lo que no comprobé

- WhatsApp de verdad: nadie ha visto que un número normalizado abra el chat correcto. Conviene probar uno con `+52 1` y otro con `045` antes del corte.
- Clerk real y la app desplegada. Todo corrió con sesiones de prueba.
- Un lector de pantalla real. Revisé etiquetas, axe y foco.
- Los puntos 9, 10, 11, 13, 14 y 15 son por lectura.
- La unión con la 15 actual y con la 16 (0017): ni la compilé ni la probé.
- Las dependencias PHP de `legacy/`, por falta de `composer`.

## Output de ./init.sh

```
test result: ok. … (898 pasan, 0 fallan, 6 ignoradas en total)

 Test Files  100 passed (100)
      Tests  1104 passed (1104)

✅ Tests pasados (2331 s)
→ Lint...        $ oxlint --deny-warnings     ✅ Lint sin errores
→ Formato...     OK formato al día            ✅ Código con formato
→ Typecheck...   $ tsc --noEmit               ✅ Typecheck sin errores
→ Auditoría...   Scanning api/Cargo.lock (309 crate dependencies)
                 No known vulnerabilities found
                 ✅ Sin vulnerabilidades sobre el umbral (o solo riesgos aceptados y vigentes)

✅ Todo verde. Listo para trabajar.
  Features: 17/24 completadas | 0 pendientes
salida: 0
```
