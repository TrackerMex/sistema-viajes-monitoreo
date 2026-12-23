# review: ci-imagen
Fecha: 2026-12-22
Veredicto: APROBADO

Commit revisado: `d9ef3ac` (`git diff origin/main...HEAD`, base `1641d9c`). Es un arreglo pedido
por el humano, fuera de `feature_list.json`: no hay spec, así que C4 (R-ids), C5 y C6 no aplican.

## Requisitos del encargo

| Requisito | Resultado | Evidencia propia |
|---|---|---|
| Construye y ensaya siempre en push/dispatch | Cumple | Los dos pasos no tienen `if`; simulados con la variable vacía y con valor |
| Publica solo con la variable; si falta, verde con aviso | Cumple | Vacía: aviso `::warning title=Imagen NO publicada::`, sin login ni push, verde. Con valor: login y push, sin aviso |
| Nunca publica con la clave de ensayo | Cumple | La clave de ensayo solo entra con la variable vacía, y ese caso omite la publicación |
| Si falla construir o ensayar, no publica | Cumple | Simulado: job rojo, no llega a publicar |
| SHAs, permisos, sin `${{ }}` en `run:`, login por stdin | Cumple | zizmor 1.33.1: `No findings to report. Good job! (1 suppressed)`, código 0; el token no sale en la salida simulada |
| Ensayo solo con PostgreSQL, sin secretos en la salida | Cumple | Ninguna URL de base en los registros, tampoco al fallar el servidor |
| Limpieza total aunque falle | Cumple | Ver «Casos de fallo» |
| Prueba contra scripts inexistentes | Cumple | Ver «Prueba nueva» |

## Afirmaciones del implementer comprobadas

- **`compose.produccion.yml` era inválido: cierto.** `docker compose config -q` con el archivo de
  main da `services.dokploy-network.external false schema`, código 1; con el de la rama, código 0.
  `git show b905fc1` muestra que ese commit borró la línea `networks:`. Reponerla es la corrección
  adecuada, y `scripts/prueba-imagen` ahora la vigila.
- **Nadie aplica las migraciones en producción: cierto.** `MIGRATOR` (`api/src/db/mod.rs:54`) solo
  lo usan las pruebas, `api/src/main.rs` no migra ni tiene un subcomando para hacerlo, y
  `compose.produccion.yml` tampoco. `sqlx migrate run` con `tracker_owner` funciona: el ensayo
  aplicó así las 24 migraciones, seguidas de `rol-api.sql`. La versión 0.9.1 de la guía es la de
  `db/dev/Dockerfile`.

## Ejecución real con Docker (29.10.1, Compose 5.8.1)

- `scripts/construir-imagen`: código 0, contexto sin archivos de entorno, marcador borrado.
- `scripts/ensayo-imagen`: código 0. 24 migraciones, servidor sano y endurecido, salud
  `{"estado":"ok","base":"ok"}`, web y JavaScript servidos, `leer-libro` correcto.
- `scripts/prueba-imagen` sin imagen: `todo bien`, código 0.

Casos de fallo de `ensayo-imagen` (después de cada uno: 0 contenedores, redes, volúmenes,
imágenes y temporales):

| Caso | Código |
|---|---|
| Servidor que no arranca, con la base ya preparada (`API_ADDR` inválida) | 1, `FALLA: el servidor no quedó sano` |
| SIGTERM con contenedores arriba | 1 |
| Imagen inexistente | 1 |
| Argumentos no válidos (los dos scripts) | 2 |

## Prueba nueva

`r14_todo_script_que_invoca_el_workflow_existe`, cambiando el workflow y restaurándolo después:

- Workflow de la rama: pasa.
- Con `scripts/no-existe`: falla y nombra `["no-existe"]`.
- Workflow de main: falla y nombra `["construir-convivencia", "ensayo-convivencia"]`.

## Datos personales y secretos

gitleaks 8.30.1 sobre los 3 commits: `no leaks found`. Revisión a mano del diff: sin dominios
reales, correos ni rutas personales. La clave de ensayo codifica `ensayo.invalid`. Los commits
llevan el autor de git habitual del repositorio.

## Hallazgos

Bloqueantes: ninguno. Importantes: ninguno.

Menores, no bloquean:

1. `docs/despliegue.md:124-126` y `:145-146`: la guía pide migrar a mano antes de cada versión, pero
   no pide respaldar la base antes. Además dice que volver atrás «es poner la etiqueta anterior»,
   sin avisar que las migraciones ya aplicadas no se revierten.
2. `docs/despliegue.md`, «Volver atrás»: sigue describiendo la vuelta al PHP. Es anterior a la rama
   y el implementer lo declaró.
3. `docs/conventions.md`, fila `SENTRY_DSN`: todavía nombra al «refresco», ya retirado.
4. `.github/workflows/harness.yml:13-18`: los comentarios de cabecera hablan de `legacy/` y de
   MariaDB. Es anterior a la rama.

Decisión pendiente del humano: añadir o no un subcomando `tracker-api migrar`.

## Checklist

- [x] C2: ninguna feature `in_progress`; `progress/current.md` es la plantilla
- [x] C3: sin cambios en las capas de `api/src`
- [ ] N/A C4 (R-ids), C5, C6: no hay spec
- [x] C7: el workflow y la guía de despliegue ya no invocan los scripts retirados
- [x] C8: auditoría verde dentro de `./init.sh`, sin secretos, ningún control desactivado
- [ ] N/A C9: no cambia manifiestos ni lockfiles
- [x] C10: `OK formato al día` en `./init.sh`; scripts de shell revisados a ojo (sin shfmt)
- [ ] N/A C11 (interfaz): no toca la interfaz

## No verificado

- El job en GitHub: el aviso visible, la evaluación de `vars` por Actions, la publicación en GHCR
  y la duración frente al límite de 60 minutos (compila la imagen y `sqlx-cli` sin caché).
- La versión de Docker Compose del runner: solo se probó la 5.8.1 local.
- Dokploy, Traefik, DNS y Clerk reales, incluidos los comandos de «Comprobar».

## Output de ./init.sh

Primera corrida: código 101 por el entorno, no por el código. `/tmp` agotó su cuota
(`rustc-LLVM ERROR: IO failure on output stream: Disk quota exceeded`). Segunda corrida completa,
en el mismo worktree, con `CARGO_TARGET_DIR` en otro disco y la base temporal
`tracker-revision-ci`, ya eliminada:

```
cargo test: 90 suites, 1014 passed, 0 failed, 1 ignored
 Test Files  127 passed (127)
      Tests  1301 passed (1301)
OK formato al día
✅ Todo verde. Listo para trabajar.
  Features: 24/24 completadas | 0 pendientes
init exit=0
```
