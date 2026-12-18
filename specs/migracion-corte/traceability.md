---
feature: "migracion-corte"
status: draft        # draft | approved
tags: [harness, spec]
---

# Trazabilidad — [[migracion-corte]]

> Parte local de la 17: dominio, captura, reversa, evidencia del importador,
> ensayo sintético y decisiones. La ejecución de la ventana en producción
> (fechas, firmas, congelación externa, custodia) queda en la checklist de
> [[../../docs/corte-decisiones|docs/corte-decisiones]] §Checklist de producción,
> que solo firman el humano y los responsables externos.

| Requisito | Test (archivo::nombre) | Commit (hash + mensaje) |
|---|---|---|
| R1 | `domain/corte.rs::pruebas::r1_el_cotejo_detecta_faltantes_sobrantes_y_duplicados`; inventario cotejado en `docs/corte-decisiones.md` §Retiros (84 ids: 78 con equivalente, 6 sin equivalente) | `de385b1` dominio de corte |
| R2 | `domain/corte.rs::pruebas::r2_una_resolucion_sin_fecha_evidencia_o_aprobacion_no_completa`; decisiones individuales por id (9, 28, 39, 41, 42, 47, 48, 50, 51, 52, 55, 56, 57, 69, 71) en `docs/corte-decisiones.md` | `de385b1` dominio; docs de decisiones |
| R3 | Suites de paridad existentes (`importador_verificacion.rs`, `importador_datos.rs`, fotografías de `migracion-inventario-legacy`) + `scripts/ensayo-corte` (importación con conteos y sumas) | `a90efd7` evidencia; `a27318d` ensayo |
| R4 | Suites existentes `auth_rls.rs`, `convivencia_escritura.rs`, `importaciones_rls.rs` (sesión, segundo factor, RLS, regla de oro) verificadas en la corrida focal de la 17 | verificación focal de la entrega |
| R5 | `scripts/ensayo-corte` (conteos del origen sintético por las 29 tablas); la revisión de excepciones con datos reales es paso de la checklist de producción | `a27318d` ensayo |
| R6 | Decisión y evidencia exigida en `docs/corte-decisiones.md` §Google Sheets; sustituto XLSX local probado por la 16 (`importaciones_*.rs`) | docs de decisiones |
| R7 | Decisión y evidencia exigida en `docs/corte-decisiones.md` §Make (receptor revocado, sin reactivación; sustituto solo de servidor si aparece un indispensable) | docs de decisiones |
| R8 | `domain/corte.rs::pruebas::r8_r27_en_el_limite_aun_hay_tiempo_y_un_segundo_despues_vence`; fecha, responsables y avisos reales en la checklist de producción | `de385b1` dominio; docs |
| R9 | `scripts/ensayo-corte` (bases propias con nombres del ensayo, destinos locales, cero producción) | `a27318d` ensayo |
| R10 | `corte_reversa.rs::r32_r34_simular_aplicar_dos_veces_y_verificar` + `scripts/ensayo-corte` evidencia `progress/migracion-corte/ensayo-corte.json` (ida, simulación, doble aplicación) | `2044665` reversa; `a27318d` ensayo |
| R11 | `domain/corte.rs::pruebas::r24_r28_sin_aprobacion_o_con_fallo_nunca_se_autoriza_seguir`; tiempos del ensayo en `ensayo-corte.json` | `de385b1` dominio |
| R12 | `scripts/ensayo-corte` (bases restauradas/migradas en aislamiento y cotejadas); custodia cifrada, WAL síncrona y trámite real de Clerk en la checklist de producción | `a27318d` ensayo; docs |
| R13 | `cli/reversa.rs::pruebas::r13_las_argumentos_se_validan_antes_de_tocar_entorno` + recibo único en `corte_reversa.rs` (una ejecución por ventana, reanudar sin duplicar) | `2044665` reversa |
| R14 | `scripts/ensayo-corte` §congelación simulada (usuario de solo SELECT rechazado) + suites de la 11 (`convivencia_refresco.rs`); el `stop` de `refresco` es paso de despliegue de la checklist | `a27318d` ensayo |
| R15 | `scripts/ensayo-corte` §congelación simulada; el cierre efectivo de ambos PHP es tarea externa de la checklist de producción | `a27318d` ensayo; docs |
| R16 | `scripts/ensayo-corte` (origen congelado conservado intacto tras la importación; conteos antes/después) | `a27318d` ensayo |
| R17 | `scripts/ensayo-corte` (importar completo salida 0 con reporte) + `importador_cli.rs` (códigos por fase) | `a27318d` ensayo |
| R18 | `importador/verificacion.rs` + `reporte.rs` (ambas sumas y JSON por tabla); `progress/migracion-corte/ensayo-importar.json` (29 tablas, `huella_cuadra` y sumas iguales) | `a90efd7` evidencia |
| R19 | `progress/migracion-corte/ensayo-importar.json` (correcciones, observaciones y problemas de la corrida sintética cotejados) | `a27318d` ensayo |
| R20 | Suites existentes `clerk_cli.rs` (doble pasada y códigos 1/4/5); la sincronización real de la ventana es paso de la checklist | verificación focal de la entrega |
| R21 | Suites existentes `accesos_cli.rs` / `administracion_usuarios.rs` (cotejo de cuentas, bajas y último admin) | verificación focal de la entrega |
| R22 | `corte_reversa.rs` (usuario de Clerk sin bcrypt nunca vuelve como credencial PHP, R33) + suites `clerk_cli.rs` | `2044665` reversa |
| R23 | Suite existente `convivencia_escritura.rs` (503 `solo_lectura` antes del cuerpo en toda escritura) | verificación focal de la entrega |
| R24 | `domain/corte.rs::pruebas::r24_r28_…` + fase de la 11 (`convivencia_fase.rs`); la activación productiva es firma de la checklist | `de385b1` dominio |
| R25 | Suite existente `convivencia_comandos.rs` (código 5 con capacidad encendida) + `cli/reversa.rs` (destino comprobado antes de aplicar) | `2044665` reversa |
| R26 | Suites existentes `convivencia_web.rs` y `convivencia_fase.rs` (`/fase` por rol tras activar) | verificación focal de la entrega |
| R27 | `domain/corte.rs::pruebas::r8_r27_…` (T+30/T+40/A+60) + tiempos por paso en `ensayo-corte.json` | `de385b1` dominio; `a27318d` ensayo |
| R28 | `domain/corte.rs::pruebas::r24_r28_…` (contingencia F+5…F+30) + rechazos de la reversa en `corte_reversa.rs` | `de385b1`; `2044665` |
| R29 | `cli/reversa.rs` etapas + `db/corte.rs::cambiar_estado` (apagar solo vía `tracker_cambiar_fase` de la 11; la reversa no escribe en PostgreSQL) | `2044665` reversa |
| R30 | `corte_reversa.rs` (baja compensada no aplica nada; sin cambios, paquete vacío e inspeccionable) + `docs/corte-decisiones.md` §Make/R33 (sin reponer credenciales) | `2044665` reversa |
| R31 | `corte_captura.rs::r31_sin_ventana_no_captura_y_con_ventana_captura_la_secuencia`; `r31_toda_tabla_mutable_esta_clasificada` | `de385b1` migración 0023; pruebas de la reversa |
| R32 | `corte_reversa.rs::r32_r34_…` (simular en copia, aplicar dos veces, recibo único, huella y destino rechazados) | `2044665` reversa |
| R33 | `corte_reversa.rs` (anexos: usuario de Clerk sin bcrypt y tablas sin destino se conservan, no se aplican) | `2044665` reversa |
| R34 | `corte_reversa.rs` (`verificar` conciliada tras aplicar) + `domain/corte.rs::pruebas::r34_la_conciliacion_exige_igualdad_de_conjuntos` | `2044665`; `de385b1` |
| R35 | `corte_reversa.rs` (huella alterada, destino distinto y recibo de otro paquete rechazados sin tocar el destino) | `2044665` reversa |
| R36 | Plantilla de cierre y entrega en `docs/corte-decisiones.md` §Checklist; el registro productivo lo firman los responsables en la ventana | docs de decisiones |
| R37 | `progress/migracion-corte/ensayo-corte.json` (solo conteos, sumas, huella y tiempos; el paquete de reversa no se versiona) | `a27318d` ensayo |

Regla: el reviewer no aprueba si alguna fila queda "pendiente".
Convención de commit: `feat(<scope>): <desc> (R1,R2)`.
El implementer actualiza esta tabla tras cada commit; el reviewer la valida
al aprobar (ver [[../../docs/specs|specs]] y [[../../CHECKPOINTS|CHECKPOINTS]] C5).
