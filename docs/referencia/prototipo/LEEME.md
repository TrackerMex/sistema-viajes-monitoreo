# TrackerMex · Viajes y monitoreo

Extrae el ZIP y abre **TrackerMex-Prototipo.html** en un navegador moderno. Puedes pasar ese archivo a otra persona para que pruebe el prototipo sin instalar nada. Cada navegador conserva sus propios cambios.

## Para editar la interfaz

Abre **web/index.html** para trabajar con los archivos separados. La carpeta **web** contiene todo lo necesario para servir el sitio como aplicación estática. Puedes trabajar sin npm y sin compilación.

Si prefieres usar un servidor local, desde la carpeta TrackerMex ejecuta `python3 -m http.server 8080 --bind 127.0.0.1 --directory web` y abre [la demo local](http://127.0.0.1:8080/).

| Archivo | Contenido |
| --- | --- |
| web/index.html | Entrada y orden de carga de los módulos |
| web/styles.css | Estilos, diseño adaptable y transiciones |
| web/panel.js | Navegación, indicadores, unidad destacada y cronograma |
| web/operacion.js | Despacho, viajes, seguimiento, incidencias y bitácora |
| web/planificador.js | Formularios, tramos, validaciones y vista del cliente |
| web/mapa.js | Mapa vectorial esquemático, rutas y marcadores |
| web/datos.js | Viajes simulados, reglas de ejemplo y almacenamiento local |
| web/app.js | Interacciones, navegación, permisos de la demo y ventanas de diálogo |
| web/icons.js | Iconos Lucide integrados |
| web/assets/ | Logotipo, imágenes WebP, fuente Inter y licencias |
| originales/ | Tractocamión y retratos de muestra en PNG a resolución original |
| herramientas/exportar.py | Generador opcional del HTML autónomo con Python 3 |

Para actualizar el HTML autónomo después de modificar **web**, ejecuta `python3 herramientas/exportar.py` desde la carpeta TrackerMex. El comando reemplaza la copia autónoma. Haz los cambios en los archivos de **web**.

## Recorrido de prueba

1. En el inicio, selecciona **Desvío sugerido** en el viaje TN-48291. Aprueba el cambio y revisa la nueva hora estimada en la bitácora.
2. Abre **Compartir seguimiento** y elige qué información mostrar en la vista previa.
3. Cambia a **Vista cliente**, planifica un viaje, agrega un tramo y envíalo a monitoreo.
4. Vuelve a **Monitoreo** y busca el folio en **Despacho**. Abre el viaje para registrar la hora real de salida.
5. Para reiniciar, abre **Ajustes** y selecciona **Restablecer datos de ejemplo**.

El escenario usa datos simulados del 15 de diciembre de 2026. Los enlaces de seguimiento funcionan dentro del mismo navegador y origen. Las notificaciones son simuladas. Los cambios de perfil ilustran el diseño y no implementan autenticación. El prototipo no se conecta a los repositorios, al proveedor GPS ni a un servidor de producción. Utiliza datos de prueba.
