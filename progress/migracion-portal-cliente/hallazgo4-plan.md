# Plan de guardas de base de datos — Hallazgo 4 (`migracion-portal-cliente`)

## 1. Estado actual respecto al Hallazgo 4 de `review_migracion-portal-cliente.md`

- **Lo reportado en el Paso 1 (ya aplicado):** el hallazgo 4 original señalaba que 5 funciones de `0004_auth_roles.sql` (`tracker_usuario_actual`, `tracker_rol_actual`, `tracker_acceso_por_clerk`, `tracker_es_monitoreo`, `tracker_clientes_del_usuario`), 1 de `0005_lectura_viajes.sql` (`tracker_origen_visible`) y 1 de `0010_papelera.sql` (`tracker_huella_papelera`) no terminaban su `search_path` en `pg_temp`, y que `PUBLIC` conservaba `TEMPORARY` sobre la base.
- **Estado en `db/migrations/0015_portal_cliente.sql` (L570–596):** ya quedó corregido con `ALTER FUNCTION ... SET search_path = pg_catalog, public, pg_temp` para esas 7 funciones, `REVOKE TEMPORARY ON DATABASE ... FROM PUBLIC` y verificación para `tracker_app` y `tracker_servicio`. En la segunda revisión figura como **Corregido** y lo cubren `r48_la_api_no_puede_crear_tablas_temporales`, `r48_una_tabla_temporal_no_engana_a_las_guardas` y `r48_toda_funcion_con_permisos_ajenos_busca_al_final_en_pg_temp` en `api/tests/portal_cliente_permisos.rs`.

## 2. Qué guardas faltan al comparar `0015_portal_cliente.sql` con la feature 13 (`0007`–`0011`)

Al contrastar `0015_portal_cliente.sql` con las políticas RLS y funciones de la feature 13 (`0008_estados.sql`, `0009_incidencias.sql`, `0010_papelera.sql`, `0011_solicitudes.sql`), quedan **cuatro brechas** en `db/migrations/0015_portal_cliente.sql` si un cliente con rol `tracker_app` ejecutara SQL directo:

1. **Vínculo incompleto de `despacho` en `evento_portal` (`0015_portal_cliente.sql` L484–487):**
   - `0010_papelera.sql` (L118–119) exige `d.folio = v.folio` al registrar eventos sobre `despacho`.
   - `evento_portal` solo valida `d.cliente_id = v.cliente_id AND d.unidad_id = v.unidad_id AND d.tramo_numero = bitacora_eventos.tramo_numero`, sin comprobar `d.folio = v.folio` ni `d.eliminado_at IS NULL`. Permite asociar en `bitacora_eventos` un despacho de otro viaje (o eliminado) del mismo cliente, unidad y número de tramo.
2. **Eventos de catálogo/ruta pueden ligar `viaje_id`, `folio` y `tramo_numero` (`0015_portal_cliente.sql` L473–476, L488–499):**
   - `0009_incidencias.sql` (L95) exige `viaje_id IS NULL` en `incidencia_seguimiento`, y `0008_estados.sql` (L61) exige `tramo_numero IS NULL` en `reapertura`.
   - En `evento_portal`, las ramas `'unidad'`, `'operador'`, `'contacto'` y `'ruta'` no exigen `viaje_id IS NULL AND folio IS NULL AND tramo_numero IS NULL`, por lo que aceptan un `viaje_id` cualquiera del mismo cliente.
3. **Baja directa de unidades (`0015_portal_cliente.sql` L432, L450–457):**
   - Como documenta `review_migracion-portal-cliente.md` (L477–478), `GRANT UPDATE (..., activo) ON unidades TO tracker_app` sin restricción en `cambio_del_portal` permite `UPDATE unidades SET activo = false` por SQL directo, aunque el portal solo admite reactivar unidades (`unidad_reactivada`) y no darlas de baja.
