# Encargo: informes, KPI y archivos de salida (16, parte 2)

Reglas: `encargo-comun.md`. Archivos y orden: `reparto.md`. Empiezas tras el merge de la parte 1 (tu `Cargo.toml`, `informes.rs` y el registro en `mod.rs`/`openapi.rs` se apoyan en el suyo). Puedes hacer commit de tus archivos, en español, con los R-ids y la línea `Co-Authored-By` de este repositorio.

## Qué entregas

- R17 a R28: KPI del periodo, informe ejecutivo, informes guardados (lectura, guardado con versión, retiro lógico, proyección de cliente e histórico) y salidas PDF/CSV.
- Sustituyes los manejadores provisionales de `api/src/routes/informes.rs` que dejó la parte 1 y agregas `krilla` y `skrifa` a `api/Cargo.toml` (tras su merge; tu único cambio ahí).

## Piezas que reusás (ruta y rama verificadas)

- La migración `0017` entera y el contrato de la parte 1 (`contrato-listo.md` en esta carpeta): esquema de informes, versión de consulta, columnas de retiro y proyección. No creás otra migración.
- `facetas.unidades` ya existe en `main` (`api/src/routes/viajes.rs:605`); tu `facetas.clientes` y `vista_informe` se agregan ahí sin cambiar la respuesta normal sin el parámetro. No uses `GET /admin/clientes` de la 14 para opciones: es ruta solo-admin y un monitorista no puede llamarla; las opciones salen de tus propias facetas. Tampoco necesitas `GET /unidades` ampliado de la 15 para R17–R28.
- Escritor sin viaje: `registrar_en_catalogo` de la 15 (`feat/migracion-portal-cliente:api/src/db/eventos.rs`, verificado) con las políticas de la 0017.
- Sesión, fase y recibos como en la parte 1 (`UsuarioMonitoreo`/`Usuario`, `EscrituraNativa`/`confirmar_escritura`, `db/recibos.rs` en `main`); el 409 de versión usa el mensaje sin «viaje» de la 15 citado en el contrato.

## Pruebas por R-id (nombre y cómo falla si se rompe)

- **R17** `informes_periodo.rs::r17_kpi_cruza_el_periodo_y_excluye_papelera`: un viaje que cruza el intervalo aporta todos sus tramos visibles (también cancelados); la papelera no cuenta. Si el filtro se rompe, el total de tramos cambia.
- **R18** `informes_periodo.rs::r18_cinco_categorías_suman_el_total`: un tramo en curso tardío no cuenta a la vez como «En curso» y «Con retraso»; los completados se dividen con la regla de la 5 **solo sobre completados** (descarga y regreso requerido contra programado, faltante → reloj de cálculo, diferencia estrictamente positiva). Los cinco conteos suman el total.
- **R19** `informes_periodo.rs::r19_ejecutivo_por_salida_de_patio`: sin salida programada el tramo queda fuera aunque el viaje empiece en el periodo; selección vacía → ceros y lista vacía; el campo de validación GPS clasifica cada tramo en «Validado», «Validación parcial», «No aplica» o «Pendiente de validación» según `getInformeGps` (tu clasificador puro), y un tramo sin fecha de validación no se presenta como validado. Si el clasificador se infiere de la mera existencia de `gps_timestamp`, el caso «con fecha pero sin validar» lo delata.
- **R20** `informes_periodo.rs::r20_incidencias_una_vez_y_separadas`: dos incidencias del mismo tramo suman dos en el total de incidencias y una en tramos; la anulada no cuenta; el seguimiento histórico no se mezcla; sin tipo → «Sin tipo» y lo no reconocido → «Otro» sin notas.
- **R21** `informes_guardados.rs::r21_matriz_de_roles_y_proyección_cliente`: un `cliente_lector` ve solo la proyección (título «Informe ejecutivo», sin autor, teléfonos, notas ni JSON interno) y guardar/eliminar le da 403; un monitorista solo ve y retira sus copias; ningún histórico llega a cliente ni a monitorista. Si una exclusión se rompe, el test encuentra el campo prohibido en la respuesta.
- **R22** `informes_guardados.rs::r22_guardar_recalcula_y_compara_versión`: título vacío o cuerpo que impone filas/contadores/autor → 400; si el cálculo varió desde la consulta → 409 sin sobrescribir; misma identidad con versión vigente reemplaza solo la copia propia. Una selección sobre el tope de copia (10 000 tramos o 16 MiB, design §8) responde 413 y la copia previa queda intacta —si el tope se aplica después de escribir, el test encuentra la copia sobrescrita. Dos fases como en la parte 1 (§7 del diseño): lectura repetible para calcular, escritura que reconfirma fase, bloquea y recalcula.
- **R23** `informes_guardados.rs::r23_listado_y_detalle_congelado`: filtrar antes de paginar, total correcto, y el detalle conserva lo guardado aunque el viaje cambie después; la lista no trae el JSON de detalle.
- **R24** `informes_guardados.rs::r24_histórico_con_pertenencia_incierta`: pares `{v,t}` y filas planas se reconocen; con pertenencia incierta o estructura inválida, el admin solo recibe el resumen y «Detalle histórico no disponible», sin inventar filas ni mezclar clientes.
- **R25** `informes_guardados.rs::r25_retiro_con_versión`: versión vieja → 409; retirar uno ya retirado → 404; el retirado sale de lista, detalle y descargas, y los viajes quedan intactos.
- **R26** `informes_archivos.rs::r26_pdf_completo_sin_parciales`: el PDF trae resumen y todas las páginas con numeración; una selección vacía o sobre el tope responde el aviso para acotar filtros, sin archivo parcial ni escritura. Texto extraído en la prueba: cada fila lógica aparece una vez, con acentos y ñ.
- **R27** `informes_archivos.rs::r27_csv_con_escape_y_orden_de_la_vista`: comas, comillas, saltos y caracteres mexicanos salen entrecomillados y se leen de vuelta iguales; los diagnósticos no vuelcan valores personales (la ruta CSV de diagnósticos la entrega la parte 1; aquí se prueba de punta a punta).
- **R28** `informes_archivos.rs::r28_sin_contenido_activo`: título o celda con marcado, operadores de PDF o fórmula-like (`=`, `+`, `-`, `@` tras espacios o controles) se trata como texto en web/PDF y se neutraliza en CSV; ninguna URL ni ruta del usuario llega al archivo.

