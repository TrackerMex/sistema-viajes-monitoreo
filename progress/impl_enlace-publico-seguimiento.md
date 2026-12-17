# Enlace público de seguimiento

16 de diciembre de 2026 · `feat/enlace-publico-seguimiento` · código en `8984994`

Una persona con permiso crea desde un viaje un enlace que lo abre sin cuenta, elige qué se ve y por cuánto tiempo, y lo puede apagar. Los 19 requisitos tienen prueba y commit en `specs/enlace-publico-seguimiento/traceability.md`. La segunda frase de R10 (mapa y ETA) espera a `mapa-en-vivo` (20).

## Qué hizo cada parte

| Parte | Requisitos | Entrega | Commits |
|---|---|---|---|
| 1. Enlace con sesión | R1–R6, R19 | `0016_enlaces.sql` (tabla, RLS, eventos y la función que lee el enlace público), las cuatro rutas con sesión, la papelera que apaga el enlace y el contrato | `b8d1f0c`, `7186929`, `590b710` |
| 2. Vista pública en la API | R7–R9 | `GET /api/v2/s/{token}` y el límite por IP (`api/src/limite.rs`) | `5d9dafb`, `9ee4b82` |
| 3. Diálogo | R11–R16 | `DialogoCompartir`, `Interruptor` y el botón en el detalle del viaje y en Mis viajes | `7ca7aad`, `7c82466` |
| 4. Vista pública en la web | R7, R10, R15–R18 | `/s/<token>`, que abre sin cargar Clerk | `7ca7aad`, `9eea9e8` |
| Pruebas que faltaban | R12–R15, R17, R18 | Medidas de accesibilidad en el navegador y una corrección: el botón salía a un editor en viajes de otro cliente | `e8c231d` |
| Cierre | R7, R9, R10, R13–R15 | `regreso_origen_real` en la vista pública, `API_PROXIES_DE_CONFIANZA` en el despliegue y lo que encontró la corrida completa | `772bc8b`, `87d0e7f`, `eaa50c6` |

El detalle está en `progress/enlace-publico-seguimiento/`: un informe por parte, sus correcciones y las revisiones cruzadas (`cruce-1.md` a `cruce-4.md`).

## Decisiones

**Token**

- Son 32 bytes al azar del sistema. La base lo busca por su huella sha256, que ningún rol de la API puede leer. El texto vive en su columna mientras el enlace está activo, para poder volver a mostrarlo, y se borra al revocar.
- No aparece en eventos, recibos, trazas ni errores. El recibo de idempotencia guarda solo el id del enlace; un reintento lo relee y responde 409 si ya no está activo.
- La función pública recorta en la base: sin permiso, ni el operador ni los horarios salen de PostgreSQL.

**Reglas**

- La vigencia cuenta desde la creación, también al cambiarla. Si el plazo pedido ya pasó, 400 sin cambios (enmienda de R5).
- El alta usa el mismo bloqueo por viaje que la papelera, para que no quede un enlace vivo en un viaje eliminado. Restaurar el viaje no revive el enlace.
- El enlace no abre si el cliente o la unidad están inactivos. Un viaje cancelado sí abre y se ve cancelado.
- `PATCH` manda solo lo que la persona cambió, para que guardar un permiso no toque la vigencia.

**Límite por IP**

- 120 peticiones por minuto; las IPv6 cuentan por su red /64. La tabla guarda hasta 10 000 direcciones y nunca saca a una bloqueada para hacer lugar.
- `X-Forwarded-For` solo cuenta si la conexión viene de una red de `API_PROXIES_DE_CONFIANZA`.

**Web**

- `/s/<token>` se monta sin Clerk: si Clerk falla, el enlace abre igual. Pide una sola ruta de la API.
- Un 401 en el diálogo lo atiende el flujo global de sesión, no un texto junto al formulario.

## Variable nueva

`API_PROXIES_DE_CONFIANZA` es la única. Está en `docs/conventions.md`, `.env.example`, `docs/security.md` y `docs/despliegue.md`.

`compose.produccion.yml` no se la pasaba al servidor, así que definirla en Dokploy no habría tenido efecto. Corregido en `87d0e7f`, con una comprobación en `scripts/prueba-imagen` que antes fallaba.

`docs/despliegue.md`, «El enlace público detrás de Traefik», explica de dónde sale el valor y por qué el proxy no debe registrar accesos de `/s/` ni de `/api/v2/s/`: el token va en la ruta. No está probado contra un Traefik real.

