// Aislamiento directo (R4: RLS y permisos por rol) y atomicidad (R5: rollback
// completo cuando falla el evento de auditoría) de importaciones e informes.
#![allow(clippy::unwrap_used, clippy::expect_used)]

mod comun;

use axum::body::Body;
use axum::http::{Method, Request, StatusCode, header};
use comun::lectura::{
    ADMIN, Api, BAJIO, EDITOR_BAJIO, LECTOR_BAJIO, LECTOR_NORTE, MONITORISTA, NORTE, escenario,
};
use serde_json::json;
use sqlx::PgPool;
use tower::ServiceExt;

const ADMIN_OTRO: i64 = 9001;

async fn sql(pool: &PgPool, texto: &'static str) {
    sqlx::raw_sql(texto).execute(pool).await.unwrap();
}

async fn como(pool: &PgPool, usuario: i64) -> sqlx::Transaction<'_, sqlx::Postgres> {
    let mut tx = pool.begin().await.unwrap();
    sqlx::query("SET LOCAL ROLE tracker_app")
        .execute(&mut *tx)
        .await
        .unwrap();
    sqlx::query("SELECT set_config('tracker.usuario_id', $1, true)")
        .bind(usuario.to_string())
        .execute(&mut *tx)
        .await
        .unwrap();
    tx
}

async fn enviar_json(
    api: &Api,
    usuario: i64,
    metodo: Method,
    ruta: &str,
    cuerpo: Option<String>,
    cabeceras: &[(&str, &str)],
) -> StatusCode {
    let mut constructor = Request::builder().method(metodo).uri(ruta).header(
        header::AUTHORIZATION,
        format!("Bearer {}", api.token_de(usuario, true)),
    );
    for (nombre, valor) in cabeceras {
        constructor = constructor.header(*nombre, *valor);
    }
    let body = match cuerpo {
        Some(texto) => {
            constructor = constructor.header(header::CONTENT_TYPE, "application/json");
            Body::from(texto)
        }
        None => Body::empty(),
    };
    api.app
        .clone()
        .oneshot(constructor.body(body).unwrap())
        .await
        .unwrap()
        .status()
}

async fn sembrar_informe_nativo(
    pool: &PgPool,
    cliente: i64,
    autor: i64,
    version: &str,
    retirado: bool,
) -> i64 {
    let id: i64 = sqlx::query_scalar(
        "INSERT INTO informes_guardados (cliente_id, created_by_usuario_id, titulo, \
            fecha_despacho, total_despachos, a_tiempo, con_retraso, en_ruta, programados, \
            total_incidencias, datos_informe) \
         VALUES ($1, $2, 'Copia RLS', '2026-12-01', 1, 0, 0, 1, 0, 0, '{}') RETURNING id",
    )
    .bind(cliente)
    .bind(autor)
    .fetch_one(pool)
    .await
    .unwrap();
    sqlx::query(
        "INSERT INTO informes_control (informe_id, nativo, autor_id, autor_nombre, cliente_id, \
            desde, hasta, filtros, unidad_id, economicos, version, cancelados, calculado_en, \
            creado_en, actualizado_en, retirado_en, retirado_por) \
         VALUES ($1, true, $2, 'Autor', $3, '2026-12-01', '2026-12-31', '{}'::jsonb, 201, '{}', \
                 $4, 0, now(), now(), now(), CASE WHEN $5 THEN now() ELSE NULL END, \
                 CASE WHEN $5 THEN $2 ELSE NULL END)",
    )
    .bind(id)
    .bind(autor)
    .bind(cliente)
    .bind(version)
    .bind(retirado)
    .execute(pool)
    .await
    .unwrap();
    sqlx::query(
        "INSERT INTO informes_proyeccion (informe_id, cliente_id, desde, hasta, version, \
            creado_en, total_tramos, a_tiempo, con_retraso, en_ruta, programados, cancelados, \
            total_incidencias, detalle, unidad_id, economicos, retirado_en) \
         VALUES ($1, $2, '2026-12-01', '2026-12-31', $3, now(), 1, 0, 0, 1, 0, 0, 0, \
                 '{\"filas\":[]}'::jsonb, 201, '{}', CASE WHEN $4 THEN now() ELSE NULL END)",
    )
    .bind(id)
    .bind(cliente)
    .bind(version)
    .bind(retirado)
    .execute(pool)
    .await
    .unwrap();
    id
}

