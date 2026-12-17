# Informe · Parte B: catálogos, lecturas y paridad (15)

R28 a R41 y R44 a R47 están hechos, con sus pruebas en verde, dos corridas seguidas. Queda una prueba en rojo en la rama que no es de mi parte: el 405 de las rutas compartidas (abajo, «Lo que falta»).

## El bloqueo del nombre de operador: `dfb3736`

- **Alta y cambio** toman `bloquear_texto` con el nombre normalizado antes de comprobar. El cambio toma el nombre anterior y el nuevo.
- **Orden:** va justo después del recibo y antes de los de unidad y operador. Nadie más lo toma, así que no puede cruzarse con el de unidades.
- **Reactivar:** ninguna ruta reactiva operadores. El alta con el nombre de uno dado de baja crea otro y pasa por `crear`, con el mismo bloqueo.
- **Pruebas:** tres, y las tres fallan sin el bloqueo. La primera escritura queda detenida con el bloqueo tomado, la segunda espera y contesta 409.

**H1 no se podía reproducir por la API.** `operadores.nombre` es `COLLATE ci_ai`, así que el índice único ya iguala mayúsculas y acentos, y la ruta recorta los espacios. Sin el bloqueo, la segunda alta ya daba 409, y también el segundo cambio (S1). El duplicado solo aparecía si el caso de uso recibía el nombre con espacios, como en el SQL de la prerrevisión: eso lo cubre `r10_r32_el_bloqueo_compara_el_nombre_sin_espacios`. El bloqueo cumple R10 y deja de depender del índice y de la ruta.

## Commits

| Commit | Qué trae |
|---|---|
| `20c15ec` | Fotografías de escritura del Planificador y `scripts/grabar-fixtures` |
| `d5b94dc` | Consultas de los catálogos y sus eventos |
| `5f9ab39` | Casos, rutas y pruebas de R28 a R41 y R47 |
| `1c4c48e` | Paridad de lecturas y catálogos; dos pruebas anteriores adaptadas a R36 |
| `dfb3736` | Bloqueo por nombre de operador |
| `96b8d69` | Paridad de crear, agregar tramo y corregir |
| `3a3a7ba` | Conexiones propias para las pruebas de simultaneidad |
| `4e6309d` | Documentos y trazabilidad de mis requisitos |

## Archivos

- **Casos:** `api/src/casos/catalogos/{mod,operadores,unidades,contactos,rutas}.rs`, `api/src/casos/consultar_empalmes.rs`.
- **Base:** `api/src/db/{operadores,unidades,contactos,rutas}.rs`, y `registrar_en_catalogo` en `eventos.rs`.
- **Rutas:** `api/src/routes/{unidades,operadores,contactos,rutas_frecuentes,empalmes,numeros_emergencia,parametros}.rs`.
- **Pruebas:** `api/tests/portal_cliente_{catalogos,lecturas,aislamiento,paridad}.rs`, `api/tests/comun/portal.rs`.
- **Documentos:** `docs/{api-v2,api-legacy,security}.md`, y mis filas de `traceability.md`.
- **De la parte A, solo agregados:** `Objeto::requerido` en `routes/captura.rs` y tres conversiones en `routes/envio.rs`.

## Requisitos y pruebas

`C` es `portal_cliente_catalogos.rs`, `L` es `portal_cliente_lecturas.rs`, `P` es `portal_cliente_paridad.rs` y `A` es `portal_cliente_aislamiento.rs`.

| R | Prueba |
|---|---|
| R28 | `L::r28_los_viajes_que_ocupan_la_unidad_o_su_operador`, `L::r28_r3_una_unidad_o_un_operador_que_no_puede_ver_es_404` |
| R29 | `L::r29_las_rutas_del_catalogo_y_de_los_tramos_una_por_firma` |
| R30 | `C::r30_ocultar_una_ruta_la_saca_de_las_frecuentes` |
| R31, R38 | `L::r31_r36_r38_los_catalogos_del_cliente_por_nombre`, `L::r3_r29_r31_r38_con_un_cliente_ajeno_la_lista_va_vacia` |
| R32 | `C::r32_da_de_alta_un_operador_con_su_evento_sin_telefonos`, `C::r32_un_nombre_repetido_es_409_y_el_de_uno_dado_de_baja_se_acepta`, `C::r10_r32_dos_altas_a_la_vez_no_repiten_el_nombre`, `C::r10_r32_el_bloqueo_compara_el_nombre_sin_espacios` |
| R33 | `C::r33_renombrar_un_operador_copia_su_nombre_a_sus_unidades`, `C::r33_el_nombre_de_otro_operador_es_409_y_sin_cambios_no_hay_evento`, `C::r10_r33_cambiar_dos_nombres_a_la_vez_no_los_repite` |
| R34 | `C::r34_un_operador_asignado_no_se_da_de_baja` |
| R35 | `C::r35_da_de_alta_una_unidad_con_el_nombre_de_su_operador`, `C::r35_el_economico_de_una_unidad_dada_de_baja_la_reactiva` |
| R36 | `L::r36_un_operador_dado_de_baja_no_sale_como_asignado`, `lectura_recursos.rs::r14_unidades_activas_por_economico_cliente_obligatorio_y_lista_vacia` |
| R37 | `C::r37_cambia_lo_que_viene_y_conserva_lo_demas`, `C::r37_el_operador_de_una_unidad_con_viajes_no_se_empalma_ni_se_quita` |
| R39 | `C::r39_da_de_alta_y_cambia_un_contacto_sin_duplicarlo`, `C::r39_un_contacto_necesita_nombre_y_un_telefono_o_un_correo` |
| R40 | `C::r40_da_de_baja_un_contacto` |
| R41 | `L::r41_los_numeros_de_emergencia_son_solo_para_monitoreo` |
| R44 | `P::r44_cada_fotografia_de_lectura_con_su_mapeo` (36 casos) |
| R45 | 25 pruebas `P::r45_*`, una por caso grabado, y `P::r45_cada_escritura_grabada_del_portal_tiene_su_prueba` |
| R46 | 14 de esas 25 (`P::r45_r46_*`) y los casos de R44. `docs/api-v2.md`, «Diferencias intencionales del portal», nombra la prueba de cada diferencia |
| R47 | `A::r47_sin_filtro_no_lee_ni_cuenta_nada_de_otro_cliente`, `A::r47_cada_lectura_con_todos_solo_da_lo_de_sus_clientes`, `A::r47_sin_filtro_no_escribe_catalogos_de_otro_cliente`, `A::r47_sin_filtro_no_programa_viajes_de_otro_cliente` |

