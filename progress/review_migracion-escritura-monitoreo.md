# Revisión de escritura de monitoreo

16 de diciembre de 2026 · `feat/migracion-escritura-monitoreo`

**Veredicto APROBADO para el alcance local de la feature 13.** Revisé el
intervalo `4f275dd..ba7e5e1`. El alcance comprende la escritura sobre la
copia sintética y la convivencia en modo lectura. La autorización de
despliegue, el uso de datos reales y el corte quedan fuera de este
dictamen. Sigue vigente el [control previo a producción](produccion-pendiente.md).

## Comprobaciones

- [x] **C1 y C2.** El arnés verificó el estado del proyecto. La 13 era la
  única tarea en curso en esta rama y figuraba en el avance de la sesión.
- [x] **C3.** Revisé la separación de las reglas de dominio, los casos de
  uso, la validación HTTP y el acceso SQL. Los cambios de estado, la
  bitácora y el recibo se confirman en la misma transacción. La prueba
  que fuerza el fallo del último evento comprueba la reversión completa.
- [x] **C4.** Los 44 requisitos cuentan con al menos una prueba que nombra
  su identificador. En R23 la prueba que reproducía el conteo de cero
  tramos de un viaje importado precede a la corrección, en `f632d51` y
  `46d3890`. La entrega inicial `41cfd4c` reúne implementación y pruebas.
  Su historial por sí solo no acredita el orden de cada caso. Contrasté
  también los fallos previos de permisos sobre recibos, altas en viajes
  cerrados y actualización tras conflicto con las pruebas actuales.
- [x] **C5 y C6.** Comprobé la [aprobación delegada del 16 de diciembre](../specs/migracion-escritura-monitoreo/requirements.md)
  y las 44 filas de la [matriz](../specs/migracion-escritura-monitoreo/traceability.md).
  Las 131 referencias a archivos y casos existen. Cada fila tiene un
  commit asociado y ninguna quedó pendiente. R39 incluye el acceso
  directo a la bandeja de administración con un rol sin permiso.
- [x] **C7.** Se amplían las pantallas de lectura existentes. El detalle y
  la cola reutilizan el diálogo de incidencia. La lectura de GPS manual
  se comparte entre la captura y los avisos de cierre.
  PHP sigue disponible durante la convivencia.
- [x] **C8.** Comprobé los límites del cuerpo, las cabeceras de versión
  e idempotencia, las restricciones de rol y fase, el aislamiento entre
  clientes mediante consultas y RLS y el rechazo de cambios de
  monitoreo propuestos por el cliente. El reintento de una operación
  vuelve a comprobar el acceso al recibo tras un cambio de rol o de
  cliente. Las entradas están documentadas en [seguridad](../docs/security.md).
  Gitleaks examinó ocho commits sin alertas. Verifiqué que la excepción
  de las tres fotografías de escritura exige la huella SHA-256 exacta
  de `informe_auth.php` y las rutas correspondientes.
- [x] **C9 y C10.** Pasaron `scripts/stack-check`, las auditorías de Cargo y
  pnpm, `scripts/format --check` y `git diff --check`. Revisé las migraciones
  SQL 0007–0011 y las pruebas de paridad con PHP. No se añadieron
  dependencias. La auditoría separada de los dos proyectos PHP se omitió
  porque el equipo carece de Composer.
- [x] **C11.** Contrasté las vistas con la dirección visual y las
  [capturas](impl_migracion-escritura-monitoreo.md#revisión-visual).
  Comprobé los avisos de cierre por tramo, el tratamiento de «No aplica»
  de GPS, el borrador tras un conflicto y el bloqueo inmediato ante
  `solo_lectura`. Las pruebas de navegador cubren teclado, retorno del
  foco, contraste, movimiento reducido y objetivos táctiles a 390, 768,
  1024 y 1440 px. Las capturas finales ya muestran el mismo conteo de
  incidencias en la vista y la navegación.

## Verificación independiente

Ejecuté `./init.sh` sobre la base sintética `tracker_dev_13c`. Empezó en
`6897985`. Antes de la comprobación de formato se incorporó `ba7e5e1`, que
ajustó el formato de Gitleaks, las pruebas de navegador y la documentación.
El código ejecutable, las migraciones y las pruebas de Rust y Vitest
permanecieron iguales. El proceso terminó con código 0.

| Comprobación | Resultado |
|---|---|
| Compilación de Rust y web | Correcta |
| Rust | 486 pasaron, 0 fallaron, 6 omitidas |
| Vitest | 581 pasaron en 69 archivos, 0 fallaron |
| Clippy, oxlint, formato y TypeScript | Sin errores |
| Cargo y pnpm | Sin hallazgos sobre el umbral del proyecto |

Las seis pruebas omitidas corresponden a Clerk real, la comprobación
aislada del nonce con el índice de Vite y cuatro grabaciones de PHP.
El arnés avisó al inicio que el grafo de código necesitaba actualizarse.
Comuniqué el aviso al coordinador para el cierre.

## Evidencia de navegador del equipo

Cotejé los resultados de Playwright aportados por el coordinador. Pasaron
los 208 casos y se repitieron con éxito 20 de detalle y cola y 32 de
listas. Esas repeticiones se cuentan dentro de la cobertura original.
El [informe de implementación](impl_migracion-escritura-monitoreo.md)
detalla los recorridos con los cuatro perfiles locales. El ciclo adicional
de cambios de estado en LB-0701 dejó el viaje planificado y el tramo
pendiente tras recargar, con once eventos nuevos en la bitácora.
