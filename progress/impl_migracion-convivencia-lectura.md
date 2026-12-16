# Convivencia en modo de lectura

16 de diciembre de 2026 · rama `feat/migracion-convivencia-lectura`

La versión local integra Inicio de monitoreo. El PHP conserva las escrituras.
La migración 0006 crea la capacidad de escritura desactivada y separa los permisos
de la API y del proceso de copia. La [trazabilidad](../specs/migracion-convivencia-lectura/traceability.md)
vincula los 29 requisitos con sus pruebas y entregas.

## Evidencia local

- En la versión `538816f` pasaron compilación, 373 pruebas de Rust, 255 de
  Vitest, Clippy, lint de la web, tipos, formato y auditoría de dependencias.
  El verificador utilizó la base local separada `tracker_dev_11` con las seis
  migraciones aplicadas. La base de la rama principal conserva las cinco suyas.
- La suite omite seis pruebas opcionales. Se ejecutó aparte la de R7 contra
  el índice real de Vite. Quedan fuera una prueba de Clerk real y cuatro
  de grabación de fixtures PHP. El ensayo utiliza un origen sintético.
- Las 28 pruebas de Inicio en cuatro anchos y las 14 de Chromium con el
  binario real pasaron. La segunda suite usa sesiones y API simuladas.
  Comprueba el nonce, la ausencia de infracciones de CSP, los dos perfiles,
  la carga sin desplazar el encabezado, el texto largo y la recuperación de un error.
  Ver [escritorio](convivencia/csp-inicio-escritorio.png) y
  [celular](convivencia/csp-inicio-movil.png). La carga fría local de Inicio
  usó 388 079 bytes de recursos comprimidos según `docs/stack.md` §6.3.
- El ensayo de Docker terminó con éxito. La imagen pesó 73 091 525 bytes,
  con usuario 65532. Se verificaron el primer ciclo, el cambio simulado en
  MariaDB, su llegada en una corrida posterior a PostgreSQL, las respuestas
  HTTP y las huellas intactas del origen. Se comprobó la retirada de los
  contenedores, la red y los volúmenes creados por el ensayo.
- El incremental sin cambios sobre 73 154 viajes sintéticos tardó 11.2 s,
  con 14 MiB de pico y código 0. La prueba de borrado con dependientes comprueba
  tanto las cascadas como las referencias que se vuelven nulas.
- Las pruebas de interrupción cubren el cierre antes y después de confirmar,
  entre usuarios y con una respuesta de Clerk perdida. La conexión que protege
  el cambio de fase es la misma que escribe. El refresco conserva el bloqueo
  del importador hasta comparar sus omisiones y terminar la limpieza.
- Se revisaron el flujo de CI y sus permisos. Zizmor terminó sin hallazgos
  abiertos. Gitleaks pasó tras acotar dos marcadores literales en la plantilla
  de ejemplo. La prueba negativa detectó tanto un valor distinto como el
  marcador fuera de la plantilla.

## Comprobaciones reales que siguen abiertas

La [guía de despliegue y retirada](../docs/despliegue.md) requiere el dominio,
DNS, IP de salida de Dokploy, la cuenta de solo lectura con TLS en Hostinger,
la configuración de Clerk y las alertas. El despliegue requiere autorización.
No se publicaron imágenes ni se modificó la producción.

| Comprobación | Resultado |
|---|---|
| HTTPS, redirección, puerto de PostgreSQL y límite del proxy (R27) | Pendiente en el dominio real |
| Tiempo y memoria máxima de los primeros diez ciclos con Hostinger | Pendiente |
| Memoria del servidor tras cinco minutos sin tráfico | Pendiente |
| CSP con Clerk real, doble factor, menú de cuenta y peso de Inicio | Pendiente |
| Verificación de PHP antes, durante y después de la retirada y reactivación (R28) | Pendiente antes de anunciar |
