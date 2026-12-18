# Parte 2: ETA, lecturas del mapa y enlace público (R4 a R6, R7 y R12 en la API)

17 de diciembre de 2026 · PostgreSQL en 5437, bases `tracker_dev_20` y `tracker_medir_20`

Terminada. R4 y R6 los escribió `tracker-agy` (informe 5); aquí se revisaron, se unieron y se hicieron R5 y R12.

| R-id | Pruebas | Commits |
|---|---|---|
| R4 | `domain/eta.rs::pruebas::r4_*`, `domain/mapa.rs::pruebas::r4_*` (4), `mapa_funciones.rs::r4_*` (3), `mapa_en_vivo.rs::r4_*` (2) | `5a229d8`, `eea54a6`, `d8d8920` |
| R5 | `mapa_en_vivo.rs::r5_*` (13), `domain/mapa.rs::pruebas::r5_*` (3) | `5a229d8` (contrato), `eea54a6`, `d8d8920` |
| R6 | `mapa_ubicaciones.rs::r6_*` (7) | `5a229d8`, `31bebc7`, `af80b5a` |
| R7 | `lectura_openapi.rs` (contrato al día); el sondeo es de la web | `5a229d8` |
| R12 | `enlaces_publico.rs::r12_*` (5), `mapa_funciones.rs::r12_enlace_mapa_matriz_de_visibilidad`, `ver_publico.rs::pruebas::r12_*` | `5a229d8` (SQL), `df1ae06`, `d8d8920` |
| Detalle C de la 19 | `enlaces_publico.rs::r12_el_permiso_del_mapa_sale_como_se_guardo` (SQL y Rust) y la lista cerrada de claves por nivel | `5a229d8`, `df1ae06` |

Las de R5 y R12 se vieron fallar antes del código. Las de `d8d8920` fijan reglas que ya se cumplían, así que se comprobaron al revés, rompiendo el código (abajo); la de la ETA sí falló antes del cambio.

## Reglas que la spec no decía

- **Posición vieja.** Sale siempre con su hora. Pasados 30 minutos no hay ETA ni «Detenido».
- **Kilómetros y avance** solo si la posición es reciente o de este viaje, y si origen y destino tienen coordenadas.
- **Dos viajes en curso** en la misma unidad: cuenta el que empezó después.
- **Recorrido**: 500 puntos como máximo, repartidos en el tiempo, siempre con el primero y el último.
- **Enlace público**: solo posiciones desde que empezó el viaje. Antes del primer horario real no sale ninguna, aunque monitoreo sí la vea (enmienda del leader en `design.md`). Nunca trae velocidad, rumbo, «Detenido», recorrido ni el nombre interno del lugar.

## Medición con un millón de posiciones

200 unidades, 150 viajes en curso, 342 MB, como `tracker_app`:

| Lectura | Tiempo |
|---|---|
| Seguimiento, monitoreo (200 unidades) | 36 a 56 ms |
| Seguimiento, cliente con 20 unidades | 9 a 12 ms |
| Mapa de un viaje | 3 a 4 ms |
| Recorrido de 500 puntos | 5 a 6 ms |

Con los datos fuera de memoria y la máquina cargada, la primera lectura de Seguimiento tardó de 0.4 a 2.4 s.

La primera versión del recorrido leía 5 977 025 filas. Con RLS, PostgreSQL no usa como condición de índice una comparación que llama a funciones que no son `LEAKPROOF`. Ahora los límites se calculan antes y lee 1001 como máximo; `r5_leer_la_ultima_posicion_y_la_traza_no_recorre_el_historial` falla si vuelve a pasar.

## Revisión cruzada de `tracker-agy`

| Hallazgo | Resultado |
|---|---|
| H1. El enlace y Seguimiento pueden dar otra posición | Se queda, por decisión del leader; escrito en `design.md` y con prueba |
| H2. Un 403 en vez de 404 | Choque entre dos corridas de pruebas, no un defecto (abajo) |
| H3. El límite de 30 minutos sin horarios reales no tenía prueba | Agregada en `d8d8920` |
| H4. La ETA pública no seguía el reloj de la pantalla | Corregido en `d8d8920`; la prueba falla con el código anterior |
| Rotura 4. Quitar el estado en la API no tumbaba nada | Sí la nota `r12_el_mapa_se_busca_solo_con_permiso_y_en_curso`, unitaria: la revisión solo corrió dos archivos de integración |