4. **Folio vacío o duplicado en `tracker_prog_insertar_viaje` y `tracker_prog_actualizar_folio` (`0015_portal_cliente.sql` L141–157, L198–205):**
   - En la feature 13, `tracker_resolver_solicitud` (`0011_solicitudes.sql` L172–175) valida en SQL que el folio no sea vacío (`nullif(btrim(...), '') IS NOT NULL`) y que no exista otro viaje activo del mismo cliente con el mismo folio normalizado (`btrim(v.folio) COLLATE ci_ai`).
   - En `0015_portal_cliente.sql`, `idx_viajes_cliente_folio_normalizado` (L509–510) no es `UNIQUE`, y las dos funciones `tracker_prog_*` dependen solo de la validación en Rust.

## 3. Archivo y texto SQL propuesto

Archivo a modificar (antes de cerrar la rama `feat/migracion-portal-cliente`): `db/migrations/0015_portal_cliente.sql`.

### 3.1 Endurecer `cambio_del_portal` en `unidades` (L450–457)

Exigir `activo = true` en el `WITH CHECK` de `unidades` para impedir bajas por SQL directo manteniendo la reactivación:

```sql
        EXECUTE format('CREATE POLICY cambio_del_portal ON %I FOR UPDATE TO tracker_app
            USING (%s) WITH CHECK (%s)',
            tabla, editor,
            editor || CASE WHEN tabla = 'unidades' THEN propio || ' AND activo' ELSE '' END);
```

### 3.2 Endurecer `evento_portal` en `bitacora_eventos` (L465–502)

Exigir `d.folio = v.folio` y `d.eliminado_at IS NULL` para `'despacho'`, y `viaje_id IS NULL AND folio IS NULL AND tramo_numero IS NULL` para entidades sin viaje (`'unidad'`, `'operador'`, `'contacto'`, `'ruta'`):

```sql
        AND CASE entidad
            WHEN 'viaje' THEN entidad_id = viaje_id AND tramo_numero IS NULL
                AND accion IN ('viaje_creado','viaje_corregido','folio_corregido')
            WHEN 'tramo' THEN accion IN ('tramo_creado','tramo_corregido')
                AND EXISTS (SELECT FROM viaje_tramos t WHERE t.id = bitacora_eventos.entidad_id
                    AND t.viaje_id = bitacora_eventos.viaje_id
                    AND t.tramo_numero = bitacora_eventos.tramo_numero)
            WHEN 'despacho' THEN accion IN ('despacho_creado','despacho_corregido')
                AND EXISTS (SELECT FROM despachos d JOIN viajes v ON v.id = bitacora_eventos.viaje_id
                    WHERE d.id = bitacora_eventos.entidad_id AND d.eliminado_at IS NULL
                      AND d.cliente_id = v.cliente_id AND d.unidad_id = v.unidad_id
                      AND d.folio = v.folio AND d.tramo_numero = bitacora_eventos.tramo_numero)
            WHEN 'unidad' THEN viaje_id IS NULL AND folio IS NULL AND tramo_numero IS NULL
                AND accion IN ('unidad_creada','unidad_reactivada','unidad_cambiada')
                AND EXISTS (SELECT FROM unidades u WHERE u.id = bitacora_eventos.entidad_id
                    AND u.cliente_id = bitacora_eventos.cliente_id)
            WHEN 'operador' THEN viaje_id IS NULL AND folio IS NULL AND tramo_numero IS NULL
                AND accion IN ('operador_creado','operador_cambiado','operador_baja')
                AND EXISTS (SELECT FROM operadores o WHERE o.id = bitacora_eventos.entidad_id
                    AND o.cliente_id = bitacora_eventos.cliente_id)
            WHEN 'contacto' THEN viaje_id IS NULL AND folio IS NULL AND tramo_numero IS NULL
                AND accion IN ('contacto_creado','contacto_cambiado','contacto_baja')
                AND EXISTS (SELECT FROM directorio_monitoreo c WHERE c.id = bitacora_eventos.entidad_id
                    AND c.cliente_id = bitacora_eventos.cliente_id)
            WHEN 'ruta' THEN viaje_id IS NULL AND folio IS NULL AND tramo_numero IS NULL
                AND accion IN ('ruta_agregada','ruta_cambiada','ruta_oculta')
                AND EXISTS (SELECT FROM tramos_catalogo c WHERE c.id = bitacora_eventos.entidad_id
                    AND c.cliente_id = bitacora_eventos.cliente_id)
            ELSE false
        END
```

