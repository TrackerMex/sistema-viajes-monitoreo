# Preguntas para el humano (dueño del negocio)

> **Resueltas el 2026-12-16:** el humano aceptó todas las recomendaciones de este
> documento y delegó en el leader las decisiones futuras (AGENTS.md §3). Cada
> spec las incorpora como «Decidido el 2026-12-16 (recomendación aceptada)».
> Quedan como **datos pendientes del humano** (no bloquean specs, sí el
> despliegue): dominio y DNS, acceso remoto a la MariaDB de Hostinger,
> proveedor de GPS y fecha y responsables del corte.

> Segunda pasada (2026-12-16): se unieron las preguntas repetidas entre specs y se
> agregaron las nuevas que propone `progress/revision-cruzada-api.md` (§4 y §8).
> Borrador con las «Preguntas para el humano» de las 15 specs en borrador:
> `pantalla-inicio`, `pantalla-despacho`, `pantalla-detalle-viaje`,
> `pantalla-mis-viajes`, `migracion-escritura-monitoreo`, `migracion-portal-cliente`,
> `migracion-importar-informes`, `migracion-corte`, `motor-reglas`,
> `enlace-publico-seguimiento`, `mapa-en-vivo`, `migracion-limpieza`,
> `mensajes-viaje`, `pantalla-bitacora` y `migracion-convivencia-lectura`.
> Cambios frente a la primera pasada: se unieron folio/obligatorios/identidad,
> ventana y autoridad, altas de Excel, retiros y visibilidad por contexto; se
> quitaron dos reconfirmaciones ya decididas (capacidad de escritura); se agregaron
> dos preguntas nuevas (enlace al restaurar, unidad sin operador).

**Total: 62 de negocio (las contesta el humano) y 19 técnicas (las decide el
leader con la recomendación de cada spec).**

---

## Las que más pesan (14)

Las de mayor impacto en dinero, en lo que ven los clientes, en lo que cada rol
puede hacer y en el día del corte. El detalle está abajo con el mismo número.

1. **Costos nuevos: ¿aceptas Clerk Pro, Sentry, servidor, imagen y respaldos?**
   Recomiendo: imagen pública, proyecto Sentry nuevo y respaldos en el corte.
   (ver N62)
2. **GPS: ¿qué proveedor, cómo entrega las posiciones y cuánto cuesta?**
   Recomiendo: webhook HTTP (o consulta periódica) y confirmar costo/contrato
   antes de activar.
   (ver N39)
3. **¿En qué dominio vive la app nueva y quién administra el DNS?**
   Recomiendo: subdominio propio, no ruta del PHP.
   (ver N58)
4. **¿Quién usa la app nueva durante la convivencia?**
   Recomiendo: todos (primero monitoreo, luego clientes); solo lee.
   (ver N15)
5. **Corte: ¿qué día y hora se reserva la ventana?**
   Recomiendo: segundo domingo tras el ensayo aprobado, 02:00 CDMX, con baja
   actividad confirmada.
   (ver N45)
6. **Corte: ¿quién decide seguir, volver atrás o cerrar?**
   Recomiendo: tu responsable y su suplente; cualquiera puede frenar.
   (ver N46)
7. **Corte: ¿a quién se avisa, por dónde y cómo se trabaja en la pausa?**
   Recomiendo: avisar 48 h antes y en cada cambio; el turno registra pendientes y
   los coteja por folio.
   (ver N47)
8. **¿Qué ve cada quién según dónde mira (detalle, informe, enlace)?**
   Recomiendo: incidencias sí y notas no para el cliente; informes sin datos
   sensibles; enlace sin operador por defecto ni cliente/placas.
   (ver N4)
9. **Reglas automáticas: ¿solo monitoreo decide y solo admin edita?**
   Recomiendo: sí.
   (ver N6)
10. **¿El aviso al cliente aprobado se publica en la conversación del viaje?**
    Recomiendo: sí, y queda en la bitácora.
    (ver N7)
11. **¿El editor ve Planificar y el lector no?**
    Recomiendo: editor con Planificar; lector sin Planificar ni botones de cambio.
    (ver N10)
12. **Enlace público: ¿uno activo por viaje y revoca quien puede crear?**
    Recomiendo: sí a ambas.
    (ver N12, N13)
