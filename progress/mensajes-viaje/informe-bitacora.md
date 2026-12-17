# Informe — Mensajes en la Bitácora general (`mensajes-viaje`, R9)

Sin commits. Trabajado solo en los archivos de Bitácora dentro de `mensajes-23`, sin tocar `ConversacionViaje*`, `DialogoAvisoOperador*`, `Campana*`, `notificaciones*`, `api/` ni `db/`.

## Cambios realizados

1. **`web/src/lib/dominio/bitacora.ts`:**
   - `ETIQUETAS_ACCION`: agregadas `mensaje_enviado: "Mensaje enviado"` y `aviso_operador_whatsapp: "Aviso al operador por WhatsApp"`.
   - `ETIQUETAS_ENTIDAD` + `etiquetaDeEntidad(entidad)`: agregadas `mensaje: "Mensaje"` y `aviso_operador: "Aviso al operador"` (con respaldo `textoLegible` para códigos desconocidos).
   - `ETIQUETAS_ORIGEN`: agregadas `monitoreo: "Monitoreo"`, `cliente: "Cliente"` y `regla: "Aviso de monitoreo"` (tolerando orígenes desconocidos sin fallar).
   - `autorDeEvento(evento)`: devuelve `actor_nombre` si existe, si no `regla_proponente` (sin dejar hueco), y `"Sistema"` si ambos faltan.
   - `CAMPOS_OCULTOS` y `CAMPOS_PRIVADOS_MENSAJE`: ocultan `cuerpo`, `wa_me_url`, `url_whatsapp`, `telefono`, `url`, y para `mensaje_enviado` / `aviso_operador_whatsapp` también `mensaje`, `texto` y `telefonos` aunque llegaran por error en el evento (sin afectar `nota_agregada` ni `unidad_cambiada`).
2. **`web/src/lib/ui/BitacoraGeneral.tsx`:**
   - Usa `autorDeEvento(evento)` en `Avatar` y texto de autor para mostrar la regla cuando no hay persona.
3. **Pruebas (roja primero, con `R9` en el nombre):**
   - `web/src/lib/dominio/bitacora.test.ts::R9: etiqueta mensaje, aviso_operador, mensaje_enviado, aviso_operador_whatsapp, orígenes y códigos desconocidos`
   - `web/src/lib/dominio/bitacora.test.ts::R9: nunca muestra texto del mensaje, teléfono ni URL de WhatsApp aunque lleguen en el evento`
   - `web/src/lib/dominio/bitacora.test.ts::R9: autorDeEvento usa la regla cuando no hay persona`
   - `web/src/routes/_monitoreo/-bitacora.test.tsx::R9: BitacoraGeneral etiqueta mensajes/avisos, usa regla como autor sin persona y oculta datos privados`

## Verificaciones

- `bash scripts/format --check web/src/lib/dominio/bitacora.ts web/src/lib/dominio/bitacora.test.ts web/src/lib/ui/BitacoraGeneral.tsx web/src/routes/_monitoreo/-bitacora.test.tsx`: OK (`4 archivo(s)`, formato al día).
- `pnpm --dir web typecheck`: OK (`tsc --noEmit` sin errores).
- `pnpm --dir web lint`: OK (`oxlint --deny-warnings`: 0 warnings, 0 errors en 309 archivos).
- `pnpm --dir web exec vitest run src/lib/dominio/bitacora.test.ts src/routes/_monitoreo/-bitacora.test.tsx`: **2 archivos, 56 pruebas pasadas** (28 en `bitacora.test.ts` y 28 en `-bitacora.test.tsx`).
