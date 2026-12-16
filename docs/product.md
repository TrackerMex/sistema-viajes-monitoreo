---
harness: product      # marca del harness: no la quites (init.sh solo lee este documento si la tiene)
status: approved      # pending | proposed | approved | skipped (el humano decidió no definirlo)
updated: 2026-12-11
---

# Producto — tracker

> Qué hace único a este proyecto. Lo armó el leader a partir del kit del equipo
> (`CLAUDE.md` original, `docs/PLAN.md` §1–2, `docs/DISENO.md`) y de los
> `PRODUCT.md` de `legacy/bitacora` y `legacy/planificador`. No hubo entrevista:
> lo que el kit no decía queda marcado **(supuesto)** hasta que alguien lo confirme.

## 1. Para quién

- **Usuario principal:** monitorista del centro de monitoreo de TRACKER MEXICO GPS (GEO-01…GEO-06). Pasa la jornada frente a pantallas de escritorio, a veces grandes y vistas a media distancia. Detecta viajes en riesgo, registra lo real (salidas, cargas, descargas, GPS) y abre incidencias.
- **Otros usuarios:**
  - `admin` de monitoreo: administra usuarios, clientes, la papelera, las reaperturas y las reglas.
  - `cliente_editor`: personal del cliente que programa sus viajes, unidades, operadores y contactos. Captura en escritorio o portátil.
  - `cliente_lector`: personal del cliente que consulta el avance de sus viajes y sus informes, y puede escribir a monitoreo en la conversación de un viaje.
  - Destinatario de un **enlace público**: alguien sin cuenta (por ejemplo, el receptor de la carga) que ve el mapa y la ETA de un solo viaje.
- **Idioma, nivel técnico y accesibilidad:** español de México. Usuarios operativos, no técnicos. WCAG AA, uso prolongado y lectura a distancia moderada; ningún estado depende solo del color.

## 2. Problema y alternativa actual

- **Qué problema resuelve:** dar una sola vista confiable de qué pasa con cada viaje: lo que el cliente programó contra lo que monitoreo registra que pasó, con trazabilidad de quién cambió qué.
- **Cómo lo resuelven hoy:** dos apps PHP sobre la misma MariaDB. La **Bitácora** la usa monitoreo y los clientes en lectura; el **Planificador** lo usan los clientes para capturar. Antes de eso, Google Sheets (todavía hay exportación a Sheets y webhooks de Make).
- **Por qué eso no basta:**
  - La lógica está duplicada en las dos APIs (`actualizar_tramo`, `completar_tramo`, incidencias, GPS…): cada cambio de regla se hace dos veces.
  - El rol `editor` significa cosas distintas en cada app.
  - Los frontends son archivos únicos enormes (unas 25,600 y 7,700 líneas).
  - No hay coordenadas, así que no hay mapa ni ETA.
  - La sesión está expuesta a XSS (token en `localStorage`) y el CORS está abierto.

## 3. Qué lo hace distinto

1. **Programado contra real en un solo viaje:** el cliente captura lo programado y monitoreo registra lo real, sobre el mismo registro. La API impide que un rol escriba lo del otro.
2. **Acciones propuestas por reglas, aprobadas por una persona:** reglas claras y auditables (salida tarde, cita en riesgo, GPS sin reporte…) proponen la siguiente acción; alguien la aprueba, la edita o la descarta, y queda en la bitácora de eventos.
3. **Seguimiento en vivo compartible:** mapa con la unidad, el avance por hitos y la ETA, más un enlace público con vencimiento que se puede revocar.

## 4. Tareas clave

