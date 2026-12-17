# Encargo: correcciones de los informes guardados (16, parte 2G, tracker-oc2)

Mismas reglas. Prueba roja primero, con su R-id. Muy buen informe; esto salió al leer el código.

1. **La lista carga todos los detalles (R23).** `listar_monitoreo` y `listar_proyeccion` traen `datos_informe` / `detalle` de todas las copias (hasta 16 MiB cada una) para filtrar y paginar en memoria. Filtro, total, orden y página van en SQL, sin leer el detalle:
   - para copias nativas, guarda al crear y al reemplazar lo necesario para buscar (económicos e id de unidad) en `informes_control` y en `informes_proyeccion`. La 0017 no está en `main`: edítala en su sitio, con las funciones SQL que escriben esas columnas. Avisa en el informe, porque obliga a recrear `tracker_dev_16`; **no la recrees tú**, la está usando la parte 1: trabaja en una base nueva, `tracker_dev_16g`, en el mismo servidor;
   - para históricos (solo admin), lee el detalle únicamente si hay filtro por unidad o texto que lo necesite, por lotes, sin tenerlos todos a la vez; para `detalle_disponible`, solo los de la página;
   - prueba con 200 copias de detalle grande que la página 1 no lee los detalles ajenos (por ejemplo, una copia fuera de la página con un JSON que fallaría al leerse), y `EXPLAIN` como `tracker_app`.
2. **Mayúsculas con acento (R23).** `sin_acentos` deja «LEÓN» sin cambiar, porque `to_ascii_lowercase` no toca «Ó»: buscar «leon» no la encuentra. Al pasar a SQL usa la misma normalización que ya usa `q` en la 5 y prueba «LEÓN», «ÑANDÚ» y una búsqueda con `%` y `_` literales.
3. **Errores tapados (R24).** `pertenencia_ok(...).await.ok()?` convierte una falla de la base en «Detalle histórico no disponible». Un error de la base se propaga; solo la pertenencia incierta quita el detalle.
4. **Tipos de incidencia para el cliente (R20, R21, design §8).** La proyección del cliente sí lleva el tipo normalizado, sin la descripción de «Otro». Agrega el desglose a `visible_json` (archivo de tracker-oc3: cambia solo esa función y anótalo) y devuélvelo en el detalle del cliente. Prueba que el total de tipos coincide y que ningún texto libre sale.

Informe: sección «Vuelta 2h» en `informe-2g.md`.
