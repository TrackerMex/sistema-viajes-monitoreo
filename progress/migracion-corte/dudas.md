# Dudas y notas previas — migracion-corte (17)

1. **Dependencias que aún no están en `main` (`12`, `14`, `15`, `16`):**
   - La feature 17 se implementa **después de la 16**, cuando `feat/migracion-notificaciones` (12), `feat/migracion-administracion` (14), `feat/migracion-portal-cliente` (15) y `migracion-importar-informes` (16) ya estén en `main`.
   - Si alguna prueba de la parte 2 (por ejemplo el detector de `12` o los subcomandos `clerk invitar|vincular|reconciliar|correo` de `14`) o de la parte 3 (equivalencias de `12`, `14`, `15`, `16`) se arranca antes de que estén en `main`, debe consultar la rama correspondiente con `git show <rama>:<ruta>` o marcar las rutas ausentes como «ausencia registrada» conforme a la enmienda `17-C6` (`design.md` §2).
2. **Proceso de operador tras retirar `refresco` (`R25`, `R30`, `design.md` §5):**
   - En `main`, `compose.produccion.yml:47-62` solo define `CLERK_SECRET_KEY` en el servicio `refresco`. Al retirar `refresco` en cierre positivo, la spec manda definir el lugar donde corren `clerk invitar|vincular|reconciliar|correo` y `accesos` con el rol dueño de la base y `CLERK_SECRET_KEY`, sin que pueda escribir con la capacidad nativa apagada.
   - **Recomendación:** añadir en `compose.produccion.yml` (parte 2) un servicio bajo `profiles: ["operador"]` (ejecución puntual con `docker compose run --rm`, nunca demonio permanente) usando la misma imagen `TRACKER_IMAGEN`, `DATABASE_URL` del dueño y `CLERK_SECRET_KEY`, sujeto al mismo bloqueo de fase.
3. **Dependencia `@sentry/react` (`design.md` §8):**
   - `docs/stack.md:104` fija `@sentry/react` en `11.27.0`, pero `web/package.json` aún no la incluye.
   - **Recomendación:** la parte 4 la instala con `pnpm --dir web add @sentry/react@11.27.0` (exacta, sin `^`) y verifica `scripts/stack-check`.
4. **No hay contradicciones sin resolver en la spec:** las enmiendas técnicas de [enmiendas-17-20.md](../preparacion/enmiendas-17-20.md) (`17-C1` a `17-C6`, lugar del operador de `14`, contraseñas en reversa, ensayo con Clerk real, primera pasada del detector de `12` y migración `0020`) ya están incorporadas en `specs/migracion-corte/{requirements,design,tasks}.md`.

## Decisiones del leader (2026-12-16)

Se siguen las recomendaciones 1 a 3. El servicio de operador va bajo el perfil `operador`, para ejecuciones puntuales. Los comandos `accesos`, `clerk invitar`, `vincular`, `reconciliar` y `correo` ya existen en la 14: esta feature solo define dónde corren.

**Endurecer las funciones de la 0004 (hallazgo O3 de la revisión de la 14).** Las cinco funciones `SECURITY DEFINER` de `db/migrations/0004_auth_roles.sql` fijan `search_path = pg_catalog, public`, sin `pg_temp` al final. Con SQL directo como `tracker_app`, una tabla temporal llamada `accesos_efectivos` engaña a `tracker_rol_actual()`. No se llega por HTTP, porque `tracker_app` no tiene LOGIN y ninguna consulta se arma con texto del usuario. La migración `0020` las redefine con `SET search_path = pg_catalog, public, pg_temp`, con una prueba que cree esa tabla temporal.
- **Enlaces públicos durante la pausa (19).** En solo lectura, desactivar un enlace responde 503, como pide su R4, y los enlaces ya compartidos siguen abriendo. Si hay que cortar uno de urgencia en esa ventana, lo hace quien opera la base: pone `revocado_en` y borra el `token` de la fila activa del viaje en `enlaces`. La 17 escribe y prueba esa instrucción contra las restricciones de la `0016`, y la agrega a su guía del corte.