13. **¿El conjunto inicial son 4 reglas con sus umbrales?**
    Recomiendo: incluir las 4 y diferir las 3 que piden GPS/ETA.
    (ver N43)
14. **Retiros: ¿se aprueba cada fila por separado tras probar sustituciones?**
    Recomiendo: sí, sin aprobar en bloque.
    (ver N49)

---

## De negocio (se aceptan en bloque con la recomendación salvo que digas otra cosa)

### Qué ve el cliente

- **N1. En el detalle de un viaje, ¿el cliente ve lo mismo que monitoreo, salvo
  el monitorista asignado?**
  Recomiendo: el cliente ve horarios reales e incidencias de sus viajes (solo
  lectura); el monitorista asignado (GEO-0x) se oculta por ser reparto interno.
  (`pantalla-detalle-viaje` R8)
- **N2. ¿El historial completo del viaje (quién cambió qué y cuándo) espera a que
  exista, o el detalle muestra desde ya solo las incidencias?**
  Recomiendo: esperar; el detalle muestra solo incidencias y el historial lo suma
  después la feature de escritura, sin mover nada.
  (`pantalla-detalle-viaje` R12–R14)
- **N3. ¿El cliente ve los mismos textos de estado que monitoreo («Programado»,
  «En patio», «En tiempo», «Sin GPS», «Con retraso», «Completado»,
  «Cancelado»)?**
  Recomiendo: los mismos, para no mantener dos lenguajes.
  (`pantalla-mis-viajes` R10)
- **N4. ¿Qué ve cada quién según dónde mira?**
  Recomiendo, en bloque:
  - detalle (monitoreo y cliente): incidencias con tipo, severidad, fecha y estado
    nuevo, sin notas internas; notas manuales y bitácora completa, solo monitoreo;
  - informe: sin contactos, GEO, notas, instrucciones ni texto libre de
    incidencias; históricos viejos, solo admin;
  - enlace público: mapa y horarios activos, operador apagado por defecto; sin
    nombre del cliente, placas ni teléfonos.
  (`pantalla-mis-viajes` R11; `migracion-escritura-monitoreo` R9;
  `migracion-importar-informes` R7; `enlace-publico-seguimiento` R5, R7)
- **N5. En la Bitácora global, ¿admin y monitorista ven exactamente los mismos
  eventos y campos?**
  Recomiendo: sí.
  (`pantalla-bitacora` R4)

### Quién puede hacer qué

- **N6. Reglas automáticas: ¿solo monitoreo las ve y decide, y solo admin edita
  umbrales?**
  Recomiendo: sí (igual que las notificaciones de planificación).
  (`motor-reglas` R1–R2, R9–R14)
- **N7. Cuando se aprueba «Avisar al cliente», ¿el aviso se publica en la
  conversación del viaje?**
  Recomiendo: sí; queda en la bitácora con la regla que lo propuso.
  (`motor-reglas` R12)
- **N8. ¿El admin solo edita umbrales y activa reglas, sin crear tipos nuevos?**
  Recomiendo: sí; un tipo nuevo sería otra feature.
  (`motor-reglas` R2)
- **N9. Catálogos (unidades, operadores, contactos): ¿solo los escribe el cliente
  editor de sus clientes?**
  Recomiendo: sí; admin, monitorista y lector solo consultan.
  (`migracion-portal-cliente` R1)
- **N10. ¿El editor ve Mis viajes, Planificar, Unidades y Contactos, y el lector
  todo menos Planificar?**
  Recomiendo: sí; los números de emergencia quedan solo como lectura para
  monitoreo.
  (`migracion-portal-cliente` R50, R65, R67)
- **N11. Iniciar, cerrar, cancelar, reabrir y mandar a papelera viajes o tramos:
  ¿solo monitoreo?**
  Recomiendo: sí.
  (`migracion-escritura-monitoreo` R13–R16, R22–R24)
- **N12. Enlace público: ¿hay un solo enlace activo por viaje (crear reemplaza,
  guardar actualiza)?**
  Recomiendo: sí.
  (`enlace-publico-seguimiento` R1–R4)
