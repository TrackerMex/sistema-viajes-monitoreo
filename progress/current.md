# Sesión activa

> Este archivo describe el estado de la sesión en curso.
> Al cerrar la sesión, mueve este contenido a progress/history.md y deja solo esta plantilla.

---

## Plantilla (sesión sin iniciar)

```
feature: —
inicio: —
agentes lanzados: —
estado: sin sesión activa
```

## Sesión activa (2026-12-13)

```
feature: migracion-importador
id: 2
rama: feat/migracion-importador
inicio: 2026-12-13
plan:
  - implementer: TDD en el orden de specs/migracion-importador/tasks.md (R1–R25) + entregables de línea base
  - reviewer: ./init.sh independiente y veredicto en progress/review_migracion-importador.md
estado: in_progress
bloqueos: — (volcado de estructura de producción: si llega antes de terminar, solo se alinea lo que impida importar)
spec_author: done (aprobada por el humano en el chat el 2026-12-13, con las 4 recomendaciones)
implementer: entregó R1–R25; corrigió la revisión 1 con prueba primero → progress/impl_migracion-importador.md
reviewer: revisión 1 RECHAZADA (setval no se deshace con rollback en R18; R13 incremental daba código 1) → progress/review_migracion-importador.md; revisión 2 en curso
decisiones del humano (2026-12-14):
  - C4: se acepta la desviación de TDD (código de R4–R25 en c90c300 antes de sus pruebas), sin reescribir historial
  - tracker.importando: riesgo aceptado con revisión 2027-03-14; se cierra en migracion-auth-roles
  - limpiar_historico_google_sheets.php: sin saber si se usa; despachos y unidades siguen en recarga completa; se revisa en migracion-convivencia-lectura
```

---

_Cuando inicies una sesión, reemplaza la plantilla con:_

```
feature: <nombre de la feature>
id: <id en feature_list.json>
inicio: <fecha y hora>
plan:
  - <paso 1>
  - <paso 2>
estado: pending / spec_ready / in_progress / done
bloqueos: —
spec_author: pendiente / en curso / done
implementer: pendiente / en curso / done
reviewer: pendiente / en curso / aprobado / rechazado
```
