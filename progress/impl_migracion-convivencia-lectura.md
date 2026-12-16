# Convivencia en modo de lectura

16 de diciembre de 2026 · rama `feat/migracion-convivencia-lectura`

La versión local integra Inicio, Despacho, Viajes, Detalle del viaje y Mis viajes. El PHP conserva las escrituras.
La migración 0006 crea la capacidad de escritura desactivada y separa los permisos
de la API y del proceso de copia. La [trazabilidad](../specs/migracion-convivencia-lectura/traceability.md)
vincula los 30 requisitos con sus pruebas y entregas.

## Entrega local con las cinco pantallas

La ampliación `8dbb1a3` recoge la decisión de probar primero en local. En `0716509`, la nueva copia retira los datos protegidos y revalida la sesión antes de volver a pedirlos. Un 403 elimina los registros anteriores incluso si el reintento falla. Las URL conservan filtros y selección. Las listas vuelven a la primera página, por lo que puede ser necesario volver a cargar páginas adicionales.

- En `2df1a78`, `bash scripts/tracker-local` aplica las seis migraciones en una base efímera y usa el importador real. Prueba dos identidades simuladas sobre la API y los permisos de producción. La cuenta de la API tiene privilegios limitados. La pantalla pide habilitar el almacenamiento si la pestaña lo bloquea.
- Se probaron entrada, salida, cambio entre grupos desde Mi cuenta, protección de clientes y campos internos, y las cinco pantallas en Chromium móvil y escritorio. Pasaron las cinco pruebas del emisor. Se probó la retirada y reactivación en dos rondas de `scripts/prueba-tracker-local`. El arranque en paralelo se rechazó sin afectar el primer proceso.
- La batería integral pasó 373 pruebas Rust y 415 web. La de R7 pasó por separado. La grabación de cuatro grupos de PHP y la comprobación de Clerk real permanecen fuera de la ejecución ordinaria. Pasaron los 20 casos del binario con CSP. Al crear redes Docker se interrumpieron solicitudes de Chromium. La ejecución completa con la red estable pasó los 160 casos en 1440, 1024, 768 y 390 px.
- El ensayo final de sincronización pasó 31 comprobaciones contando el resultado final. La imagen local de 73 222 903 bytes corre como 65532. El cambio sintético en MariaDB llegó a la copia en la siguiente corrida. El origen mantuvo sus huellas. Pasaron los ocho casos con dobles de HTTP y Docker y 58 comprobaciones del empaquetado.
- En `34eae6b`, el escaneo del historial admite dos cadenas literales de desarrollo solo en el script local. Se detectaron los cuatro controles negativos al cambiar los valores o la ruta. La compilación web habitual no contiene el selector ni el punto de emisión local.

[Selector](convivencia/local/selector-390.png) · [Inicio](convivencia/local/inicio-1440.png) · [Despacho](convivencia/local/despacho-1440.png) · [Viajes](convivencia/local/viajes-1440.png) · [Detalle](convivencia/local/detalle-390.png) · [Mis viajes](convivencia/local/mis-viajes-390.png)

## Evidencia local inicial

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