async fn sembrar_lote(pool: &PgPool, id: i64, cliente: i64, autor: i64, version: &str) {
    sqlx::query(
        "INSERT INTO import_lotes (id, cliente_id, usuario_id, hoja_nombre, total_filas, \
            filas_validas, filas_error, filas_duplicadas, estado, resumen_json) \
         OVERRIDING SYSTEM VALUE VALUES ($1, $2, $3, 'Hoja1', 1, 0, 1, 0, 'preview', '{}'::jsonb)",
    )
    .bind(id)
    .bind(cliente)
    .bind(autor)
    .execute(pool)
    .await
    .unwrap();
    sqlx::query(
        "INSERT INTO importacion_lotes (lote_id, actor_id, cliente_id, version, \
            huella_archivo, huella_seleccion, huella_resultado, avisos) \
         VALUES ($1, $2, $3, $4, repeat('a', 64), repeat('b', 64), repeat('c', 64), 0)",
    )
    .bind(id)
    .bind(autor)
    .bind(cliente)
    .bind(version)
    .execute(pool)
    .await
    .unwrap();
    sqlx::query(
        "INSERT INTO importacion_diagnosticos (lote_id, orden, hoja, fila, columna, campo, \
            gravedad, codigo, mensaje) \
         VALUES ($1, 1, 'Hoja1', 2, 1, 'folio', 'error', 'obligatorio', 'Falta el folio.')",
    )
    .bind(id)
    .execute(pool)
    .await
    .unwrap();
}

// ── R4: RLS directa como tracker_app, SELECT sin filtro explícito ─────

