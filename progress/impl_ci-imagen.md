# impl: ci-imagen
Fecha: 2026-12-22. Rama `fix/ci-imagen`, desde `1641d9c`. Arreglo del CI, fuera de una feature.

## Qué cambió

- `scripts/construir-imagen` (nuevo): exporta el contexto de Docker con un marcador en `web/` y falla si entra un archivo de entorno (R2). Después construye. Sin `VITE_CLERK_PUBLISHABLE_KEY` usa la clave de ensayo.
- `scripts/ensayo-imagen` (nuevo): contenido de la imagen, PostgreSQL desechable, `arranque.sql`, migraciones, `rol-api.sql`, servidor con `compose.produccion.yml`, salud y web por HTTP, y `scripts/prueba-imagen`.
- `.github/workflows/harness.yml`: usa los dos scripts, sin `submodules`. Publica solo con la variable; si falta, emite `::warning::` y termina en verde.
- `compose.produccion.yml`: recupera la clave `networks:` (ver «Hallazgos»).
- `scripts/prueba-imagen`: comprueba los scripts nuevos, que publicar dependa de la variable y que la red esté bajo `networks:`.
- `api/tests/calidad.rs`: `r14_todo_script_que_invoca_el_workflow_existe`.
- `docs/despliegue.md`, `docs/verification.md`, `docs/conventions.md`, `.env.example`: comandos vigentes, migraciones y retirada de las variables `REFRESCO_*`.

Commits: `3a7dfab` (código) y `9778312` (documentos).

## Hallazgos

1. **`compose.produccion.yml` no era válido desde `b905fc1`.** Aquel commit borró `networks:` y `dokploy-network` quedó como servicio. Compose lo rechazaba: `services.dokploy-network.external false schema`. Ningún despliegue habría arrancado. Corregido.
2. **Nada aplica las migraciones en producción.** Lo hacía `refresco`, ya retirado. El servidor no migra al arrancar y la imagen no trae un comando, aunque `docs/despliegue.md` decía lo contrario. El ensayo usa `sqlx migrate run` con el rol dueño, el camino que declara `db/dev/Dockerfile`, y la guía ahora lo dice. **Decisión pendiente:** añadir o no un subcomando `tracker-api migrar`. Cambia la aplicación, así que no se hizo.

## Evidencia

Prueba nueva en rojo, antes de tocar el workflow:

```
harness.yml invoca scripts que no existen: ["construir-convivencia", "ensayo-convivencia"]
test result: FAILED. 13 passed; 1 failed
```

Después: `test result: ok. 14 passed; 0 failed`.

`bash scripts/construir-imagen` con Docker real (código 0):

```
ok: ningún archivo de entorno entra al contexto (R2)
```

`bash scripts/ensayo-imagen` con esa imagen (código 0; se omiten las líneas de progreso de Compose y las `ok R…` de prueba-imagen):

```
ok: usuario sin privilegios (65532:65532)
ok: solo expone el 8080
ok: menos de 100 MB (66263040 bytes)
ok: sin shell, herramientas, código fuente, archivos de entorno ni marcadores
ok: arranque.sql, 24 migraciones y rol-api.sql
ok: servidor sano, de solo lectura, sin capacidades y con 1 GiB
ok: GET /api/v2/salud: {"estado":"ok","base":"ok"}
ok: GET / sirve la web y su JavaScript (/assets/index-D-Ulaq-g.js)
ok R16 real: leer-libro devuelve las hojas en el contenedor (solo lectura, sin capacidades, 1g)
prueba-imagen: todo bien
ok: ensayo de la imagen completo
```

La primera corrida del ensayo falló por un falso positivo: la imagen distroless trae el directorio vacío `usr/src/`. El patrón ahora exige contenido dentro de `src/`.

Casos que deben fallar, en una copia temporal:

| Caso | Resultado |
|---|---|
| `rol-api.sql` con un error, la base ya arriba | `FALLA: rol-api.sql`, código 1, sin restos |
| SIGTERM con la base arriba | código 1, sin restos |
| `.dockerignore` sin las exclusiones de entorno | `FALLA R2`, código 1, sin construir y con el marcador borrado |
| Workflow que publica sin condición | `FALLA R29: solo publica con VITE_CLERK_PUBLISHABLE_KEY…` |
| `compose.produccion.yml` de main | `FALLA R4: la red dokploy-network es externa` |

Limpieza: no quedan contenedores, redes, volúmenes ni imágenes de estas corridas. Queda la caché de construcción de Docker.

| Otra verificación | Resultado |
|---|---|
| `bash scripts/prueba-imagen` sin imagen | `todo bien`, código 0 |
| `cargo fmt --check` | código 0 |
| `cargo clippy --all-targets -- -D warnings` | sin avisos |
| `bash scripts/format --check` (con el oxfmt del checkout principal) | `OK formato al día`; sin shfmt para los scripts de shell |
| `zizmor 1.33.1 --offline .github/` | `No findings to report. Good job! (1 suppressed)`, igual que en main |

## Sin verificar

- El job en GitHub, incluidos el aviso, la condición `if: vars…` y la publicación en GHCR. Solo se comprobó el texto del workflow.
- `./init.sh` completo y las pruebas que usan la base: los corre el leader o el reviewer.
- Traefik, DNS y Clerk reales.

## Riesgos y pendientes

- El job compila `sqlx-cli` para la base del ensayo, sin caché entre corridas. Su duración en GitHub no se midió; el límite del job sigue en 60 minutos.
- Siguen citando scripts retirados, fuera del despliegue: `docs/verification.md` («Paridad con PHP» y «Regrabar»), `docs/api-legacy.md`, `docs/stack.md` (mediciones históricas), `docs/security.md`, `db/migrations/README.md`, `STATUS.md`, y `docs/conventions.md` y `.env.example` por `scripts/clerk-prueba-real`.
- «Volver atrás» en `docs/despliegue.md` todavía describe la vuelta al PHP durante la convivencia.