## Comandos y resultados

Sobre `eaa50c6`, con `DATABASE_URL` en 5437 y `CARGO_BUILD_JOBS=4`:

| Comando | Resultado |
|---|---|
| `./init.sh` | sale en 0: build, pruebas, lint, formato, tipos y auditoría |
| · `cargo test` | 636 pasan, 0 fallan, 6 ignoradas (4 graban contra el PHP en Docker, 1 usa el Clerk de desarrollo y 1 pide el build de Vite) |
| · Vitest | 690 pasan en 82 archivos |
| `E2E_PUERTO=4180 pnpm --dir web test:e2e` | 330 pasan, 2 omitidas (capturas que solo salen a 1440 y 390 px) |
| `bash scripts/prueba-imagen` | todo bien |

La primera corrida completa, sobre `87d0e7f`, falló. Ninguna parte lo había visto porque cada una corrió solo sus pruebas. Se corrigió en `eaa50c6`:

- **`Interruptor`** usaba el radio y la sombra de Tailwind en vez de los tokens. Además, apagado no se veía: círculo blanco sobre fondo blanco. Ahora el círculo apagado va en `borde-control`, y una prueba nueva mide al menos 3:1 contra su fondo.
- **`detalle-viaje.spec.ts`**, de la 9, prohibía el botón «Compartir seguimiento» que R14 pone en esa pantalla. **Es una prueba ya aprobada que cambió:** ahora exige que el botón se vea; el resto de su lista sigue igual.
- **La prueba del foco (R15)** a veces medía el botón «Cerrar» en vez del interruptor (11 de 32 repeticiones). Ahora espera al interruptor y pasó 40 de 40.

Las pruebas nuevas de `772bc8b` y `eaa50c6` y la comprobación de `87d0e7f` se vieron fallar antes del cambio. Las roturas a propósito de las demás partes están en sus informes.

## Abierto

Hallazgos de `cruce-1.md`, todos de gravedad baja. H1 y H2 los resolvió la enmienda de R5; estos siguen sin corregir:

- **H3.** `DELETE` sobre un enlace ya vencido responde 404, como pide R4, y no borra su token. Ese token ya no abre nada, pero sigue en la base hasta que otro lo reemplace o el viaje vaya a la papelera.
- **H4.** La restricción de los eventos acota las claves y no el tipo de los valores. Solo se aprovecha con acceso SQL como `tracker_app`.
- **H5.** Con la unidad inactiva, un editor del mismo cliente puede leer el token por SQL directo, aunque la API le responda 404.
- **H6 (informativo).** Un reintento devuelve los permisos actuales del enlace, no los del primer envío.

Para decidir o tener presente:

- Con la escritura apagada, desactivar un enlace da 503, como pide R4. Durante la pausa del corte no se puede apagar uno desde la aplicación.
- Al unir otra rama que agregue una política de `INSERT` en `bitacora_eventos`, `auth_rls.rs` espera cinco y habrá que ajustar el número.
- `5d9dafb` y `9ee4b82` llevan otro `Co-Authored-By`, no el que pide el encargo.
- `./init.sh` avisa que el grafo del código quedó atrás; se actualiza en el cierre con `scripts/project-maps`.
- `main` no se integró, por indicación.

## Correcciones tras la revisión independiente

La primera revisión pidió dos cambios y anotó otros quince. Se corrigieron en `c2ce595` (API), `4624cb4` (diálogo), `01cf5cc` (vista) y `8984994` (remate):

- **El token ya no viaja en el `Referer`.** La capa global pisaba el `no-referrer` de la ruta pública, y el HTML de `/s/*` no lo llevaba. Ahora va en las dos desde la primera respuesta, con prueba sobre el servidor completo.
- **Un token que no es texto válido** da el mismo 404 y cuenta para el límite.
- **Un enlace que otra persona desactivó** deja de ofrecerse y lo dice con su propio mensaje.
- **Dos Enter seguidos** ya no desactivan el enlace: el foco va a «Cancelar».
- **En celular** se lee programado, real y diferencia sin desplazar.
- **El tramo en curso** lo calcula el servidor y viene en la respuesta, junto con el permiso del mapa.
- **Sin «Sin GPS»** en la vista pública: un viaje en curso dice «En curso».

Límite aceptado (R4): con la unidad o el cliente inactivos el enlace no abre y tampoco se puede desactivar.