**El 403.** `sqlx::test` nombra cada base temporal por la ruta de la prueba, sin mirar `DATABASE_URL`. Durante la revisión, la misma suite corría dos veces en el mismo servidor y cada corrida borraba la base de la otra. Si la recrea a media prueba y aún no siembra usuarios, la API no encuentra al usuario y responde 403.

- Con dos corridas y 2.6 s de desfase salió el mismo fallo: `left: 403 right: 404` en el viaje 5.
- Sin choque, `mapa_en_vivo` y `enlaces_publico` pasaron 20 de 20 veces con `--test-threads=2` y carga de 6 a 13.

No cambió código. La regla está en `docs/verification.md`, «Features en paralelo».

## Roturas a propósito

27 cambios que rompen el código, uno por uno, en una copia (`~/.cache/tracker-copias/mapa20-mut`) y sin otra corrida en el servidor. Alguna prueba notó cada uno:

| Qué se rompió | Prueba que cae |
|---|---|
| Última posición: de otro cliente | `r5_cada_cliente_ve_solo_sus_unidades_y_sus_posiciones` |
| Última posición: del futuro | `r5_seguimiento_vivo_da_las_unidades_activas_con_su_ultima_posicion` |
| Unidades, o mapa y recorrido, sin filtro de cliente (2) | `r5_la_rls_y_el_filtro_de_cliente_bastan_cada_uno` |
| Recorrido: una hora antes del viaje | `r5_el_mapa_del_viaje_trae_posicion_paradas_y_recorrido` |
| Recorrido: de otro cliente | `r5_cada_cliente_ve_solo_sus_unidades_y_sus_posiciones` |
| Posición, o tramo por recorrer, en un viaje cerrado (2) | `r5_fuera_de_curso_no_hay_posicion_ni_eta` |
| Con dos viajes en curso, el más viejo | `r5_con_dos_viajes_en_curso_sale_el_que_empezo_despues` |
| Unidades o clientes inactivos, o sin operador de respaldo (3) | `r5_el_operador_de_la_unidad_y_las_de_un_cliente_inactivo` |
| Rol perdido a media petición sin 403 | `r5_perder_el_acceso_a_media_peticion_da_403_y_perder_el_cliente_404` |
| Parámetros desconocidos aceptados | `r5_piden_sesion_segundo_factor_y_rol` |
| 30 minutos: antigüedad hacia abajo, o 10 segundos más (2) | `r4_a_los_30_minutos_justos_es_reciente_y_un_instante_despues_ya_no` |
| Kilómetros sin origen | `r4_sin_posicion_o_sin_coordenadas_no_se_inventa_nada` |
| Enlace, barrera de la API: sin permiso, sin estado o sin ninguno (3) | `r12_el_mapa_se_busca_solo_con_permiso_y_en_curso` |
| Enlace, barrera del SQL: sin permiso o sin estado (2) | `r12_enlace_mapa_matriz_de_visibilidad` |
| Enlace: sin permiso en las dos barreras | `r12_sin_permiso_o_fuera_de_curso_no_hay_mapa` |
| Enlace: con velocidad | `r12_el_mapa_del_enlace_trae_lo_minimo` |
| Enlace: posición de otro cliente | `r12_el_enlace_no_ensena_posiciones_de_otro_viaje_ni_de_otro_cliente` |
| Enlace: posición de antes del viaje, o antes del primer real (2) | `r12_antes_del_primer_real_el_enlace_no_ensena_la_posicion` |

## Problemas de la spec

- **No hay forma de crear una ubicación.** R6 solo permite corregir las que existen y nada las llena, así que en producción todas las rutas saldrán con «Falta georreferenciar». Recomiendo una lista de lugares pendientes, sacada de los viajes, con alta desde monitoreo.
- **Un editor de cliente puede conocer las coordenadas de un lugar ajeno** si escribe su nombre exacto en un tramo propio. Solo ve el punto, nunca de quién es. Si importa, hay que separar los lugares por cliente.
- **R7 por SSE** llega con la 18, como decidió el leader. Hoy se actualiza cada 30 segundos.