#[sqlx::test(migrator = "tracker_api::db::MIGRATOR")]
async fn r4_rls_sola_aisla_plantillas_lotes_diagnosticos_e_informes_por_rol_cliente_y_autor(
    pool: PgPool,
) {
    escenario(&pool).await;
    sqlx::query(
        "INSERT INTO usuarios (id, email, password_hash, nombre, role, activo) \
         OVERRIDING SYSTEM VALUE \
         SELECT $1, 'a2@t.mx', password_hash, 'Admin Dos', 'admin', true \
           FROM usuarios WHERE id = 1",
    )
    .bind(ADMIN_OTRO)
    .execute(&pool)
    .await
    .unwrap();
    sqlx::query(
        "INSERT INTO decisiones_rol (usuario_id, rol, rol_legacy_al_decidir, decidido_por) \
         SELECT $1, rol, rol_legacy_al_decidir, decidido_por \
           FROM decisiones_rol WHERE usuario_id = 1 \
         ON CONFLICT DO NOTHING",
    )
    .bind(ADMIN_OTRO)
    .execute(&pool)
    .await
    .unwrap();
    sqlx::query(
        "INSERT INTO vinculos_clerk (usuario_id, clerk_user_id) VALUES ($1, 'user_escenario9001')",
    )
    .bind(ADMIN_OTRO)
    .execute(&pool)
    .await
    .unwrap();
    sqlx::query(
        "INSERT INTO import_plantillas_excel (id, cliente_id, nombre, mapeo_json, \
            encabezados_json, activo, created_by_usuario_id) \
         OVERRIDING SYSTEM VALUE VALUES \
         (9101, $1, 'P Norte', '{}'::jsonb, '[]'::jsonb, true, $2), \
         (9102, $3, 'P Bajío', '{}'::jsonb, '[]'::jsonb, true, $4)",
    )
    .bind(NORTE)
    .bind(ADMIN)
    .bind(BAJIO)
    .bind(ADMIN_OTRO)
    .execute(&pool)
    .await
    .unwrap();

    sembrar_lote(&pool, 9201, BAJIO, ADMIN, "vl1").await;
    sembrar_lote(&pool, 9202, NORTE, ADMIN_OTRO, "vl2").await;

    let inf_admin_bajio = sembrar_informe_nativo(&pool, BAJIO, ADMIN, "va1", false).await;
    let inf_mon_bajio = sembrar_informe_nativo(&pool, BAJIO, MONITORISTA, "vm1", false).await;
    let _inf_retirado = sembrar_informe_nativo(&pool, BAJIO, ADMIN, "vr1", true).await;
    let inf_admin_norte = sembrar_informe_nativo(&pool, NORTE, ADMIN, "vn1", false).await;

    // 1. Admin 1: ve plantillas de todos, SOLO sus lotes/diagnósticos (no de ADMIN_OTRO),
    // informes_guardados no retirados, informes_control todos, y 0 filas en informes_proyeccion.
    {
        let mut tx = como(&pool, ADMIN).await;
        let plantillas: Vec<i64> =
            sqlx::query_scalar("SELECT id FROM import_plantillas_excel ORDER BY id")
                .fetch_all(&mut *tx)
                .await
                .unwrap();
        assert!(plantillas.contains(&9101) && plantillas.contains(&9102));
        let lotes: Vec<i64> = sqlx::query_scalar("SELECT id FROM import_lotes ORDER BY id")
            .fetch_all(&mut *tx)
            .await
            .unwrap();
        assert!(lotes.contains(&9201) && !lotes.contains(&9202));
        let imp_lotes: Vec<i64> =
            sqlx::query_scalar("SELECT lote_id FROM importacion_lotes ORDER BY lote_id")
                .fetch_all(&mut *tx)
                .await
                .unwrap();
        assert_eq!(imp_lotes, [9201]);
        let diags: Vec<i64> =
            sqlx::query_scalar("SELECT lote_id FROM importacion_diagnosticos ORDER BY lote_id")
                .fetch_all(&mut *tx)
                .await
                .unwrap();
        assert_eq!(diags, [9201]);
        let guardados: Vec<i64> =
            sqlx::query_scalar("SELECT id FROM informes_guardados ORDER BY id")
                .fetch_all(&mut *tx)
                .await
                .unwrap();
        assert!(
            guardados.contains(&inf_admin_bajio)
                && guardados.contains(&inf_mon_bajio)
                && guardados.contains(&inf_admin_norte)
                && !guardados.contains(&_inf_retirado)
        );
        let control: Vec<i64> =
            sqlx::query_scalar("SELECT informe_id FROM informes_control ORDER BY informe_id")
                .fetch_all(&mut *tx)
                .await
                .unwrap();
        assert!(
            control.contains(&inf_admin_bajio)
                && control.contains(&inf_mon_bajio)
                && control.contains(&_inf_retirado)
                && control.contains(&inf_admin_norte)
        );
        let proy: i64 = sqlx::query_scalar("SELECT count(*) FROM informes_proyeccion")
            .fetch_one(&mut *tx)
            .await
            .unwrap();
        assert_eq!(proy, 0);
    }

    // 2. Admin 2: solo ve su propio lote y diagnósticos (9202), nunca 9201.
    {
        let mut tx = como(&pool, ADMIN_OTRO).await;
        let imp_lotes: Vec<i64> =
            sqlx::query_scalar("SELECT lote_id FROM importacion_lotes ORDER BY lote_id")
                .fetch_all(&mut *tx)
                .await
                .unwrap();
        assert_eq!(imp_lotes, [9202]);
        let diags: Vec<i64> =
            sqlx::query_scalar("SELECT lote_id FROM importacion_diagnosticos ORDER BY lote_id")
                .fetch_all(&mut *tx)
                .await
                .unwrap();
        assert_eq!(diags, [9202]);
    }

    // 3. Monitorista: 0 plantillas/lotes/diagnósticos/proyección; solo su copia nativa no retirada.
    {
        let mut tx = como(&pool, MONITORISTA).await;
        for tabla in [
            "import_plantillas_excel",
            "import_lotes",
            "importacion_lotes",
            "importacion_diagnosticos",
            "informes_proyeccion",
        ] {
            let n: i64 =
                sqlx::query_scalar(sqlx::AssertSqlSafe(format!("SELECT count(*) FROM {tabla}")))
                    .fetch_one(&mut *tx)
                    .await
                    .unwrap();
            assert_eq!(n, 0, "monitorista vio filas en {tabla}");
        }
        let guardados: Vec<i64> =
            sqlx::query_scalar("SELECT id FROM informes_guardados ORDER BY id")
                .fetch_all(&mut *tx)
                .await
                .unwrap();
        assert_eq!(guardados, [inf_mon_bajio]);
        let control: Vec<i64> =
            sqlx::query_scalar("SELECT informe_id FROM informes_control ORDER BY informe_id")
                .fetch_all(&mut *tx)
                .await
                .unwrap();
        assert_eq!(control, [inf_mon_bajio]);
    }

    // 4. cliente_editor (Bajío) y cliente_lector (Bajío / Norte):
    // 0 en tablas internas; en informes_proyeccion solo copias no retiradas de sus clientes.
    for (usuario, esperados) in [
        (EDITOR_BAJIO, vec![inf_admin_bajio, inf_mon_bajio]),
        (LECTOR_BAJIO, vec![inf_admin_bajio, inf_mon_bajio]),
        (LECTOR_NORTE, vec![inf_admin_norte]),
    ] {
        let mut tx = como(&pool, usuario).await;
        for tabla in [
            "import_plantillas_excel",
            "import_lotes",
            "importacion_lotes",
            "importacion_diagnosticos",
            "informes_guardados",
            "informes_control",
        ] {
            let n: i64 =
                sqlx::query_scalar(sqlx::AssertSqlSafe(format!("SELECT count(*) FROM {tabla}")))
                    .fetch_one(&mut *tx)
                    .await
                    .unwrap();
            assert_eq!(n, 0, "usuario {usuario} vio filas en {tabla}");
        }
        let proy: Vec<i64> =
            sqlx::query_scalar("SELECT informe_id FROM informes_proyeccion ORDER BY informe_id")
                .fetch_all(&mut *tx)
                .await
                .unwrap();
        assert_eq!(proy, esperados, "proyección para usuario {usuario}");
    }
}

