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

## Sesión activa (2026-12-15)

```
feature: migracion-auth-roles
id: 4
rama: feat/migracion-auth-roles
inicio: 2026-12-15
plan:
  - implementer: TDD en el orden de specs/migracion-auth-roles/tasks.md (R1–R35), con tokens y JWKS locales
  - reviewer: ./init.sh independiente y veredicto en progress/review_migracion-auth-roles.md
estado: in_progress
bloqueos: la prueba real con un usuario de Clerk espera a que el humano cree la aplicación en Clerk (plan Pro)
spec_author: done (aprobada por el humano en el chat el 2026-12-15, respuestas al final de requirements.md)
implementer: en curso → progress/impl_migracion-auth-roles.md
reviewer: pendiente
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