De los requisitos comunes, en catálogos: R1 y R2 (`C::r1_r2_…`), R3 (`C::r3_…`), R4 a R6 (`C::r4_r5_r6_…`), R8 (`C::r8_…`) y R9 (`C::r9_…`). R7 va en cada prueba de alta, cambio y baja.

**R47 de verdad apaga el filtro.** Comprobé que la prueba distingue: con RLS desactivada en seis tablas fallan tres de las cuatro. La cuarta (programar viajes) siguió pasando, porque ahí no rechaza RLS: lo hacen la comprobación de cliente de `tracker_prog_*` y la falta de permisos de escritura sobre esas tablas.

## Comandos y resultado

| Comando (desde `api/`) | Resultado |
|---|---|
| `cargo test` de mis cuatro archivos, `lectura_paridad`, `lectura_recursos`, `legacy_inventario` y `legacy_fotografias`, dos veces | 110 pasan, 0 fallan, las dos |
| Los mismos ocho archivos en el PostgreSQL propio de la 15 (`localhost:5435`), a las 17:21, sobre `1fc117d` | 110 pasan, 0 fallan |
| `esquema_paridad` y `lectura_comun`, en esa misma corrida | 23 pasan, 0 fallan · 11 pasan, 1 falla (el 405 de abajo) |
| `cargo clippy --all-targets -- -D warnings` | Sin avisos |
| `bash scripts/format --check` de mis archivos | Al día |
| `node --test scripts/grabar-fixtures.test.mjs` | 17 pasan, 0 fallan |
| `grabar-fixtures --escrituras --verificar`, al grabarlas | Todas iguales. No lo repetí al final |
| `cargo test` completo en el servidor compartido (5433), a las 16:50, con A todavía editando | 592 pasan, 15 fallan, 6 ignoradas |

De esas 15 fallas, ninguna es de mis archivos:

- 11 de `portal_cliente_concurrencia` y `portal_cliente_permisos`: las repetí con el árbol más nuevo y pasan (12 y 7).
- 1 de `esquema_paridad`, por el índice nuevo de folios: A la corrigió en `fc955a2` y ya pasa.
- 2 de `entorno_dev`: la base compartida tiene otras migraciones y Docker la marca `unhealthy`. No la recreé, como pide el encargo.
- 1 de `lectura_comun`: sigue fallando, también en 5435, así que no venía del choque de bases entre worktrees. Es la de abajo.

No repetí el `cargo test` completo en 5435. No corrí `./init.sh` ni las pruebas de la web.

## Lo que falta

1. **`lectura_comun.rs::r1_otro_metodo_es_405_sin_consultar_la_base` está en rojo.** `respuestas::sin_head` contesta el 405 de las rutas compartidas sin `Allow`, y la prueba aún espera que `/viajes`, `/viajes/{id}` y `/unidades` solo admitan GET. Es de la parte A: dejé la propuesta en `pedidos-a-A.md`.
2. **Trazabilidad:** llené R28 a R41 y R44 a R47. El resto sigue pendiente.

## Dudas

1. **Resuelta.** Las dos diferencias con el PHP que salen de R25 (la ruta corregida se guarda en el catálogo y el folio marca todos los despachos que cambió) ya están nombradas en R46 desde `1fc117d`, y coinciden con `docs/api-v2.md` y sus pruebas.
2. **Mayúsculas con acento.** En los números de emergencia damos «QUERÉTARO» y el PHP daba «QUERéTARO». R41 pide «los valores» del PHP. Lo tomé como defecto suyo.
3. **Observaciones y acciones de un contacto** quedan con su valor en la bitácora. R7 solo protege teléfonos y correos, pero alguien puede escribir un teléfono ahí.
4. **Rutas con tres lugares casi llenos** (firma de más de 700 caracteres): ocultarlas responde 204 sin ocultarlas, porque no caben en el catálogo. Lo decidió A en la función.
