---
name: security-vuln-patch
description: Find, triage and patch known vulnerabilities in the project's dependencies (and security findings in its code) through the harness flow — audit with scripts/audit-deps, decide per finding, patch with the implementer, validate with the reviewer. Use when ./init.sh fails on the dependency audit, when a CVE/GHSA affects the stack, on a periodic security pass, or when asked to check or fix vulnerabilities.
---

# security-vuln-patch

Coordina el `leader`. Parchea el `implementer`, valida el `reviewer`. El leader
no edita código ni lockfiles.

Una vulnerabilidad en una dependencia es un **bug**, no una feature: no necesita
spec, salvo que el arreglo implique una versión mayor (ver la tabla de decisión).

---

## 1. Auditar

```bash
bash scripts/audit-deps --list   # qué se va a auditar y con qué herramienta
bash scripts/audit-deps          # AUDIT_LEVEL=moderate para ser más estricto
```

- Si faltan herramientas, `audit-deps` lo dice. Propón al humano instalarlas o
  instalar `osv-scanner` (cubre varios ecosistemas). No las instales tú.
- Complementos opcionales, **solo si ya están instalados** (no los instales tú):
  `gitleaks detect` para secretos en el repositorio y `semgrep scan` para
  patrones inseguros en el código. Sus hallazgos se tratan en §5.

Guarda la salida y el triage en `progress/vulns_<YYYY-MM-DD>.md`.

## 2. Triar cada hallazgo

| Paquete | Versión | Aviso (CVE/GHSA) | Severidad | Directa / transitiva | Runtime / solo dev | ¿Se usa lo vulnerable? | Versión con arreglo | Tipo de salto |
|---|---|---|---|---|---|---|---|---|

- **¿Se usa lo vulnerable?** Lee el aviso: suele nombrar la función o la opción
  afectada. Búscala en el código (`grep`). Pon "sí", "no" o "no se pudo determinar".
  Si no se pudo determinar, trátalo como "sí".
- **Tipo de salto**: parche, menor, mayor o sin arreglo.
- **Exposición**: lee `exposure` en `.claude/stack-profile.md`. Una app pública
  sube la prioridad de todo lo que se usa en runtime.

## 3. Decidir

| Situación | Acción |
|---|---|
| Crítica o alta, en runtime, se usa, app pública | **Prioridad inmediata.** Pausa la feature en curso en un punto limpio (anótalo en `progress/current.md`) y parchea ya. |
| Arreglo con salto de parche o menor | `implementer` + `reviewer`, como un bug. Sin spec. |
| Arreglo solo con salto mayor | Añade una feature `pending` `security-upgrade-<paquete>` a `feature_list.json`. Pasa por spec y por el gate humano, porque rompe compatibilidad. Si es crítica y se usa, avisa al humano para que la priorice. |
| Sin arreglo publicado | Decide el humano: sustituir o quitar la dependencia, mitigar (desactivar la opción afectada, validar la entrada antes de llegar a ella) o aceptar el riesgo **con fecha de revisión**. Regístralo en la tabla "Riesgos aceptados" de `docs/security.md`, con
`revisar: AAAA-MM-DD` en la última columna y, en la primera, **todos** los IDs
con los que el auditor lo muestra (p. ej. `GHSA-xxxx-xxxx-xxxx / CVE-2026-1234`).
`audit-deps` deja pasar un fallo solo si todos los IDs de la salida están ahí y
vigentes. Si aparece uno sin aceptar, se lista para que lo revises. Cuando la
fecha vence, vuelve a bloquear. |
| Solo dev, no llega a producción | Prioridad baja, pero se parchea si hay arreglo de parche o menor. |

Nunca aceptes un riesgo en nombre del humano.

## 4. Instrucciones para el implementer

Al lanzarlo, incluye la fila del triage y estas reglas:

```
- Actualiza SOLO el paquete afectado, a la versión mínima que lo arregla.
- Prohibido: "npm audit fix --force", "update all" o regenerar el lockfile entero.
- Transitiva: actualiza primero el paquete directo que la trae. Si no hay
  versión que lo arregle, usa el mecanismo de override del gestor
  (npm "overrides", pnpm "pnpm.overrides", yarn "resolutions", etc.) con un
  comentario o nota que diga por qué y cuándo quitarlo.
- Si el fallo se puede reproducir con un test (por ejemplo, una entrada
  maliciosa), escríbelo primero en rojo. Si no, la suite existente y la
  auditoría hacen de test.
- Manifiesto y lockfile van en el mismo commit:
  fix(deps): bump <paquete> <antes>→<después> (<CVE o GHSA>)
- ./init.sh en verde, con AUDIT_CMD configurado si el proyecto lo usa.
- Escribe el resultado en progress/impl_vuln-<paquete>.md y devuelve solo la ruta.
```

## 5. Hallazgos en el código propio

Para hallazgos de semgrep, de una skill de revisión de seguridad o de una persona:

1. Cada hallazgo confirmado es un bug con su propia tarea.
2. El implementer escribe **primero** un test que reproduce el ataque (rojo),
   luego el arreglo (verde). El test se queda en la suite como regresión.
3. Si el arreglo cambia un comportamiento especificado, pasa por spec y gate.
4. Los secretos filtrados no se arreglan borrándolos del código: hay que
   **rotarlos** (lo hace el humano) y después limpiarlos.

## 6. Revisión y cierre

El `reviewer` comprueba:

- `bash scripts/audit-deps` ya no reporta el hallazgo.
- El diff del lockfile solo contiene el paquete y sus dependencias necesarias:
  ninguna actualización ajena.
- Tests y `./init.sh` en verde.

Al cerrar: completa `progress/vulns_<fecha>.md` con el resultado de cada fila y
muévelo al historial como cualquier sesión.

## 7. Prevención

Si `scripts/detect-stack` no muestra `dependabot` ni `renovate`, propón
configurar uno de los dos en `.claude/stack-profile.md` (sección "Herramientas
propuestas"). Si el proyecto no tiene `AUDIT_CMD`, propón activarlo en
`init.config.sh`, así cada entrega y cada revisión auditan las dependencias.