### 3.3 Validar folio no vacío ni duplicado en `tracker_prog_insertar_viaje` y `tracker_prog_actualizar_folio` (L141–157, L198–205)

En `tracker_prog_insertar_viaje`:

```sql
    IF nullif(btrim(folio_nuevo), '') IS NULL THEN
        RAISE EXCEPTION 'Folio requerido' USING ERRCODE = 'check_violation';
    END IF;
    IF EXISTS (SELECT FROM viajes v WHERE v.cliente_id = cliente
               AND v.eliminado_at IS NULL
               AND btrim(v.folio) COLLATE ci_ai = btrim(folio_nuevo)) THEN
        RAISE EXCEPTION 'Folio duplicado' USING ERRCODE = 'unique_violation';
    END IF;
```

En `tracker_prog_actualizar_folio` (después de `PERFORM tracker_prog_exigir_viaje(viaje);`):

```sql
    IF nullif(btrim(folio_nuevo), '') IS NULL THEN
        RAISE EXCEPTION 'Folio requerido' USING ERRCODE = 'check_violation';
    END IF;
    IF EXISTS (SELECT FROM viajes v JOIN viajes actual ON actual.id = viaje
               WHERE v.cliente_id = actual.cliente_id AND v.id <> viaje
                 AND v.eliminado_at IS NULL
                 AND btrim(v.folio) COLLATE ci_ai = btrim(folio_nuevo)) THEN
        RAISE EXCEPTION 'Folio duplicado' USING ERRCODE = 'unique_violation';
    END IF;
```

## 4. Pruebas que lo demuestran

Agregar en `api/tests/portal_cliente_permisos.rs` (usando el helper existente `como(&pool, Some(EDITOR_BAJIO))` e `intentar(&mut tx, ...)`):

1. **`r48_editor_no_puede_dar_de_baja_una_unidad_por_sql`:**
   - `UPDATE unidades SET activo = false WHERE id = 201` devuelve `Err("42501")`.
   - Verificar que reactivar una unidad inactiva (`UPDATE unidades SET activo = true WHERE id = ...`) sigue devolviendo `Ok(1)`.
2. **`r48_evento_portal_rechaza_despacho_de_otro_folio_y_viaje_en_catalogos`:**
   - `INSERT INTO bitacora_eventos ...` con `entidad = 'despacho'` apuntando a un despacho de la misma unidad/tramo pero distinto folio devuelve `Err("42501")`.
   - `INSERT INTO bitacora_eventos ...` con `entidad = 'unidad'` y `viaje_id = 1000` (no nulo) devuelve `Err("42501")`.
3. **`r48_funciones_prog_rechazan_folio_vacio_o_duplicado`:**
   - `SELECT tracker_prog_insertar_viaje(2, 201, '   ', ...)` y `SELECT tracker_prog_actualizar_folio(1000, '   ')` devuelven `Err("23514")`.
   - `SELECT tracker_prog_insertar_viaje(2, 201, ' f-1 ', ...)` con viaje `F-1` vigente devuelve `Err("23505")`.

## 5. Riesgos

- **`WITH CHECK (... AND activo)` en `unidades`:** impediría actualizar `placas` o `operador_id` de una unidad que ya esté inactiva sin reactivarla a la vez (`activo = true`). Si la API llegara a editar unidades inactivas sin reactivarlas, habría que usar un trigger `BEFORE UPDATE` que solo prohíba la transición `OLD.activo = true AND NEW.activo = false` para `cliente_editor`.
- **Unicidad de folio en `tracker_prog_*`:** el check en SQL asume que el historial importado no contiene dos viajes activos del mismo cliente con el mismo folio normalizado cuando se edita otro viaje distinto; además, sin bloqueo por `(cliente_id, folio)` en la función, dos transacciones concurrentes por SQL directo aún podrían pasar el `EXISTS` si no pasan por los bloqueos de la API.
- **Restauración de respaldos (`TEMPORARY`):** como advierte `db/migrations/README.md` (L494–496), `REVOKE TEMPORARY ON DATABASE ... FROM PUBLIC` es un privilegio de base de datos, no de objeto; al restaurar un volcado en otra base debe volver a ejecutarse.