| # | El usuario quiere… | Para… | Sabe que lo logró cuando… |
|---|---|---|---|
| T1 | (monitorista) ver de un vistazo qué viajes de hoy están en riesgo o con retraso | atenderlos antes de que el cliente llame | Inicio y Despacho le muestran los viajes marcados, con la regla que los marcó y el siguiente paso |
| T2 | (monitorista) registrar lo real de un tramo: salidas, carga, descarga, vacío, GPS e incidencias | dejar la bitácora completa y confiable | el detalle del viaje muestra programado contra real, y el cambio aparece en la bitácora de eventos con su nombre y hora |
| T3 | (cliente_editor) programar un viaje con sus tramos, unidad y operador | que monitoreo lo siga sin errores de captura | el viaje aparece en Mis viajes y en Despacho; el sistema avisa si la unidad ya tiene otro viaje que se empalma o si los horarios están fuera de orden |
| T4 | (cliente) consultar el avance de sus viajes y sus informes | saber dónde va su carga sin llamar a monitoreo | Mis viajes muestra el estado y las horas reales de cada tramo, solo de sus clientes |
| T5 | (monitorista o cliente_editor) compartir el seguimiento de un viaje con alguien sin cuenta | dar visibilidad al receptor | el enlace abre el mapa y la ETA sin iniciar sesión, vence y se puede revocar |
| T6 | (monitorista y cliente) hablar de un viaje; (monitorista) avisarle algo al operador | resolver dudas sin llamadas sueltas y que quede constancia | la conversación del viaje muestra los mensajes de los dos lados con su autor y hora, la otra parte recibe el aviso en la campana, y el aviso al operador sale por WhatsApp y queda en la bitácora |
| T7 | (monitorista) revisar todo lo que pasó en la operación | reconstruir un turno o una queja | la página Bitácora filtra los eventos de todos los viajes por fecha, folio, cliente, usuario y tipo, con quién, cuándo, antes, después y qué regla lo propuso |

## 5. Vocabulario del dominio

| Término | Significa | No confundir con |
|---|---|---|
| Viaje | El despacho completo de una unidad para un cliente; puede abarcar varios días y tiene un **folio** | «Envío», «orden», «pedido» |
| Folio | Identificador del viaje que usan cliente y monitoreo | El `id` interno (nunca se muestra al cliente ni en el enlace público) |
| Tramo | Cada segmento de un viaje, numerado (`tramo_numero`), con ruta, origen, lugar de carga y destino | «Etapa», «leg» |
| Programado | Horarios que captura el cliente: `salida_patio`, `cita_carga`, `salida_carga`, `descarga_programada` | Real |
| Real | Lo que registra monitoreo: `*_real`, `vacio_real`, `regreso_origen_real` | Programado |
| Unidad | Tracto o camión del cliente, identificado por su **económico** y sus placas | «Vehículo» genérico |
| Operador | Chofer de la unidad (catálogo por cliente) | El **operador de monitoreo** (monitorista asignado al tramo) |
| Monitorista (GEO-01…GEO-06) | Persona del centro de monitoreo | El operador (chofer) |
| Cliente | Empresa que contrata el monitoreo; los usuarios cliente solo ven sus clientes (`usuario_clientes`) | Usuario |
| Incidencia | Evento registrado en un viaje o tramo, con tipo, severidad (alta, media, baja) y estado: abierta, en seguimiento o resuelta (estado: decisión del humano del 2026-12-15) | Alerta (la propone una regla) |
| Alerta y acción propuesta | Lo que genera el motor de reglas; la acción se aprueba, se edita o se descarta | Incidencia |
| Bitácora de eventos | Registro de quién cambió qué, cuándo y qué regla lo propuso | La app vieja «Bitácora» |
| Papelera | Viajes y tramos eliminados (con motivo) que se pueden restaurar | Borrado definitivo |
| Reapertura | Volver a abrir un viaje completado o cancelado, con motivo | Edición normal |
| Solicitud de edición de tramo | Petición del cliente para cambiar un tramo que ya no puede editar directamente | Edición directa |
| Planificación registrada | Notificación a monitoreo de que un cliente registró viajes nuevos (por lote: cliente, usuario y día) | Alerta |
| Enlace de seguimiento | URL pública de un viaje, con token, vencimiento y permisos | Sesión |