// ── R4: escrituras directas prohibidas como tracker_app ───────────────

#[sqlx::test(migrator = "tracker_api::db::MIGRATOR")]
async fn r4_escrituras_directas_prohibidas_para_tracker_app(pool: PgPool) {
    escenario(&pool).await;
    sql(&pool, "SELECT tracker_cambiar_fase(true, 'prueba')").await;
    sqlx::query(
        "INSERT INTO import_plantillas_excel (id, cliente_id, nombre, mapeo_json, \
            encabezados_json, activo, created_by_usuario_id) \
         OVERRIDING SYSTEM VALUE VALUES (9101, $1, 'Base', '{}'::jsonb, '[]'::jsonb, true, $2)",
    )
    .bind(BAJIO)
    .bind(ADMIN)
    .execute(&pool)
    .await
    .unwrap();
    sembrar_lote(&pool, 9201, BAJIO, ADMIN, "vl1").await;
    let inf = sembrar_informe_nativo(&pool, BAJIO, ADMIN, "va1", false).await;

    // Sin DELETE en ninguna tabla de importaciones o informes, ni INSERT/UPDATE en tablas de servicio.
    for sentencia in [
        "DELETE FROM import_plantillas_excel WHERE id = 9101".to_owned(),
        "DELETE FROM import_lotes WHERE id = 9201".to_owned(),
        "DELETE FROM importacion_lotes WHERE lote_id = 9201".to_owned(),
        "DELETE FROM importacion_diagnosticos WHERE lote_id = 9201".to_owned(),
        format!("DELETE FROM informes_guardados WHERE id = {inf}"),
        format!("DELETE FROM informes_control WHERE informe_id = {inf}"),
        format!("DELETE FROM informes_proyeccion WHERE informe_id = {inf}"),
        "INSERT INTO importacion_lotes (lote_id, actor_id, cliente_id, version, \
            huella_archivo, huella_seleccion, huella_resultado) \
         VALUES (9999, 1, 2, 'vx', repeat('a',64), repeat('b',64), repeat('c',64))"
            .to_owned(),
        "INSERT INTO importacion_diagnosticos (lote_id, orden, hoja, fila, gravedad, codigo, \
            mensaje) VALUES (9201, 2, 'H', 2, 'error', 'x', 'x')"
            .to_owned(),
        format!("UPDATE informes_control SET retirado_en = now() WHERE informe_id = {inf}"),
        format!("UPDATE informes_proyeccion SET retirado_en = now() WHERE informe_id = {inf}"),
    ] {
        let mut tx = como(&pool, ADMIN).await;
        let res = sqlx::query(sqlx::AssertSqlSafe(sentencia.clone()))
            .execute(&mut *tx)
            .await;
        assert!(res.is_err(), "admin no debe poder ejecutar: {sentencia}");
    }

    // Monitorista, editor y lector no pueden insertar ni actualizar plantillas.
    for rol in [MONITORISTA, EDITOR_BAJIO, LECTOR_BAJIO] {
        let mut tx = como(&pool, rol).await;
        let ins = sqlx::query(
            "INSERT INTO import_plantillas_excel (cliente_id, nombre, mapeo_json, \
                encabezados_json, created_by_usuario_id) \
             VALUES ($1, 'Intrusa', '{}'::jsonb, '[]'::jsonb, $2)",
        )
        .bind(BAJIO)
        .bind(rol)
        .execute(&mut *tx)
        .await;
        assert!(ins.is_err(), "rol {rol} insertó plantilla");

        let upd = sqlx::query("UPDATE import_plantillas_excel SET activo = false WHERE id = 9101")
            .execute(&mut *tx)
            .await;
        assert!(
            upd.is_err() || upd.unwrap().rows_affected() == 0,
            "rol {rol} actualizó plantilla"
        );
    }

    // Con solo lectura (capacidad_escritura = false), ni el admin puede escribir plantillas.
    sql(&pool, "SELECT tracker_cambiar_fase(false, 'prueba')").await;
    {
        let mut tx = como(&pool, ADMIN).await;
        let ins = sqlx::query(
            "INSERT INTO import_plantillas_excel (cliente_id, nombre, mapeo_json, \
                encabezados_json, created_by_usuario_id) \
             VALUES ($1, 'En solo lectura', '{}'::jsonb, '[]'::jsonb, $2)",
        )
        .bind(BAJIO)
        .bind(ADMIN)
        .execute(&mut *tx)
        .await;
        assert!(ins.is_err(), "admin escribió plantilla en solo lectura");
    }
}

