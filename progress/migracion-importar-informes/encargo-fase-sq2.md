# Encargo: fase apagada a media petición, las que faltan (16, tracker-sq2)

En `api/tests/importaciones_guardas.rs`, con el mismo montaje que ya usaste en plantillas (transacción que retiene la fase, comprobada en `pg_locks`):

1. `POST /informes`, `PUT /informes/{id}` y `DELETE /informes/{id}`: la fase se apaga entre la guarda y la escritura; 503 y no queda copia, reemplazo, retiro, evento ni recibo. Toma la semilla de `informes_huecos.rs`.
2. `POST /importaciones/vistas-previas` y su confirmación: lo mismo; no queda lote, diagnóstico, viaje, tramo ni recibo. El libro sale de las ayudas de `importaciones_confirmar.rs`.
3. R6, decidido en la spec: otro encabezado HTTP se ignora. Una prueba que mande uno inventado y siga funcionando, y otra que confirme que faltar `Idempotency-Key` o `If-Match` donde se exigen es 400.
4. Tu archivo tarda 170 segundos. Mide qué lo alarga y bájalo sin quitar casos; si es crear el escenario por cada ruta, usa uno por prueba.

Solo tus archivos, en 5433. Sin commit. Informe: `informe-fase.md` y `listo-fase.md`.