- **N13. Enlace público: ¿revoca quien puede crear (cualquiera de monitoreo, o
  editor en sus viajes)?**
  Recomiendo: sí, sin limitarlo al creador.
  (`enlace-publico-seguimiento` R4)
- **N14. Bitácora global: ¿muestra también eventos sin viaje (administrativos),
  con «—» en Folio?**
  Recomiendo: sí; concentra toda la auditoría.
  (`pantalla-bitacora` R4, R8)
- **N15. Durante la convivencia, ¿usan la app nueva todos los usuarios (primero
  monitoreo, luego clientes)?**
  Recomiendo: sí; solo lee y cada cliente ve solo lo suyo.
  (`migracion-convivencia-lectura` R22)

### Reglas de viajes y horarios

- **N16. ¿Folio único por cliente, mismos obligatorios e identidad del operador
  comprobable, iguales en portal, Excel y solicitudes?**
  Recomiendo, en bloque: folio único por cliente (sin mayúsculas ni acentos,
  fuera de papelera); obligatorios folio, unidad, operador, origen, destino y
  cuatro horarios por tramo; fechas día/mes/año o ISO con hora de CDMX y
  explícitas para cruzar medianoche; operador con la unidad (con aviso del
  alcance) e identidad comprobable; en Excel, rechazar la ficha contradictoria
  en vez de reasignarla en silencio.
  (`migracion-portal-cliente` R19, R12, R18; `migracion-importar-informes` R2, R3)
- **N17. ¿El cliente captura el regreso a origen (opcional, después de la
  descarga) y cuenta para la ocupación de la unidad?**
  Recomiendo: sí.
  (`migracion-portal-cliente` R15)
- **N18. ¿El editor cambia directo el día de captura y después solo con
  solicitud que admin aplica exactamente?**
  Recomiendo: ventana del día en hora CDMX, una solicitud por atender por
  despacho y solo del editor, con historial para ambos roles; admin aplica
  exactamente lo pedido o rechaza con motivo, sin forzar ni sustituir valores.
  (`migracion-escritura-monitoreo` R25–R28; `migracion-portal-cliente` R23–R26)
- **N19. ¿Duplicar es abrir Planificar ya lleno desde Mis viajes, con folio vacío
  y horarios movidos?**
  Recomiendo: sí, con todas las validaciones; la ruta vieja del PHP se retira.
  (`migracion-portal-cliente` R61)
- **N20. En Planificar, ¿sin borradores (botón «Enviar a monitoreo»)?**
  Recomiendo: sí.
  (`migracion-portal-cliente` R57, R59)
- **N21. ¿Se impide dar de baja a un operador asignado a una unidad hasta que
  tenga otro?**
  Recomiendo: sí.
  (`migracion-portal-cliente` R34)
- **N22. Solicitudes de edición: ¿qué cambios se aplican y con qué protecciones
  (vínculo único, horarios en orden, sin empalmes)?**
  Recomiendo: aplicar exactamente lo pedido, bloquear ante ambigüedad y revisar
  antes del corte lo histórico no aplicable.
  (`migracion-escritura-monitoreo` R28–R29)
- **N23. (Nueva, de revisión cruzada) ¿Una unidad puede quedarse sin operador
  mientras no tenga viajes activos?**
  Recomiendo: sí; bloquear la baja y las ocupaciones nuevas solo con viajes
  activos o identidad sin comprobar.
  (`migracion-portal-cliente` R34; `progress/revision-cruzada-api.md` §7)

### Incidencias y papelera

- **N24. Lo del seguimiento viejo por despacho: ¿se conserva para consulta
  (entrega, estatus, observaciones) sin seguir capturando ahí?**
  Recomiendo: sí; antes del corte se acuerda qué falta (despachos sin tramo).
  (`migracion-escritura-monitoreo` R10, R12)
- **N25. Cierre y corrección: ¿captura parcial, sin exigir todos los reales, con
  reapertura con motivo y sin volver a pendiente con reales?**
  Recomiendo: sí, más cancelar el viaje al cancelar su último tramo.
  (`migracion-escritura-monitoreo` R11, R13–R16)
- **N26. ¿Las incidencias heredadas empiezan todas como abiertas e identificadas
  como importadas, con las de despacho en vista separada?**
  Recomiendo: sí; nada se da por resuelto sin constancia.
  (`migracion-escritura-monitoreo` R17, R19, R21)
