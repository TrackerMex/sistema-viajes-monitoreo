# Implementación local — migracion-corte (2026-12-17)

Parte local de la 17 en `feat/migracion-corte` (worktree `corte-17`). Sin
producción, sin datos reales, sin `./init.sh` completo y sin recrear
contenedores. Lo que solo puede cerrar el humano en la ventana quedó como
checklist en `docs/corte-decisiones.md`.

## Qué se entregó

- **Migración 0023** (numerada tras 0021/0022 del mapa/GPS, que crean tablas
  que la captura necesita): `corte_ventanas`, `corte_cambios` y
  `corte_recibos_reversa`, sin FK al catálogo, sin privilegios para
  `tracker_app`/`tracker_servicio`, y el disparador `tracker_corte_capturar`
  en las 47 tablas mutables clasificadas. Sin ventana activa no captura
  nada: la importación y la convivencia no se ven afectadas.
- **Dominio puro** `domain/corte.rs`: plazos T+30/T+40/A+60 y F+5…F+30,
  decisión de ventana que nunca autoriza seguir sin controles ni aprobación,
  cotejo de inventario y de resoluciones por id (R1/R2), conciliación de
  conjuntos (R34) y conversión de instantes a la hora legada −06:00 (R32).
- **Importador**: el reporte por tabla ahora lleva `suma_origen`,
  `suma_destino` y `json_cuadra` además de `huella_cuadra` (R18).
- **Reversa** (`tracker-api reversa …` y `scripts/reversa-corte`): etapas
  inspeccionar/exportar/simular/aplicar/verificar; paquete con manifiesto y
  huella SHA-256; aplicación idempotente a MariaDB con recibo único por
  ventana en PostgreSQL; lo sin destino (credenciales de Clerk, bitácora,
  motor, mensajes) queda como anexo conservado, nunca aplicado (R33).
- **Ensayo** `scripts/ensayo-corte`: bases propias del ensayo sobre los
  contenedores de desarrollo, importación completa con conteos y ambas
  sumas en las 29 tablas, congelación simulada (usuario de solo SELECT no
  escribe), ventana con escrituras sintéticas y reversa simulada + aplicada
  dos veces y verificada. Evidencia en `progress/migracion-corte/`
  (`ensayo-corte.json`, `ensayo-importar.json`); el paquete no se versiona.
- **Decisiones** en `docs/corte-decisiones.md`: Sheets y Make se retiran
  (con motivo), y los quince retiros por endpoint quedan aprobados uno a
  uno por el leader con la delegación del 2026-12-16.
- **Trazabilidad** R1–R37 al día en `specs/migracion-corte/traceability.md`
  con la evidencia local; la ejecución productiva es la checklist final.

## Pendiente (solo producción, del humano)

Dominio/DNS, acceso SELECT a Hostinger con IP+TLS, fecha y responsables de
la ventana, avisos T−48 h, congelación externa de ambos PHP, revocación de
Make y cese de Apps Script en los proveedores, custodia cifrada y WAL
síncrona, trámite real de Clerk y las firmas T+30/T+40/A+60. Nada de eso se
ejecutó: el ensayo es sintético y local.
