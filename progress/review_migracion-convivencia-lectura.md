# review: migracion-convivencia-lectura

Fecha: 2026-12-16 11:25 CDMX

Veredicto: RECHAZADO para cierre.

La verificación local pasó. Faltan las comprobaciones en producción de R27
y R28 y las mediciones que pide la especificación. La 11 sigue en curso.
Esta revisión no autoriza el despliegue, la publicación de la imagen ni
el corte de escritura.

Revisé la rama `feat/migracion-convivencia-lectura` desde `5f9c6bd`, con
Inicio integrado. Ejecuté `./init.sh` sobre `a9121e6` con la base local
dedicada `tracker_dev_11`. Revisé también el informe, las evidencias
y la matriz de `a3d4d3f`. Ese commit solo añade documentación y capturas
sobre el código verificado.

## C1 y C2 — Arnés y estado

- C1 no aplica a esta entrega.
- [x] Solo la 11 figura en curso en la rama. El registro de sesión deja
  separados el ensayo con datos sintéticos y los pasos pendientes de operador.

## C3 — Arquitectura

- [x] El dominio calcula el ciclo, los umbrales de aviso y la antigüedad
  sin conectarse a servicios. Los casos de uso coordinan el importador,
  Clerk y las consultas de fase. SQLx, Axum y Sentry quedan en sus adaptadores.
- [x] La API comprueba sesión y rol antes de la guarda de escritura y del
  cuerpo. La transacción vuelve a leer la fase bajo bloqueo. La web consume
  el contrato de `GET /api/v2/fase` y comparte la consulta en ambos grupos.

## C4 y C5 — Pruebas y trazabilidad

- [x] Revisé las pruebas de R1–R27 y R29. Hay entregas por grupo y
  regresiones identificables. En R13 se documentó primero el fallo por
  separar las sesiones y después se corrigió en `bf610b3`. Varios cambios
  incluyen prueba e implementación en el mismo commit. El historial por
  sí solo no acredita el orden interno de cada caso.
- [x] En R12, mientras el contrato aún carece de rutas nativas de escritura,
  una ruta de prueba ejercita el rechazo, la transición y la segunda lectura.
  En R19 se prueban el borrado físico y la reconciliación de dependencias.
- [ ] En las 29 filas encontré las 111 referencias a pruebas o guía y los
  13 commits citados en el historial. Siguen pendientes R27 y R28.
  La guía de retirada de R28 describe una prueba manual. Un ensayo con
  datos sintéticos no cubre la continuidad de las dos aplicaciones PHP
  en su entorno real.

## C6 y C7 — Especificación y sustituciones

- [x] Requisitos aprobados por delegación el 16 de diciembre. Comprobé
  las enmiendas de importación y de autenticación sobre TLS, bloqueo de
  fase, códigos de salida y rol de servicio.
- [x] Se conserva PHP durante la convivencia. La ventana incremental de
  despachos y unidades conserva la detección de bajas. La antigüedad de la
  copia y la del GPS tienen funciones separadas. La suite conserva paridad
  y aislamiento por cliente.

## C8 — Seguridad

- [x] Ejecuté `bash scripts/audit-deps`. Cargo y pnpm sin hallazgos.
  La revisión de PHP heredado tiene el alcance descrito en `docs/security.md`.
  Gitleaks no detectó fugas en 318 commits. La excepción de `a9121e6`
  solo cubre dos marcadores literales en la ruta del ejemplo y para una regla
  específica.
- [x] Revisé el rechazo de permisos de origen distintos de los admitidos,
  TLS para origen remoto, privilegios de los roles, errores de fase,
  rutas de archivos, CSP con nonce por respuesta y eventos sin datos de
  petición. Las pruebas de roles ejercitan denegaciones `42501` y RLS.
- [x] La revisión de la imagen y del workflow cubrió los privilegios por
  servicio, la publicación condicionada al ensayo y las acciones fijadas.
  El registro de zizmor 1.33.1 aportado por el equipo informa cero hallazgos
  y una supresión.

## C9 — Stack y dependencias

