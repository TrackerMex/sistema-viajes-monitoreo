# Informe corrección — parte 3, diálogo (19)

2026-12-16, según `encargo-correccion-3.md` (hallazgos 1–5 de `cruce-3.md`). Solo `web/` y este informe; sin commits. No existe aún `contrato-listo.md` en este worktree, así que los tipos locales de `enlaces.ts` se quedan como están (ver «Contrato» abajo).

## Cambios

1. **Tuteo:** el aviso del enlace activo dice ahora «Si lo desactivas, dejará de funcionar al instante.» (sin voseo).
2. **Enlace vencido con el diálogo abierto:** con `useAhora()` (el reloj compartido de la web, que avanza cada minuto) el enlace se trata como no vigente al pasar `vence_el`: no se muestra el campo con la URL, no se ofrecen «Copiar enlace» ni «Vista previa» (esta queda deshabilitada), el botón principal pasa a «Crear enlace» y un aviso junto a donde estaba el enlace dice «Este enlace venció. Crea uno nuevo.».
3. **401, decidido:** manda el flujo global. Quité la rama local «Tu sesión venció. Vuelve a entrar.» de `DialogoCompartir.tsx` (nunca se veía: el cliente de sesión intercepta el 401, cierra la sesión y navega a `/entrar` antes de que el diálogo pinte nada) y la salvedad de R16 queda anotada aquí: el «ante 401» de R16 lo cumple el flujo global de la sesión (la pantalla de acceso), no un texto junto al formulario; los demás errores sí van junto a donde ocurrieron. La prueba del 401 usa ahora el cliente real (`crearClienteApi` con `fetch` simulado): afirma que se llama a `alPerderLaSesion` y que el texto local no aparece.
4. **Red caída:** la prueba existente de reintento ahora afirma además que, con el reintento pendiente, el interruptor queda deshabilitado (`data-disabled`) y la vigencia `disabled`, hasta pulsar «Reintentar» (misma clave, afirmado) o «Seguir editando» (ya cubierto: descarta, recarga y desbloquea).
5. **Detalle de monitoreo:** prueba e2e nueva desde `/viajes/101` con rol monitorista: el botón «Compartir seguimiento» es visible en el encabezado, abre el diálogo y el subtítulo es «TN-48291 · Patio Querétaro → Bodega Celaya» (folio y ruta del tramo en curso elegido).

## Pruebas nuevas o cambiadas (nombres exactos)

Rojo primero: tuteo, vencido y el 401-real fallaban antes del cambio (9 verdes de la corrida inicial, 3 rojas nuevas); la aserción de bloqueo en red caída ya pasaba contra la implementación y queda como guarda del requisito.

- `DialogoCompartir.test.tsx::R11: muestra título, subtítulo, enlace con Copiar, tres interruptores, vigencia y acciones` (suma la aserción de tuteo exacto y la ausencia de «desactivás»)
- `DialogoCompartir.test.tsx::correccion-3/R16: un enlace vencido no se ofrece para copiar ni vista previa`
- `DialogoCompartir.test.tsx::correccion-3/R16: un 401 con el cliente real lo atiende el flujo global de sesión, sin aviso local` (sustituye a la del 401 simulado)
- `DialogoCompartir.test.tsx::R16: un fallo de red al crear conserva lo capturado, bloquea los campos y reintenta con la misma clave` (suma las aserciones de bloqueo de interruptor y vigencia)
- `enlace-dialogo.spec.ts::R11/R14: desde el detalle de monitoreo el botón abre el diálogo con el subtítulo del tramo elegido`

## Resultados reales

- `pnpm vitest run src/lib/ui/DialogoCompartir.test.tsx src/lib/ui/Interruptor.test.tsx` (+ `publico`/`s.$token` en la corrida conjunta) → **20 pruebas en los 4 archivos, todas pasan**.
- `E2E_PUERTO=4179 pnpm exec playwright test e2e/enlace-dialogo.spec.ts` → **12/12 pasan** en 1440/1024/768/390 px.
- `pnpm typecheck` → sin errores. `pnpm lint` → sin avisos.
- `bash scripts/format --check` sobre lo tocado → «OK formato al día». `git diff --check` sin errores.

## Contrato

No existe `contrato-listo.md` en este worktree y `tipos.ts` aún no trae los esquemas del enlace, así que los tipos locales de `enlaces.ts` se quedan (no se tocaron `openapi.json` ni `tipos.ts`). Cuando la parte 1 publique el contrato, el cambio es solo ahí y en las lecturas tipadas del gancho.