- **N27. Error de captura en incidencia: ¿anulación con motivo y sin borrado
  físico, excluidas de lo operativo?**
  Recomiendo: sí.
  (`migracion-escritura-monitoreo` R18, R20)
- **N28. Papelera: ¿restaurar devuelve junto lo eliminado en la misma operación y
  lo importado sin evidencia queda «Requiere revisión»?**
  Recomiendo: sí; el cliente pierde sus atajos de eliminación del Planificador.
  (`migracion-escritura-monitoreo` R22–R24)

### Excel e informes

- **N29. Excel: ¿solo XLSX local (25 MiB, 2 000 filas) y lo demás se exporta a
  valores?**
  Recomiendo: sí; lo de Google Sheets se decide en el corte.
  (`migracion-importar-informes` R1)
- **N30. ¿Excel solo amplía planificados compatibles (bloquea el lote con
  errores) con la misma alta del portal, sin aviso y creando despacho por
  tramo?**
  Recomiendo: sí; alta auxiliar de unidad solo para el lote validado.
  (`migracion-importar-informes` R4, R5)
- **N31. Informes: ¿KPI y generación para monitoreo, guardado para admin y
  monitorista, borrado para admin o autor?**
  Recomiendo: sí; los clientes solo consultan y descargan los de sus clientes.
  (`migracion-importar-informes` R6)
- **N32. KPI contra informe: ¿el KPI cuenta tramos que cruzan el periodo y el
  informe solo salidas del intervalo (ambos con cancelados)?**
  Recomiendo: sí, con el retraso y conteos de la API de lectura.
  (`migracion-importar-informes` R8)
- **N33. ¿Una copia por cliente, periodo, filtros y autor, con confirmación antes
  de reemplazar y borrado lógico?**
  Recomiendo: sí; los históricos no se sobrescriben.
  (`migracion-importar-informes` R9)
- **N34. Descargas: ¿PDF para KPI e informes y CSV para detalle y errores?**
  Recomiendo: sí, del conjunto íntegro del periodo y filtros.
  (`migracion-importar-informes` R10)

### Enlace público

- **N35. ¿Vigencias de 24 horas, 7 días y 30 días, con 24 horas por defecto?**
  Recomiendo: sí.
  (`enlace-publico-seguimiento` R5)
- **N36. ¿La app no envía nada (sin destinatarios ni correos): quien genera el
  enlace lo comparte por su cuenta?**
  Recomiendo: sí.
  (`enlace-publico-seguimiento` R11)
- **N37. (Nueva, de revisión cruzada) Si un viaje en papelera se restaura, ¿su
  enlace público sigue valiendo o hay que crear otro?**
  Recomiendo: revocar al mandar a papelera y exigir enlace nuevo tras restaurar.
  (`enlace-publico-seguimiento`; `progress/revision-cruzada-api.md` §4)

### Mensajes

- **N38. Si no hay teléfono del operador, ¿se usa el de la unidad como respaldo
  para el enlace de WhatsApp?**
  Recomiendo: operador primero, unidad como respaldo.
  (`mensajes-viaje` R6)

### GPS y mapa

- **N39. ¿Qué proveedor GPS y cómo entrega las posiciones (webhook, API o
  archivo)?**
  Recomiendo: webhook HTTP (o consulta periódica si el proveedor solo expone
  API).
  (`mapa-en-vivo` R2)
- **N40. ¿Cada cuánto reportan las unidades y desde cuántos minutos sin reporte
  se marca «Sin GPS»?**
  Recomiendo: «Sin GPS» a los 30 minutos.
  (`mapa-en-vivo` R2)
- **N41. ¿Cuánto se conservan las posiciones (se propone 90 días)?**
  Recomiendo: 90 días.
  (`mapa-en-vivo` R3)
- **N42. ¿El acceso del proveedor tiene costo o pide contrato/credenciales
  aparte?**
  Pendiente de confirmar con el proveedor antes de activar el adaptador real.
  (`mapa-en-vivo` R4)

### Reglas automáticas

