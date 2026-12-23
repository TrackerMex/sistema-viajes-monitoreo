# review: gitleaks-historial

Fecha: 2026-12-22 20:01 CST
Commit: `a0bfaeb` (`.gitleaks.toml`, `docs/security.md`)
Veredicto: **APROBADO**, sin hallazgos bloqueantes

Alcance: arreglo de seguridad fuera del ciclo SDD; no hay spec ni R-ids. No ejecuté
`./init.sh` porque ya corría una verificación completa en este worktree: el
cierre depende también de que esa verificación termine en verde.

## Qué comprobé

| Comprobación | Resultado |
|---|---|
| Binario | gitleaks 8.30.1; el sha256 del `.tar.gz` es el `GITLEAKS_SHA256` del workflow y el ejecutable es el que contiene |
| Historial de `HEAD` (804 commits: `main` más `a0bfaeb`), configuración anterior | 30 hallazgos, salida 1 |
| El mismo historial, configuración nueva | 0 hallazgos, salida 0 |
| Comando del CI (incluye todas las ramas locales, 1122 commits), configuración nueva | 0 hallazgos |
| Qué eran los 30 | 25 URL con `bitacora:bitacora` o `root:root` contra `localhost` (o `$maria` en `scripts/tracker-local`) y 5 huellas de `informe_auth.php`. Ningún otro valor |
| Los pares eran de desarrollo | `compose.dev.yml` en `b905fc1^`: `legacy-db` usa `bitacora`/`bitacora` y root `root`, publicado solo en `127.0.0.1:3307` |
| Huella | `d4abbea1…57ec4` es la que publica `docs/api-legacy.md:112`, y también la publicaba antes de retirar los submódulos (`e088b29^`) |
| Rutas de la huella | Las ocho rutas admitidas son exactamente las ocho fotografías de `escrituras/` que la contienen; las cinco nuevas entraron en `29ade38` |

Pruebas negativas, en un repo nuevo del scratchpad con valores inventados: se marcaron los 18 casos
esperados y no se marcó ninguno de los admitidos. Siguen marcándose:

- otra clave u otro usuario contra `localhost`;
- los mismos pares contra `127.0.0.1`, otro dominio o `localhost.example.com`;
- los mismos pares con `mariadb://` o `postgres://`;
- una URL con otra clave en la misma línea que una admitida;
- `@$maria` fuera de `scripts/tracker-local`, y otra clave u otra variable dentro;
- otra huella en una ruta admitida, la huella correcta en otra ruta y otro nombre de archivo con «auth».

## Hallazgos no bloqueantes

1. `docs/security.md:302`: la fila dice «Aprobado por el humano en el chat el
   2026-12-22». No puedo comprobarlo desde el repo. Solo un humano acepta riesgos
   (`docs/security.md:280`), así que el leader debe confirmar que esa aprobación
   existe antes de fusionar, o corregir la celda.
2. `.gitleaks.toml:36-37`: los dos pares se admiten en cualquier ruta y también en
   commits futuros, no solo en el historial. La fila 302 describe bien el patrón,
   pero no dice esto. Solo puede tapar esos dos valores exactos, triviales y ya
   públicos en el repo, contra `localhost`: no oculta un secreto desconocido.
3. `docs/security.md:305`: la fila tiene cinco columnas en vez de seis (falta
   «Aprobado por») y no lleva `revisar: AAAA-MM-DD`. Además pide revisar «en el
   corte» o si cambia el submódulo, y ambos ya pasaron. Es anterior a este commit,
   que edita la fila sin corregirlo.
4. `.gitleaks.toml:9`: dice «las bases locales retiradas»; era una sola base
   (`legacy-db`) con dos credenciales.

## No comprobado

- La huella contra el archivo PHP real: los submódulos se retiraron y sus objetos no
  están en este clon. Solo la cotejé con `docs/api-legacy.md`.
- Si alguna base de producción usó esos mismos pares: no se puede saber desde el repo.