- [x] `bash scripts/stack-check` sin avisos. Revisé manifiesto y lockfile
  Rust de `ae274dc`, el uso de tower-http, Sentry y TLS con rustls según
  `docs/stack.md`. Sin nuevas dependencias de la web.
- [ ] La prueba de retirada y reactivación de R28 queda abierta. No se
  ha publicado la imagen ni comprobado el despliegue como parte de esta revisión.

## C10 — Formato

- [x] `bash scripts/format --check` pasó en 26 archivos con oxfmt y 40 de
  Rust. Revisé también SQL, scripts y Dockerfile. `git diff --check` limpio.

## C11 — Producto, diseño e interacción

- [x] Contrasté la interfaz con los documentos de producto y dirección
  visual y las pautas de revisión web. La línea neutra precede al encabezado
  y usa texto, ícono y hora de Ciudad de México. Revisé las capturas de
  Inicio a 390 y 1440 px en `progress/convivencia/`.
- [x] Hay pruebas de carga, atraso, datos ausentes, error, reintento y
  texto largo. La zona de aviso anuncia cambios de estado sin repetir el
  minuto. La fase inválida impide habilitar la escritura. En `538816f`
  comprobé el foco de ventana sin cambio de visibilidad y la invalidación
  compartida al cambiar la copia o la fase.

## Evidencia local complementaria

- Ejecuté las 58 comprobaciones de `scripts/prueba-imagen`. También
  ejecuté por separado la prueba de R7 que requiere el HTML real de Vite.
  Pasó con el archivo de `web/dist` producido en mi compilación.
- Revisé los resultados aportados por el coordinador sobre `538816f`.
  El ensayo aislado de R26 terminó bien, incluida la comprobación de las
  sumas de MariaDB tras propagar el cambio. La imagen midió 73 091 525 bytes.
  El coordinador confirmó la limpieza de los recursos temporales.
- Los registros de Playwright muestran 14/14 en la suite de CSP y 28/28 en
  Inicio. Cubren ambos tamaños, teclado, axe y reintento. La sesión y los
  datos de esa prueba son sintéticos. No operé Docker ni servicios reales.
- La medición de R19 registrada en `docs/stack.md` es local. Con volumen
  sintético el incremental sin cambios tardó 11.2 s y usó 14 MiB de pico.
  La carga fría de Inicio a 1440 px se midió en 388.1 KB de 16 recursos,
  sin API y con Clerk simulado.

## Observaciones para el cierre

1. R27 requiere el dominio, DNS, Dokploy, la cuenta de Hostinger de solo
   lectura limitada a la IP de salida y con TLS verificado, y las instancias
   correspondientes de Clerk y Sentry. La comprobación HTTPS con
   `--limite` incluye redirección, puerto 5432 cerrado y respuesta 429.
2. Faltan las métricas de los diez primeros ciclos de producción y de
   memoria tras cinco minutos sin tráfico. Con Clerk real faltan el peso
   de Inicio y la CSP de acceso con doble factor, menú y pantallas de ambos
   grupos.
3. R28 requiere comparar la salud de Bitácora y la entrada del Planificador
   antes, durante y después de retirar la app, confirmar que el nuevo dominio
   deja de responder y verificar la reactivación. Solo procede antes de
   congelar el origen y si nunca se habilitó la escritura nativa.
   Registrar únicamente resultados sin datos personales y repetir la revisión.

## Output de `./init.sh` independiente

La ejecución terminó con código 0. Rust registró 373 pruebas correctas
y seis omitidas. Además de R7, comprobada por separado, corresponden a
una prueba de Clerk real y cuatro de grabación de PHP. Pasaron las 255
pruebas de la web. El arnés avisó que el grafo de la rama está desactualizado.
El siguiente extracto recoge el resultado de cada etapa.

```text
✅ Build exitoso (2 s)
 Test Files  43 passed (43)
      Tests  255 passed (255)
✅ Tests pasados (254 s)
✅ Lint sin errores
✅ Código con formato
✅ Typecheck sin errores
✅ Sin vulnerabilidades sobre el umbral (o solo riesgos aceptados y vigentes)
✅ Todo verde. Listo para trabajar.
```