- **N43. ¿El conjunto inicial son estas 4 reglas con estos umbrales (salida
  tarde 30 min, retraso acumulado 45 min, citas empalmadas 30 min, monitorista
  saturado 40 tramos; resto diferido al mapa)?**
  Recomiendo: incluir las 4 y diferir las 3 que piden GPS/ETA.
  (`motor-reglas` R1)
- **N44. Al editar una propuesta, ¿cambia sus parámetros y al descartar cierra
  con motivo opcional?**
  Recomiendo: sí.
  (`motor-reglas` R13–R14)

### El día del corte

- **N45. ¿Qué día y hora se reserva la ventana?**
  Recomiendo: segundo domingo tras el ensayo aprobado, 02:00 CDMX, solo con baja
  actividad confirmada.
  (`migracion-corte` R1)
- **N46. ¿Quién decide seguir, volver atrás o cerrar (responsable + suplente)?**
  Recomiendo: el responsable que designes y su suplente; cualquiera puede frenar;
  el silencio mantiene la pausa.
  (`migracion-corte` R2)
- **N47. ¿A quién se avisa, por dónde y cómo se trabaja en la pausa (48 h antes,
  al inicio, ante demora o vuelta y al reanudar)?**
  Recomiendo: avisar a monitoreo y clientes por sus canales; el turno registra
  pendientes y los coteja por folio antes de capturarlos una vez.
  (`migracion-corte` R3)
- **N48. ¿Qué pausa y tiempos se aceptan (decidir a los 30 min, abrir hasta 40,
  observar 60, recuperar 30)?**
  Recomiendo: esos, validados en ensayo; no abrir una copia incompleta.
  (`migracion-corte` R4)
- **N49. ¿Se retiran estos endpoints y funciones (clientes, logística, duplicar,
  actualizar del Planificador; seguimiento en bloque; Sheets; Make)?**
  Recomiendo: decidir cada fila por separado, solo tras probar sustituciones.
  (`migracion-portal-cliente` R11; `migracion-corte` R2, R5)
- **N50. ¿Se retiran los ajustes directos y el guardado en bloque de
  seguimiento?**
  Recomiendo: sí, solo tras cubrir reales, GPS, incidencias y notas por tramo.
  (`migracion-corte` R6)
- **N51. ¿Qué se conserva de Google Sheets (fechas por script, descargas)?**
  Recomiendo: retirarlas y usar Excel local de admin; sin exportación
  automática.
  (`migracion-corte` R7)
- **N52. ¿Se mantiene el aviso a Make (navegador, receptor expuesto)?**
  Recomiendo: retirarlo y revocar el receptor; si es indispensable, integración
  autenticada antes del corte.
  (`migracion-corte` R8)
- **N53. Durante la ventana, ¿quién puede consultar el PHP congelado?**
  Recomiendo: solo personal interno autorizado; el resto, a la app nueva.
  (`migracion-corte` R9)
- **N54. ¿Cómo se custodian cambios sin campo, respaldos y la vuelta (copia
  cifrada, responsable, plazos)?**
  Recomiendo: originales y bitácora en PostgreSQL protegido + copia cifrada
  auditada.
  (`migracion-corte` R10)

### Después del corte

- **N55. ¿Cuántos días estables antes de apagar el PHP (se proponen 14)?**
  Recomiendo: 14 días.
  (`migracion-limpieza` R1)
- **N56. ¿Dónde y cuánto se guarda el respaldo final de MariaDB (se propone 1
  año fuera de producción, cifrado)?**
  Recomiendo: 1 año, acceso restringido.
  (`migracion-limpieza` R2)
- **N57. Al apagar las URLs viejas, ¿se avisa 7 días antes y se redirige 30 días
  a la app nueva?**
  Recomiendo: sí.
  (`migracion-limpieza` R3)

### Convivencia (app nueva en solo lectura)

- **N58. ¿En qué dominio vive la app nueva y quién administra el DNS?**
  Recomiendo: subdominio propio, no ruta del PHP; Clerk de producción pide
  registros ahí.
  (`migracion-convivencia-lectura` R4, R7)
- **N59. ¿Cada cuánto se refresca la copia (se proponen 5 minutos, atraso a los
  15)?**
  Recomiendo: 5 minutos (bajar a 2 si Hostinger lo permite).
  (`migracion-convivencia-lectura` R4, R21)