## Trampas del código que ya explotaron

- Aplicar `tramo_con_retraso` entero de la 5 fuera de los completados rompe R18 (C16-5): la expresión por categoría va en el diseño §7; usala tal cual.
- No existe clasificador GPS en Rust: la lógica («Validado», «Validación parcial», «No aplica», «Pendiente de validación», faltantes) vive en el JS legado (`getInformeGps` en `legacy/bitacora/src/index.html`). Creala como función pura desde ahí; no la infieras de la mera existencia de `gps_timestamp`.
- La versión opaca de consulta ata filtros, usuario, alcance y huella de **todos** los valores proyectados; al paginar, guardar o descargar se recalcula con reloj propio y se compara. Una hora de cálculo por lectura, nunca la del solicitante.
- El PDF ya está decidido: `krilla` 0.8.2 sin funciones por defecto y `skrifa` 0.42.1, no `printpdf` (`docs/stack.md` §5). Parte de `sonda-pdf.md`. No actives `simple-text`: trae `rustybuzz` y `ttf-parser`, sin mantenimiento. Usa Inter 4.1 en `.ttf` estática, con su licencia al lado y el sha256 que anota la sonda. Junta los acentos sueltos y cambia por «?» lo que la fuente no tenga, antes de dibujar. Agrega `BSD-2-Clause` a `api/deny.toml`, con su motivo (`arrayref`), y corre `cargo audit` y `cargo deny` completos.
- Una respuesta tardía de una consulta anterior no se muestra como si fuera la actual: espera a que se procese antes de afirmar y muta la guarda de vuelo/sesión para ver el rojo (lección B8 de la revisión de la 12).
- «Reintentar» repite solo la acción que el error visible nombra; en cuanto el error deja de mostrarse, la acción fallida se olvida (lección B7 de la segunda revisión de la 12).

## Qué no tocar

- La migración `0017` es de la parte 1 y no se toca. `routes/mod.rs` y `routes/openapi.rs` los dejó registrados la parte 1: solo agregás lo tuyo tras su merge, y regenerás el contrato generado (`openapi.json`/`tipos.ts`) al cerrar tu cambio, publicando `contrato-listo.md` v2.
- No cambies la respuesta normal de `GET /viajes` sin `vista_informe` ni el contrato de `GET /api/v2/kpis/hoy`.
- `docs/api-v2.md`, `docs/security.md` y `docs/stack.md` son de la parte 4.

Informe: `informe-2.md`, con la tabla R-id → prueba → commit y cómo quedó la composición del PDF.
