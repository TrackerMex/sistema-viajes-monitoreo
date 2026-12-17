//! migracion-lectura-viajes, R24: la migración `0005_lectura_viajes.sql`
//! deja un índice en toda clave foránea (su primera columna es la de la
//! clave), con el nombre de producción en las 4 de `0003` que faltaban, y
//! quita `idx_viaje_tramos_viaje_numero`, que repite a `uq_viaje_tramo`.

#![allow(clippy::expect_used, clippy::unwrap_used)]

use sqlx::PgPool;

/// Índices de las claves foráneas de `0003` que producción ya tenía, con su
/// tabla y su primera columna.
const INDICES_DE_PRODUCCION: &[(&str, &str, &str)] = &[
    ("idx_despachos_created_by", "despachos", "created_by"),
    (
        "idx_origen_destino_cliente",
        "despacho_origen_destino",
        "cliente_id",
    ),
    ("fk_viajes_created_by", "viajes", "created_by_usuario_id"),
    ("idx_informes_cliente", "informes_guardados", "cliente_id"),
];

/// Claves foráneas cuya primera columna no es la primera de ningún índice
/// válido de su tabla: `tabla.restricción (columna)`.
async fn foraneas_sin_indice(pool: &PgPool) -> Vec<String> {
    sqlx::query_scalar(
        "SELECT format('%s.%s (%s)', c.conrelid::regclass, c.conname, a.attname) \
           FROM pg_constraint c \
           JOIN pg_attribute a ON a.attrelid = c.conrelid AND a.attnum = c.conkey[1] \
          WHERE c.contype = 'f' \
            AND c.connamespace = 'public'::regnamespace \
            AND NOT EXISTS ( \
                SELECT 1 FROM pg_index i \
                 WHERE i.indrelid = c.conrelid \
                   AND i.indisvalid \
                   AND i.indkey[0] = c.conkey[1]) \
          ORDER BY 1",
    )
    .fetch_all(pool)
    .await
    .unwrap()
}

#[sqlx::test(migrator = "tracker_api::db::MIGRATOR")]
async fn r24_toda_clave_foranea_tiene_un_indice_que_empieza_por_su_columna(pool: PgPool) {
    let faltan = foraneas_sin_indice(&pool).await;
    assert!(
        faltan.is_empty(),
        "claves foráneas sin índice que empiece por su columna: {faltan:?}"
    );
}

#[sqlx::test(migrator = "tracker_api::db::MIGRATOR")]
async fn r24_las_4_de_0003_llevan_el_nombre_de_produccion(pool: PgPool) {
    for (nombre, tabla, columna) in INDICES_DE_PRODUCCION {
        let primera: Option<String> = sqlx::query_scalar(
            "SELECT a.attname::text FROM pg_index i \
               JOIN pg_class ic ON ic.oid = i.indexrelid \
               JOIN pg_attribute a ON a.attrelid = i.indrelid AND a.attnum = i.indkey[0] \
              WHERE ic.relname = $1 AND i.indrelid = format('public.%I', $2::text)::regclass",
        )
        .bind(nombre)
        .bind(tabla)
        .fetch_optional(&pool)
        .await
        .unwrap();
        assert_eq!(primera.as_deref(), Some(*columna), "{nombre} en {tabla}");
    }
}

#[sqlx::test(migrator = "tracker_api::db::MIGRATOR")]
async fn r24_no_queda_el_indice_que_repite_a_uq_viaje_tramo(pool: PgPool) {
    let repetido: bool = sqlx::query_scalar(
        "SELECT EXISTS (SELECT 1 FROM pg_class WHERE relname = 'idx_viaje_tramos_viaje_numero')",
    )
    .fetch_one(&pool)
    .await
    .unwrap();
    assert!(!repetido, "idx_viaje_tramos_viaje_numero sigue en la base");
    let unica: bool = sqlx::query_scalar(
        "SELECT EXISTS (SELECT 1 FROM pg_constraint WHERE conname = 'uq_viaje_tramo')",
    )
    .fetch_one(&pool)
    .await
    .unwrap();
    assert!(unica, "uq_viaje_tramo debe seguir");
}