// ── R5: rollback completo al fallar el evento de auditoría ────────────

async fn instalar_fallo_auditoria(pool: &PgPool) {
    sql(
        pool,
        "CREATE OR REPLACE FUNCTION prueba_fallo_auditoria() RETURNS trigger \
         LANGUAGE plpgsql AS $$ \
         BEGIN RAISE EXCEPTION 'fallo_auditoria_prueba'; END $$; \
         CREATE TRIGGER trg_prueba_fallo_auditoria \
         BEFORE INSERT ON bitacora_eventos \
         FOR EACH ROW EXECUTE FUNCTION prueba_fallo_auditoria();",
    )
    .await;
}

#[sqlx::test(migrator = "tracker_api::db::MIGRATOR")]
async fn r5_rollback_si_falla_auditoria_en_plantilla_informe_retiro_y_recibo(pool: PgPool) {
    escenario(&pool).await;
    sql(&pool, "SELECT tracker_cambiar_fase(true, 'prueba')").await;
    let copia_existente = sembrar_informe_nativo(&pool, BAJIO, ADMIN, "vexist", false).await;

    // Sembrar un lote listo para aplicar (estado 'preview') + capacidad encendida.
    sqlx::query(
        "INSERT INTO unidades (id, cliente_id, economico, activo) \
         OVERRIDING SYSTEM VALUE VALUES (9301, $1, 'ECO-RLS', true)",
    )
    .bind(BAJIO)
    .execute(&pool)
    .await
    .unwrap();
    sembrar_lote(&pool, 9302, BAJIO, ADMIN, "vrecibo").await;

    instalar_fallo_auditoria(&pool).await;
    let api = Api::nueva(pool.clone()).await;

    // 1. Plantilla: si falla auditoría, no queda la plantilla.
    let estado_p = enviar_json(
        &api,
        ADMIN,
        Method::PUT,
        "/api/v2/importaciones/plantillas",
        Some(
            json!({
                "cliente_id": BAJIO,
                "nombre": "Plantilla abortada",
                "encabezados": [
                    "Folio", "Unidad", "Operador", "Fecha", "Origen", "Destino",
                    "Salida", "Cita", "SalidaC", "Descarga"
                ],
                "mapeo": {
                    "folio": "Folio",
                    "unidad": "Unidad",
                    "operador": "Operador",
                    "fecha": "Fecha",
                    "origen": "Origen",
                    "destino": "Destino",
                    "salida_patio": "Salida",
                    "cita_carga": "Cita",
                    "salida_carga": "SalidaC",
                    "descarga_programada": "Descarga",
                },
            })
            .to_string(),
        ),
        &[("Idempotency-Key", "00000000-0000-4000-8000-000000000001")],
    )
    .await;
    assert_eq!(estado_p, StatusCode::INTERNAL_SERVER_ERROR);
    let n_plantillas: i64 = sqlx::query_scalar(
        "SELECT count(*) FROM import_plantillas_excel WHERE nombre = 'Plantilla abortada'",
    )
    .fetch_one(&pool)
    .await
    .unwrap();
    assert_eq!(n_plantillas, 0);

    // 2. Copia del informe: si falla auditoría, no queda en guardados, control ni proyección.
    let pet_consulta = Request::builder()
        .method(Method::GET)
        .uri(format!(
            "/api/v2/viajes?vista_informe=ejecutivo&desde=2026-12-02&hasta=2026-12-30&clientes={BAJIO}"
        ))
        .header(
            header::AUTHORIZATION,
            format!("Bearer {}", api.token_de(ADMIN, true)),
        )
        .body(Body::empty())
        .unwrap();
    let resp_consulta = api.app.clone().oneshot(pet_consulta).await.unwrap();
    assert_eq!(resp_consulta.status(), StatusCode::OK);
    let bytes_c = axum::body::to_bytes(resp_consulta.into_body(), usize::MAX)
        .await
        .unwrap();
    let json_c: serde_json::Value = serde_json::from_slice(&bytes_c).unwrap();
    let version_consulta = json_c["informe"]["version_consulta"]
        .as_str()
        .unwrap()
        .to_owned();

    let estado_g = enviar_json(
        &api,
        ADMIN,
        Method::POST,
        "/api/v2/informes",
        Some(
            json!({
                "cliente_id": BAJIO,
                "desde": "2026-12-02",
                "hasta": "2026-12-30",
                "titulo": "Informe abortado",
                "version_consulta": version_consulta,
            })
            .to_string(),
        ),
        &[("Idempotency-Key", "00000000-0000-4000-8000-000000000002")],
    )
    .await;
    assert_eq!(estado_g, StatusCode::INTERNAL_SERVER_ERROR);
    let n_copias: i64 = sqlx::query_scalar(
        "SELECT count(*) FROM informes_guardados WHERE titulo = 'Informe abortado'",
    )
    .fetch_one(&pool)
    .await
    .unwrap();
    assert_eq!(n_copias, 0);
    let n_ctrl: i64 = sqlx::query_scalar("SELECT count(*) FROM informes_control")
        .fetch_one(&pool)
        .await
        .unwrap();
    assert_eq!(n_ctrl, 1);
    let n_proy: i64 = sqlx::query_scalar("SELECT count(*) FROM informes_proyeccion")
        .fetch_one(&pool)
        .await
        .unwrap();
    assert_eq!(n_proy, 1);

    // 3. Retiro del informe: si falla auditoría, no queda retirado en control ni en proyección.
    let estado_r = enviar_json(
        &api,
        ADMIN,
        Method::DELETE,
        &format!("/api/v2/informes/{copia_existente}"),
        None,
        &[
            ("Idempotency-Key", "00000000-0000-4000-8000-000000000003"),
            ("If-Match", "\"vexist\""),
        ],
    )
    .await;
    assert_eq!(estado_r, StatusCode::INTERNAL_SERVER_ERROR);
    let retirado_ctrl: bool = sqlx::query_scalar(
        "SELECT retirado_en IS NOT NULL FROM informes_control WHERE informe_id = $1",
    )
    .bind(copia_existente)
    .fetch_one(&pool)
    .await
    .unwrap();
    assert!(!retirado_ctrl);
    let retirado_proy: bool = sqlx::query_scalar(
        "SELECT retirado_en IS NOT NULL FROM informes_proyeccion WHERE informe_id = $1",
    )
    .bind(copia_existente)
    .fetch_one(&pool)
    .await
    .unwrap();
    assert!(!retirado_proy);

    // 4. Recibo (aplicar lote): si falla auditoría, no queda viaje ni estado 'importado'.
    let viajes_antes: i64 = sqlx::query_scalar("SELECT count(*) FROM viajes")
        .fetch_one(&pool)
        .await
        .unwrap();
    let revision = tracker_api::domain::importaciones::revision::Revision {
        filas: vec![],
        unidades: vec![],
        viajes: vec![],
    };
    let actor = tracker_api::domain::roles::Usuario {
        id: ADMIN,
        rol: tracker_api::domain::roles::Rol::Admin,
        clientes: vec![],
    };
    let mut tx = tracker_api::db::sesion::transaccion_de_usuario(&pool, &actor)
        .await
        .unwrap();
    let res_recibo =
        tracker_api::casos::importaciones::aplicar::aplicar(&mut tx, &actor, 9302, &revision).await;
    assert!(
        res_recibo.is_err(),
        "aplicar debe fallar si falla bitacora_eventos"
    );
    drop(tx);
    let estado_lote: String = sqlx::query_scalar("SELECT estado FROM import_lotes WHERE id = 9302")
        .fetch_one(&pool)
        .await
        .unwrap();
    assert_eq!(estado_lote, "preview");
    let viajes_despues: i64 = sqlx::query_scalar("SELECT count(*) FROM viajes")
        .fetch_one(&pool)
        .await
        .unwrap();
    assert_eq!(viajes_antes, viajes_despues);
}
