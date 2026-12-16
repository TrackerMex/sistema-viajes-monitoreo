# Escritura de monitoreo en local

16 de diciembre de 2026 · `feat/migracion-escritura-monitoreo`

La entrega reúne los 44 requisitos de [monitoreo](../specs/migracion-escritura-monitoreo/traceability.md).
Las migraciones 0007–0011 agregan el historial, recibos, estados, incidencias,
papelera y solicitudes. La API reserva los reales y la validación manual de GPS
al centro de monitoreo. Un editor puede proponer cambios en sus propios
despachos y un administrador puede revisarlos y aplicarlos.

## Ensayo reproducible

[Cómo abrir la copia local](../README.md#probar-cambios-con-datos-sintéticos) ·
[Comandos y alcance](../docs/verification.md#paridad-con-php) ·
[Decisiones y equivalencias](../docs/api-v2.md).

| Perfil | Prueba con Chromium y los servidores locales |
|---|---|
| Monitorista | En LB-0202 guardar nota y los seis conceptos GPS, recargar y confirmar que «No aplica» se conserva. Crear una incidencia, pasarla a seguimiento y resolverla. |
| Editor y administrador | En LB-0701 proponer otro destino, aplicar la solicitud y comprobar el destino en el detalle. |
| Monitorista | Enviar LB-0701 a la papelera y restaurarlo. Verificar el tramo y los horarios. |
| Monitorista | Iniciar LB-0701, devolverlo a pendiente, completar, reabrir con motivo y devolverlo a pendiente. La recarga confirmó el viaje planificado con el tramo pendiente y 11 eventos nuevos. |
| Lector | Comprobar que la consulta del cliente excluye controles, historial y datos internos de monitoreo. |

El servicio de 5175 solo activa la escritura de su copia sintética. Las
modificaciones duran hasta detenerlo. En 5174 se conserva el modo de lectura.
Ninguna prueba de estos recorridos usa los servicios de producción.

## Evidencia de regresiones

La entrega principal se consolidó en `41cfd4c`. Las pruebas y correcciones
iniciales están juntas en ese commit. La secuencia de fallos y resultados
observados queda registrada aquí y en las pruebas de regresión.

- R4, R7 y R9. La prueba de recibos después de revocar un cliente o cambiar
  de rol falló inicialmente. La política de lectura revalida el rol y el
  ámbito del cliente, además del permiso exclusivo de administración.
- R18. El alta en un tramo heredado abierto de un viaje cerrado se aceptaba.
  La prueba actual exige rechazarla sin modificar el historial.
- R23. El caso de viaje importado con tres tramos y sin recibo de eliminación
  se agregó en `f632d51` y falló porque la vista mostraba cero. En `46d3890`
  muestra los tres tramos y conserva la indicación «Requiere revisión».
- R30 y R41. En `aa9ee02` se unificó la lectura de las variantes históricas
  del GPS con la de los registros actuales. Fallaban los avisos de Vacío,
  falta de validación y cierre de varios tramos. Pasaron las 30 pruebas
  combinadas de captura y cierre. Los avisos permiten continuar.
- R34, R37 y R38. Las pruebas reprodujeron el guardado habilitado tras
  perder la escritura, la pérdida de captura al actualizar y el reenvío de
  notas tras una respuesta perdida. El bloqueo es inmediato. Los reintentos
  usan la misma clave y un éxito cierra el diálogo una sola vez.
- R43 y R44. Se compararon 19 fotografías de lectura y 22 de escritura.
  La repetición de guardar GPS en el Planificador mostró la variación del
  reloj PHP. La grabación exige que la hora devuelta coincida con la fila
  persistida antes de normalizarla. Se comprueban 15 operaciones de cambio
  de la API y la correspondencia del contrato con los tipos web.
- En `6897985` Gitleaks distingue el SHA-256 de `informe_auth.php` del
  contenido sensible en las tres fotografías que lo incluyen. Solo se permite
  esa huella en las tres rutas. Los tres controles negativos cambiaron
  la ruta, el hash o el nombre de la propiedad y siguieron detectándose.

## Verificaciones adicionales

Pasaron las 208 pruebas Playwright y se repitieron los 20 casos de detalle y
cola y los 32 de listas al ajustar el conteo y las capturas. También pasaron
las 20 pruebas de Node de la identidad local y el grabador de fotografías,
la comprobación de tipos TypeScript y el escaneo de los ocho commits de
la rama hasta `ba7e5e1`. La ejecución completa usa la base sintética
`tracker_dev_13c` en el servidor de desarrollo.

Fuera de la ejecución normal pasaron la prueba de nonce con el HTML de Vite
y las cuatro de `legacy_grabacion` contra `compose.fixtures.yml`. Estas últimas
incluyen la regrabación de todo el inventario y la detección de una captura
alterada. La prueba de acceso a Clerk real se reservó para el lanzamiento.
La [guía de verificación](../docs/verification.md#paridad-con-php) indica por
qué hay que separar la grabación de las comprobaciones de puertos y red.

## Revisión visual

Se contrastaron las vistas con las referencias 07, 09, 10 y 17 y los
componentes aprobados. Las pruebas cubren teclado y foco, contraste con axe,
movimiento reducido y ancho a 390, 768, 1024 y 1440 píxeles. Se corrigió
el retorno del foco a la fila pulsada y el paso del buscador al tramo.
El buscador distingue clientes y unidades con el mismo folio.

| Vista | Escritorio | Móvil |
|---|---|---|
| Registrar incidencia | [1440](migracion-escritura-monitoreo/registrar-1440.png) | [390](migracion-escritura-monitoreo/registrar-390.png) |
| Reabrir viaje | [1440](migracion-escritura-monitoreo/reabrir-1440.png) | [390](migracion-escritura-monitoreo/reabrir-390.png) |
| Incidencias | [1440](migracion-escritura-monitoreo/incidencias-1440.png) | [390](migracion-escritura-monitoreo/incidencias-390.png) |
| Papelera | [1440](migracion-escritura-monitoreo/papelera-1440.png) | [390](migracion-escritura-monitoreo/papelera-390.png) |
| Solicitud del cliente | [1440](migracion-escritura-monitoreo/mis-solicitudes-1440.png) | [390](migracion-escritura-monitoreo/mis-solicitudes-390.png) |
| Bandeja de administración | [1440](migracion-escritura-monitoreo/solicitudes-bandeja-1440.png) | [390](migracion-escritura-monitoreo/solicitudes-bandeja-390.png) |