Estados de un viaje: `planificado`, `en_curso`, `completado`, `cancelado`. Estados de un tramo: `pendiente`, `en_curso`, `completado`, `cancelado`. Estados de una solicitud de edición: `pendiente`, `en_revision`, `aplicada`, `rechazada`, `cancelada`.

## 6. Reglas del negocio

- **Regla de oro:** el cliente captura lo programado y monitoreo registra lo real. Lo impide la API, no solo la interfaz.
- Un `cliente_editor` puede escribir `viajes`, `viaje_tramos` (solo columnas programadas), `unidades`, `operadores` y contactos, **solo de sus clientes**. Nunca escribe columnas `*_real`, `vacio_real`, `gps_*`, `operador_monitoreo` ni incidencias.
- `cliente_lector` solo lee, y solo sus clientes. La única excepción son los mensajes: lee y escribe en la conversación de los viajes de sus clientes (decisión del humano del 2026-12-15).
- `monitorista` y `admin` registran reales, GPS, incidencias (y cambian su estado: abierta → en seguimiento → resuelta; cada cambio queda en la bitácora), reaperturas y papelera. Solo `admin` administra usuarios, clientes y reglas.
- Toda consulta de un rol cliente filtra por sus clientes; en la base, RLS lo refuerza como segunda barrera.
- Los horarios programados de un tramo van en orden: salida de patio < cita de carga < salida de carga < descarga. Lo valida el servidor.
- Una unidad no puede tener dos viajes que se empalmen. Un operador tampoco (decisión del humano del 2026-12-15).
- Los tramos de un viaje van en orden: cada tramo empieza después de la descarga del anterior. Un viaje puede abarcar varios días. Lo valida el servidor (decisión del humano del 2026-12-15).
- Monitoreo no crea viajes: lo programado lo captura el cliente. La importación de la programación desde Excel sigue siendo de `admin`, como en el PHP (decisión del humano del 2026-12-15).
- Todo cambio queda en la bitácora de eventos: quién, cuándo, antes, después y qué regla lo propuso.
- Las reglas proponen; una persona decide. Ninguna regla cambia un viaje sola.
- El enlace público no muestra datos del operador salvo que se active, vence y se puede revocar. Lo generan monitoreo y el `cliente_editor` (este, solo de viajes de sus clientes y con las mismas opciones); `cliente_lector` no (decisión del humano del 2026-12-15).
- Mensajes (decisión del humano del 2026-12-15): monitoreo y el cliente se escriben dentro de la app, en una conversación por viaje, con aviso en la campana. Al operador, que no tiene cuenta, monitoreo le escribe por WhatsApp con un enlace que abre el chat con el mensaje listo (sin API ni costo). Los mensajes no se editan ni se borran, y cada mensaje y cada aviso al operador quedan en la bitácora.
- Bitácora general: `admin` y `monitorista` consultan los eventos de todos los viajes; los clientes no la ven. Las notas manuales de monitoreo en la bitácora del viaje no se editan ni se borran (decisión del humano del 2026-12-15).
- Decisiones del 2026-12-16 (el humano aceptó las recomendaciones de `progress/preguntas-negocio.md`):
  - **Qué ve el cliente:** horarios reales e incidencias de sus viajes (tipo, severidad, fecha y estado), con los mismos textos de estado que monitoreo. No ve el monitorista asignado (GEO), las notas internas ni la bitácora completa. Los informes no llevan contactos, GEO, notas ni texto libre de incidencias. El enlace público no muestra cliente, placas ni teléfonos, y el operador va apagado por defecto.
  - **Folio y obligatorios:** el folio es único por cliente (sin distinguir mayúsculas ni acentos, fuera de la papelera). Son obligatorios el folio, la unidad, el operador, el origen, el destino y los cuatro horarios de cada tramo. El operador va con la unidad.
  - **Ventana de edición:** el `cliente_editor` cambia lo programado directamente el día de captura (hora de Ciudad de México). Después, solo con una solicitud, que `admin` aplica tal cual o rechaza con motivo.
  - **Regreso a origen:** opcional; si se captura, cuenta en la ocupación de la unidad.
  - **Operadores:** un operador asignado a una unidad no se da de baja hasta tener reemplazo. Una unidad puede quedar sin operador mientras no tenga viajes activos.
  - **Incidencias:** las importadas del PHP empiezan como abiertas y marcadas como importadas. La capturada por error se anula con motivo, sin borrarse.
  - **Papelera:** restaurar devuelve junto lo que se eliminó en la misma operación. El enlace público de un viaje restaurado no revive: se crea uno nuevo.