- **N60. ¿Alguien sigue usando el script que borra despachos de Google
  Sheets?**
  Recomiendo: pasar esas tablas a ventana por fecha aunque nadie lo corra.
  (`migracion-convivencia-lectura` R19)
- **N61. Acceso a la MariaDB de Hostinger: ¿permite MySQL remoto a la IP de
  Dokploy, usuario de solo lectura y TLS verificado?**
  Recomiendo: solo lectura, IP restringida y certificado verificado; si falta
  algo, no se sale hasta decidirlo.
  (`migracion-convivencia-lectura` R14–R15)
- **N62. ¿Aceptas los costos nuevos (Clerk Pro 25 USD/mes, Sentry, servidor,
  imagen y respaldos)?**
  Recomiendo: imagen pública, proyecto Sentry nuevo y respaldos en el corte.
  (`migracion-convivencia-lectura` R17, R29)

---

## Técnicas (decididas por el leader el 2026-12-16: todas con la recomendación)

| Spec | Pregunta (una línea) | Recomendación |
|---|---|---|
| `pantalla-inicio` | ¿Cinco KPIs sin «En riesgo» hasta el motor? (R4) | Sí, sin número inventado |
| `pantalla-inicio` | ¿El destacado es el primer con retraso y si no el primer activo? (R6) | Sí, esa regla |
| `pantalla-inicio` | ¿La tarjeta muestra Cita sin ETA, velocidad ni restantes? (R7) | Sí, por product §9 y sin datos de mentira |
| `pantalla-inicio` | ¿El panel dice «Resumen de hoy» con aviso del motor? (R9) | Sí, sin causas inventadas |
| `pantalla-inicio` | ¿El nivel bajo es solo el cronograma hasta el mapa? (R10, R11) | Sí, sin promesas de mapa |
| `pantalla-inicio` | ¿Los KPIs navegan a `/despacho` con filtros? (R5, R10) | Sí |
| `pantalla-inicio` | ¿El saludo usa el nombre de la sesión? (R2) | Sí, «Buenos días/tardes/noches, <nombre>» |
| `pantalla-despacho` | ¿Solo los filtros que soporta la API (sin «En ruta/En riesgo/Sin GPS/Alertas»)? (R4, R7) | Sí; «En riesgo» llega con el motor |
| `pantalla-despacho` | ¿La Cita muestra la del tramo activo (o última descarga si concluyó)? (R8) | Sí, la del tramo activo |
| `pantalla-despacho` | ¿Omitir la columna ETA hasta el mapa? (R8) | Sí, omitirla (no «—») |
| `pantalla-detalle-viaje` | ¿Sin velocidad, restante ni ETA hasta el GPS en vivo? (R7) | Sí, solo Cita + último reporte |
| `pantalla-detalle-viaje` | ¿El detalle usa el `id` interno en la URL (título con folio)? (R6) | Sí, `/viajes/$viajeId` |
| `pantalla-mis-viajes` | ¿En la miga va el cliente (uno) o «PORTAL DEL CLIENTE» (varios)? (R3) | Sí, así |
| `migracion-portal-cliente` | ¿Qué textos y botones lleva Planificar? (R57, R59) | «Enviar a monitoreo» + toast y aviso indicados, sin «Guardar borrador» |
| `migracion-portal-cliente` | ¿La restricción de emergencia solo lectura alcanza a la API (403 a clientes)? (R41) | Sí, guarda de monitoreo y prueba de 403 |
| `motor-reglas` | ¿«En riesgo» = alerta activa sin retraso, ganando «Con retraso»? (R11, R16) | Sí, el retraso ocurrido manda |
| `mensajes-viaje` | ¿Los avisos de mensajes van en la misma campana de monitoreo? (R12) | Sí, un panel con dos secciones; clientes solo mensajes |
| `pantalla-bitacora` | ¿Omitir «Añadir nota» en `/bitacora` (solo en el detalle)? (R6) | Sí, la página es de solo lectura |
| `enlace-publico-seguimiento` | ¿Textos «Crear enlace», «Guardar cambios», «Desactivar enlace» y aviso sin envíos? (R11, R12) | Sí, los de la spec |
