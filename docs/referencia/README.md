# Referencia visual

El 2026-12-15 el equipo adoptó como referencia el **prototipo nuevo**, una versión
mejorada del anterior. Reemplaza a los `.dc.html` y a las capturas del video, que
siguen en el historial de git hasta el commit `e16211f`. Los tokens, componentes y
reglas vigentes **no** están aquí. Están en
`docs/visual-direction.md` y en `docs/DISENO.md`. De él se toma la **estructura** (riel,
encabezado, tarjetas, pantallas y diálogos); los valores de color se quedan casi iguales
a los vigentes. Si el prototipo y esos documentos no coinciden, mandan los documentos:
el prototipo **no** cumple en varios puntos el contraste, los objetivos de 44×44, el foco
ni los estados con texto, y sugiere reglas de negocio que nadie ha decidido. El análisis
completo está en `progress/explorer_prototipo-nuevo.md`.

## Contenido

| Carpeta | Qué es |
|---|---|
| `prototipo/` | El prototipo navegable: `TrackerMex-Prototipo.html` (un solo archivo, ábrelo con doble clic), `web/` (el mismo prototipo en archivos separados), `herramientas/exportar.py` (regenera el archivo único desde `web/`) y `LEEME.md` (recorrido de prueba) |
| `capturas/` | Una captura por pantalla y diálogo, en escritorio (1440 px) y en móvil (390 px). Las genera `bash scripts/capturas-prototipo` desde el prototipo |

`web/index.html` también se abre con doble clic, pero el navegador bloquea la fuente
Inter desde `file://`. Para verla con su fuente, usa el archivo único o
`python3 -m http.server 8080 --bind 127.0.0.1 --directory docs/referencia/prototipo/web`.

## Lo que el prototipo **no** es

- **No es código para copiar.** Es HTML y JavaScript sin framework, con datos simulados
  en `localStorage`. La app se construye con React, los componentes de `web/src/lib/ui/`
  y los tokens de `web/src/styles/tokens.css`.
- **No define reglas del negocio.** Permisos, regla de oro, roles y vocabulario están en
  `docs/product.md` y en `AGENTS.md` §9.1. El cambio de perfil del prototipo («Vista
  cliente») solo ilustra el diseño: no implementa autenticación.
- **Sus datos no son reales.** Folios, KPIs y personas son de muestra.
- **Imágenes (decisión del humano del 2026-12-15):** la app usa el logo y el nombre
  «TrackerMex» (`web/assets/tracker.svg`; el verde lima solo vive en el logo) y la imagen
  del tractocamión (`web/assets/tracto.webp`, generada con ChatGPT para el equipo). Los
  retratos de `equipo.webp` **no** se usan: los avatares llevan las iniciales de la persona.
- **Decisiones de negocio que sugiere y nadie ha tomado** (se deciden en la feature de
  cada una, ver `STATUS.md`): que monitoreo planifique viajes, que el cliente comparta
  enlaces, mensajería, estados de incidencia, carretera/distancia/ventana de entrega,
  empalme por operador, desvío sugerido y bitácora global.

## Qué captura mirar en cada feature

| Captura | Pantalla o diálogo | Feature |
|---|---|---|
| `01-inicio.webp`, `16-movil-inicio.webp` | Inicio del centro de monitoreo | `pantalla-inicio` |
| `02-despacho.webp` | Despacho: cola, mapa, turno de operadores y acciones propuestas | `pantalla-despacho` |
| `03-propuesta-motor-reglas.webp` | Diálogo «¿Aprobar cambio de ruta?» | `motor-reglas` (en `pantalla-despacho`, solo lectura) |
| `04-seguimiento-en-vivo.webp`, `05-seguimiento-panel-unidad.webp` | Seguimiento en vivo y ficha de unidad | `mapa-en-vivo` |
| `06-viajes.webp` | Lista de viajes con filtros | `pantalla-despacho` (lista paginada de `migracion-lectura-viajes`) |
| `07-detalle-viaje.webp`, `17-movil-detalle-viaje.webp` | Detalle de viaje: programado contra real y bitácora del viaje | `pantalla-detalle-viaje` |
| `08-compartir-seguimiento.webp`, `15-enlace-publico.webp` | Compartir seguimiento y la vista pública del enlace | `enlace-publico-seguimiento` |
| `09-registrar-incidencia.webp`, `10-incidencias.webp` | Registrar incidencia y lista de incidencias | `migracion-escritura-monitoreo` |
| `11-bitacora.webp` | Bitácora de eventos de la operación | `migracion-escritura-monitoreo` |
| `12-notificaciones.webp` | Panel de notificaciones (campana) | `migracion-notificaciones` |
| `13-cliente-mis-viajes.webp`, `18-movil-cliente.webp` | Mis viajes del portal del cliente | `pantalla-mis-viajes` |
| `14-cliente-planificar.webp` | Planificar viaje (cliente) | `migracion-portal-cliente` |