#[sqlx::test(migrator = "tracker_api::db::MIGRATOR")]
async fn r24_r25_el_intervalo_del_dia_usa_el_fin_de_viajes_vigentes(pool: PgPool) {
    let definicion: String = sqlx::query_scalar(
        "SELECT indexdef FROM pg_indexes WHERE schemaname = 'public' AND tablename = 'viajes'
         AND indexname = 'idx_viajes_fin'",
    )
    .fetch_one(&pool)
    .await
    .unwrap();
    assert!(
        definicion.contains("(fecha_fin) WHERE (eliminado_at IS NULL)"),
        "{definicion}"
    );
}

/// R19 de migracion-portal-cliente: buscar el folio de un cliente sin
/// distinguir mayúsculas, acentos ni espacios a los lados no recorre todos
/// sus viajes.
#[sqlx::test(migrator = "tracker_api::db::MIGRATOR")]
async fn r19_el_folio_normalizado_se_busca_por_su_indice(pool: PgPool) {
    sqlx::raw_sql(
        "INSERT INTO clientes (id, nombre, slug) VALUES (1, 'Norte', 'norte');
         INSERT INTO unidades (id, cliente_id, economico) VALUES (1, 1, 'U-1');
         INSERT INTO viajes (cliente_id, unidad_id, folio, fecha_inicio)
         SELECT 1, 1, 'F-' || n, '2026-12-16' FROM generate_series(1, 3000) n;
         ANALYZE viajes;",
    )
    .execute(&pool)
    .await
    .unwrap();
    // La misma condición que `db::viajes_del_portal::folio_en_uso`.
    let plan: Vec<String> = sqlx::query_scalar(
        "EXPLAIN SELECT FROM viajes v WHERE v.cliente_id = 1 AND v.eliminado_at IS NULL \
           AND btrim(v.folio) COLLATE ci_ai = btrim(' f-77 ')",
    )
    .fetch_all(&pool)
    .await
    .unwrap();
    let plan = plan.join("\n");
    assert!(
        plan.contains("idx_viajes_cliente_folio_normalizado"),
        "{plan}"
    );
}

/// R23 de migracion-importar-informes: la página de informes sale ya ordenada,
/// del más reciente al más antiguo, sin leer todas las copias.
#[sqlx::test(migrator = "tracker_api::db::MIGRATOR")]
async fn r23_la_lista_de_informes_sale_de_su_indice(pool: PgPool) {
    let definicion: String = sqlx::query_scalar(
        "SELECT pg_get_indexdef('public.idx_informes_guardados_creacion'::regclass)",
    )
    .fetch_one(&pool)
    .await
    .unwrap();
    assert!(
        definicion
            .contains("ON public.informes_guardados USING btree (fecha_creacion DESC, id DESC)"),
        "{definicion}"
    );
    sqlx::raw_sql(
        "INSERT INTO clientes (id, nombre, slug) VALUES (1, 'Norte', 'norte');
         INSERT INTO informes_guardados (cliente_id, titulo, fecha_despacho, fecha_creacion)
           SELECT 1, 'Informe', '2026-12-01', now() - n * interval '1 hour' FROM generate_series(1, 5000) n;
         ANALYZE informes_guardados",
    )
    .execute(&pool)
    .await
    .unwrap();
    let plan: Vec<String> = sqlx::query_scalar(
        "EXPLAIN SELECT id FROM informes_guardados \
         ORDER BY fecha_creacion DESC, id DESC LIMIT 25",
    )
    .fetch_all(&pool)
    .await
    .unwrap();
    let plan = plan.join("\n");
    assert!(plan.contains("idx_informes_guardados_creacion"), "{plan}");
    assert!(!plan.contains("Sort"), "{plan}");
}