## 7. Voz y tono

- **Cómo habla el producto:** directo y operativo. Tutea en instrucciones y errores («Selecciona la unidad»); los botones y estados nombran la acción o el hecho («Guardar seguimiento», «En riesgo»). Sin jerga técnica ni tono promocional. **(supuesto: el Planificador tutea siempre y la Bitácora mezcla tú y usted; se unifica en tú)**
- **Palabras que sí / que no:** sí: viaje, tramo, folio, unidad, operador, cita, ETA, en riesgo, retraso, real, programado. No: envío, item, registro genérico, «¡Ups!», exclamaciones.
- **Ejemplo de error:** «No se guardó la salida de carga: la hora real es anterior a la salida de patio (08:40). Corrígela y vuelve a guardar.»
- **Ejemplo de estado vacío:** «No hay viajes programados para hoy. Cuando un cliente registre uno, aparecerá aquí.»

## 8. Superficies

- [x] Web
- [ ] Móvil (la web se apila en celular, pero no hay app)
- [ ] Escritorio
- [ ] API para terceros (la API es interna; el GPS entra por webhook o API del proveedor)
- [ ] CLI
- [ ] Solo servicios internos (sin interfaz)

La dirección visual va en `docs/visual-direction.md`.

## 9. Fuera de alcance

- Decisiones operativas tomadas por un modelo de IA: las decisiones salen de reglas y personas. Un LLM, si se usa, solo redacta (resumen del día, borrador de mensaje).
- Facturación, cobranza o tarifas.
- App móvil nativa.
- Seguir escribiendo en MariaDB después del corte (ver `docs/stack.md`).
- Copiar marca, nombres o imágenes de la app del video de referencia.
- Por ahora (decisiones del humano del 2026-12-15): carretera, distancia y ventana de entrega en el tramo; el «desvío sugerido» o rutas alternativas del motor de reglas; el envío automático por WhatsApp Business API o SMS.

## 10. Restricciones

- Convivencia: Bitácora y Planificador siguen en producción hasta el corte. Mientras tanto, la app nueva solo lee una copia de MariaDB.
- La base de producción hoy es MariaDB 12.3.4 en Hostinger compartido, `u558294948_bitacora_dev` (el nombre dice dev, pero es la que usan las apps: confirmado por el humano el 2026-12-14), (sin acceso al binlog).
- El mapa en vivo depende de que el proveedor GPS dé acceso por API o webhook a las posiciones **(supuesto: pendiente de confirmar con el proveedor)**.
- Datos personales de operadores y contactos (nombres, teléfonos): no salen en el enlace público por defecto.
- Hora: todo se muestra en `America/Mexico_City`.

## 11. Aprobación

- [x] Aprobado por humano (fecha: 2026-12-11) ← aprobado por Francisco en el chat de Claude Code («aprobado, sigue con las skills y la implementación»); la casilla la marcó el leader a su pedido

Para no definirlo, el humano cambia `status` a `skipped`, marca la casilla
con la fecha y anota aquí el motivo. Ningún agente marca esta casilla.

Lo que el humano no sabía queda marcado **(supuesto)** hasta que alguien lo
confirme; `spec_author` marca los requisitos que se apoyan en uno.
