//! Comportamiento de las funciones de `0021_mapa_en_vivo.sql`
//! (mapa-en-vivo, R1–R4 y R12): ingesta idempotente y validada, purga por
//! retención, lugares/tramo/ventana del viaje y el mapa del enlace público.
//! `mapa_ingesta.rs` cubre el esquema y los permisos; aquí va lo que las
//! funciones hacen con los datos.

#![allow(clippy::unwrap_used)]

mod comun;

use sqlx::{AssertSqlSafe, PgPool};
use tracker_api::db::sesion::transaccion_de_usuario;
use tracker_api::domain::roles::{Rol, Usuario};

const CLI_A: i64 = 901;
const MON: i64 = 991;
const LECTOR_A: i64 = 994;

const V_EN_CURSO: i64 = 921; // cliente A, en curso, tramos 1..3
const V_OTRO: i64 = 922; // cliente B, en curso
const V_COMPLETADO: i64 = 923; // cliente A, completado
const V_SOLO_CANCELADO: i64 = 924; // cliente A, en curso, único tramo cancelado
const V_SIN_REAL: i64 = 925; // cliente A, en curso sin reales
const V_VENCIDO: i64 = 926; // cliente A, en curso (enlace vencido)
const V_REVOCADO: i64 = 927; // cliente A, en curso (enlace revocado)

const T1: i64 = 931; // completado con reales
const T2: i64 = 932; // en curso con salida real
const T_OTRO: i64 = 934; // del otro cliente
const T_COMPLETADO: i64 = 935;
const T_PENDIENTE: i64 = 938; // viaje 925: pendiente sin reales

async fn sembrar(pool: &PgPool) {
    sqlx::raw_sql(
        "INSERT INTO clientes (id, nombre, slug, activo) OVERRIDING SYSTEM VALUE VALUES \
           (901,'Cliente Rev A','rev a',true),(902,'Cliente Rev B','rev b',true),\
           (903,'Cliente Rev Inactivo','rev inactivo',false); \
         INSERT INTO usuarios (id, email, password_hash, nombre, role, activo, origen) \
           OVERRIDING SYSTEM VALUE VALUES \
           (991,'mon@rev.local','x','Mon Rev','lector',true,'legacy'),\
           (994,'lec@rev.local','x','Lec Rev','lector',true,'legacy'); \
         INSERT INTO decisiones_rol (usuario_id, rol, rol_legacy_al_decidir, decidido_por) \
           VALUES (991,'monitorista','lector','rev'); \
         INSERT INTO usuario_clientes (usuario_id, cliente_id) VALUES (994,901); \
         INSERT INTO unidades (id, cliente_id, economico, equipos, activo) OVERRIDING SYSTEM VALUE VALUES \
           (911,901,'REV-1','EQ-1, EQ-2',true),(912,902,'REV-1',NULL,true),\
           (913,902,'REV-3',NULL,true),(914,901,'REV-4','',true),\
           (915,901,'REV-5',NULL,false),(916,903,'REV-6',NULL,true); \
         INSERT INTO gps_equipos (identificador, unidad_id, confirmado_por, confirmado_at) VALUES \
           ('eq-1',911,'prueba',now() - interval '1 day'),('eq-2',911,'prueba',now() - interval '1 day'); \
         INSERT INTO ubicaciones (id, texto_normalizado, etiqueta, punto, fuente, verificado) \
           OVERRIDING SYSTEM VALUE VALUES \
           (951,'patio leon','Patio León',ST_SetSRID(ST_MakePoint(-101.6833,21.1167),4326)::geography,'manual',true),\
           (952,'cedis queretaro','CEDIS Querétaro',ST_SetSRID(ST_MakePoint(-100.3899,20.5888),4326)::geography,'manual',false); \
         INSERT INTO viajes (id, cliente_id, unidad_id, folio, fecha_inicio, estado, created_by_usuario_id) \
           OVERRIDING SYSTEM VALUE VALUES \
           (921,901,911,'REV-A1',CURRENT_DATE,'en_curso',991),\
           (922,902,913,'REV-B1',CURRENT_DATE,'en_curso',991),\
           (923,901,911,'REV-A-DONE',CURRENT_DATE,'completado',991),\
           (924,901,911,'REV-A-CANC',CURRENT_DATE,'en_curso',991),\
           (925,901,911,'REV-A-SIN',CURRENT_DATE,'en_curso',991),\
           (926,901,911,'REV-A-VEN',CURRENT_DATE,'en_curso',991),\
           (927,901,911,'REV-A-REV',CURRENT_DATE,'en_curso',991); \
         INSERT INTO viaje_tramos (id, viaje_id, tramo_numero, origen, lugar_carga, destino, estado, \
             salida_patio_real, cita_carga_real, descarga_real) OVERRIDING SYSTEM VALUE VALUES \
           (931,921,1,'Patio León',NULL,'CEDIS Querétaro','completado',\
             now()-interval '3 hours', now()-interval '2 hours', now()-interval '1 hour'),\
           (932,921,2,'CEDIS Querétaro',NULL,'Patio León','en_curso',\
             now()-interval '30 minutes',NULL,NULL),\
           (933,921,3,'Patio León','Patio León','CEDIS Querétaro','pendiente',NULL,NULL,NULL),\
           (934,922,1,'Patio León',NULL,'CEDIS Querétaro','en_curso',now()-interval '1 hour',NULL,NULL),\
           (935,923,1,'Patio León',NULL,'CEDIS Querétaro','completado',\
             now()-interval '2 days',NULL,now()-interval '1 day'),\
           (936,924,1,'Patio León',NULL,'CEDIS Querétaro','cancelado',NULL,NULL,NULL),\
           (937,925,1,'Patio León',NULL,'CEDIS Querétaro','completado',NULL,NULL,NULL),\
           (938,925,2,'CEDIS Querétaro',NULL,'Patio León','pendiente',NULL,NULL,NULL),\
           (939,926,1,'Patio León',NULL,'CEDIS Querétaro','en_curso',now()-interval '1 hour',NULL,NULL),\
           (940,927,1,'Patio León',NULL,'CEDIS Querétaro','en_curso',now()-interval '1 hour',NULL,NULL);",
    )
    .execute(pool)
    .await
    .unwrap();
}

async fn registrar(
    pool: &PgPool,
    identificador: &str,
    ts_expr: &str,
    lat: f64,
    lng: f64,
) -> String {
    sqlx::query_scalar(AssertSqlSafe(format!(
        "SELECT tracker_registrar_posicion($1, {ts_expr}, $2, $3, 50, 90)"
    )))
    .bind(identificador)
    .bind(lat)
    .bind(lng)
    .fetch_one(pool)
    .await
    .unwrap()
}

async fn registrar_error(
    pool: &PgPool,
    identificador: &str,
    ts_expr: &str,
    lat: f64,
    lng: f64,
) -> String {
    let error = sqlx::query_scalar::<_, String>(AssertSqlSafe(format!(
        "SELECT tracker_registrar_posicion($1, {ts_expr}, $2, $3, 50, 90)"
    )))
    .bind(identificador)
    .bind(lat)
    .bind(lng)
    .fetch_one(pool)
    .await
    .unwrap_err();
    error
        .as_database_error()
        .and_then(|e| e.code())
        .unwrap_or_default()
        .to_string()
}

#[sqlx::test(migrator = "tracker_api::db::MIGRATOR")]
async fn r2_registrar_guardada_repetida_ambigua_y_sin_unidad(pool: PgPool) {
    sembrar(&pool).await;
    // Por equipo único y por económico único.
    assert_eq!(
        registrar(&pool, "EQ-1", "now() - interval '10 minutes'", 21.1, -101.6).await,
        "guardada"
    );
    assert_eq!(
        registrar(&pool, "REV-3", "now() - interval '9 minutes'", 21.1, -101.6).await,
        "guardada"
    );
    // El mismo reporte otra vez: repetida, una sola fila. El instante se
    // fija una vez como texto: dos `now()` serian dos ts distintos.
    let ts: String = sqlx::query_scalar("SELECT (now() - interval '10 minutes')::text")
        .fetch_one(&pool)
        .await
        .unwrap();
    let ts = format!("'{ts}'::timestamptz");
    let primera: String = sqlx::query_scalar(AssertSqlSafe(format!(
        "SELECT tracker_registrar_posicion('REV-3', {ts}, 21.2, -101.6, 50, 90)"
    )))
    .fetch_one(&pool)
    .await
    .unwrap();
    assert_eq!(primera, "guardada");
    let segunda: String = sqlx::query_scalar(AssertSqlSafe(format!(
        "SELECT tracker_registrar_posicion('REV-3', {ts}, 21.9, -101.6, 99, 90)"
    )))
    .fetch_one(&pool)
    .await
    .unwrap();
    assert_eq!(segunda, "repetida");
    let filas: i64 =
        sqlx::query_scalar("SELECT count(*) FROM posiciones_gps WHERE unidad_id = 913")
            .fetch_one(&pool)
            .await
            .unwrap();
    assert_eq!(filas, 2, "el reporte repetido no duplica (minutos 9 y 10)");

    // Económico en dos clientes activos: ambigua y nada guardado.
    assert_eq!(
        registrar(&pool, "REV-1", "now() - interval '8 minutes'", 21.1, -101.6).await,
        "ambigua"
    );
    // Desconocida, inactiva y de cliente inactivo: sin unidad.
    for identificador in ["REV-9", "REV-5", "REV-6"] {
        assert_eq!(
            registrar(
                &pool,
                identificador,
                "now() - interval '8 minutes'",
                21.1,
                -101.6
            )
            .await,
            "sin_unidad",
            "{identificador}"
        );
    }
    let de_ambigua: i64 =
        sqlx::query_scalar("SELECT count(*) FROM posiciones_gps WHERE unidad_id IN (911, 912)")
            .fetch_one(&pool)
            .await
            .unwrap();
    assert_eq!(de_ambigua, 1, "solo la guardada por EQ-1 en la unidad 911");
}

#[sqlx::test(migrator = "tracker_api::db::MIGRATOR")]
async fn r2_registrar_coordenadas_en_el_borde_y_no_finitas(pool: PgPool) {
    sembrar(&pool).await;
    // Los extremos del rango sí entran.
    assert_eq!(
        registrar(&pool, "REV-3", "now() - interval '4 minutes'", 90.0, 180.0).await,
        "guardada"
    );
    assert_eq!(
        registrar(
            &pool,
            "REV-3",
            "now() - interval '3 minutes'",
            -90.0,
            -180.0
        )
        .await,
        "guardada"
    );
    // Justo fuera, o no finito: 22023, sin construir el punto.
    for (lat, lng) in [
        (90.0001, -101.6),
        (-90.0001, -101.6),
        (21.1, 180.0001),
        (21.1, -180.0001),
        (f64::NAN, -101.6),
        (21.1, f64::INFINITY),
    ] {
        assert_eq!(
            registrar_error(&pool, "REV-3", "now() - interval '2 minutes'", lat, lng).await,
            "22023",
            "lat={lat} lng={lng}"
        );
    }
    let filas: i64 =
        sqlx::query_scalar("SELECT count(*) FROM posiciones_gps WHERE unidad_id = 913")
            .fetch_one(&pool)
            .await
            .unwrap();
    assert_eq!(filas, 2, "solo los dos reportes de los bordes válidos");
}

#[sqlx::test(migrator = "tracker_api::db::MIGRATOR")]
async fn r2_registrar_instante_en_el_borde(pool: PgPool) {
    sembrar(&pool).await;
    // Exactamente 5 minutos en el futuro y 30 días atrás: entran.
    assert_eq!(
        registrar(&pool, "REV-3", "now() + interval '5 minutes'", 21.1, -101.6).await,
        "guardada"
    );
    assert_eq!(
        registrar(&pool, "REV-3", "now() - interval '30 days'", 21.1, -101.6).await,
        "guardada"
    );
    // Un segundo más allá en cada lado: 22023.
    assert_eq!(
        registrar_error(
            &pool,
            "REV-3",
            "now() + interval '5 minutes 1 second'",
            21.1,
            -101.6
        )
        .await,
        "22023"
    );
    assert_eq!(
        registrar_error(
            &pool,
            "REV-3",
            "now() - interval '30 days 1 second'",
            21.1,
            -101.6
        )
        .await,
        "22023"
    );
}

#[sqlx::test(migrator = "tracker_api::db::MIGRATOR")]
async fn r2_registrar_identificador_recortado_y_vacio(pool: PgPool) {
    sembrar(&pool).await;
    // Se recorta al entrar: espacios y mayúsculas no estorban.
    assert_eq!(
        registrar(
            &pool,
            "  REV-3  ",
            "now() - interval '4 minutes'",
            21.1,
            -101.6
        )
        .await,
        "guardada"
    );
    assert_eq!(
        registrar(
            &pool,
            " eq-1 ",
            "now() - interval '3 minutes'",
            21.1,
            -101.6
        )
        .await,
        "guardada"
    );
    // Vacío (o solo espacios) nunca casa, ni con la unidad de equipos ''.
    for identificador in ["", "   "] {
        assert_eq!(
            registrar(
                &pool,
                identificador,
                "now() - interval '2 minutes'",
                21.1,
                -101.6
            )
            .await,
            "sin_unidad",
            "{identificador:?}"
        );
    }
    let vacia: i64 =
        sqlx::query_scalar("SELECT count(*) FROM posiciones_gps WHERE unidad_id = 914")
            .fetch_one(&pool)
            .await
            .unwrap();
    assert_eq!(vacia, 0);
}

#[sqlx::test(migrator = "tracker_api::db::MIGRATOR")]
async fn r3_purgar_en_el_borde_de_90_dias_y_por_lotes(pool: PgPool) {
    sembrar(&pool).await;
    // Referencia fija en el pasado: el borde no se mueve con el reloj de la
    // prueba. 2026-12-16 12:00 -06 menos 90 dias = 2026-09-17 12:00 -06.
    sqlx::raw_sql(
        "INSERT INTO posiciones_gps (unidad_id, cliente_id, ts, punto, velocidad, rumbo) VALUES \
           (913,902,'2026-09-16 12:00:00-06',ST_SetSRID(ST_MakePoint(-101.6,21.1),4326)::geography,50,90),\
           (913,902,'2026-09-17 11:59:59-06',ST_SetSRID(ST_MakePoint(-101.6,21.1),4326)::geography,50,90),\
           (913,902,'2026-09-17 12:00:00-06',ST_SetSRID(ST_MakePoint(-101.6,21.1),4326)::geography,50,90),\
           (913,902,'2026-09-18 12:00:00-06',ST_SetSRID(ST_MakePoint(-101.6,21.1),4326)::geography,50,90);",
    )
    .execute(&pool)
    .await
    .unwrap();

    // Por lotes: cada llamada borra solo lo pedido, de lo mas viejo primero.
    let primera: i64 =
        sqlx::query_scalar("SELECT tracker_purgar_posiciones('2026-12-16 12:00:00-06', 1)")
            .fetch_one(&pool)
            .await
            .unwrap();
    assert_eq!(primera, 1);
    let resto: i64 = sqlx::query_scalar(
        "SELECT count(*) FROM posiciones_gps WHERE unidad_id = 913 AND ts < '2026-09-17 12:00:00-06'",
    )
    .fetch_one(&pool)
    .await
    .unwrap();
    assert_eq!(
        resto, 1,
        "la de 90 dias y 1 segundo sigue hasta el lote siguiente"
    );

    let segunda: i64 =
        sqlx::query_scalar("SELECT tracker_purgar_posiciones('2026-12-16 12:00:00-06', 100)")
            .fetch_one(&pool)
            .await
            .unwrap();
    assert_eq!(segunda, 1);
    let vivas: i64 =
        sqlx::query_scalar("SELECT count(*) FROM posiciones_gps WHERE unidad_id = 913")
            .fetch_one(&pool)
            .await
            .unwrap();
    assert_eq!(vivas, 2, "quedan la de exactamente 90 dias y la de 89");
}

async fn enlace(
    pool: &PgPool,
    token: &str,
    viaje: i64,
    mostrar_mapa: bool,
    revocado: bool,
    vence: &str,
) {
    sqlx::query(
        "INSERT INTO enlaces (viaje_id, token_hash, token, mostrar_mapa, mostrar_horarios, \
             mostrar_operador, vence_el, revocado_en, creado_por) \
         OVERRIDING SYSTEM VALUE \
         SELECT $3, encode(sha256(convert_to($1,'UTF8')),'hex'), $1, $4, true, true, \
                (now() + $5::interval), CASE WHEN $6 THEN now() ELSE NULL END, 991",
    )
    .bind(token)
    .bind(viaje)
    .bind(viaje)
    .bind(mostrar_mapa)
    .bind(vence)
    .bind(revocado)
    .execute(pool)
    .await
    .unwrap();
}

fn token(marca: &str) -> String {
    let mut t = format!("tok{marca}");
    while t.len() < 43 {
        t.push('x');
    }
    t
}

async fn huella(pool: &PgPool, token: &str) -> String {
    sqlx::query_scalar("SELECT encode(sha256(convert_to($1,'UTF8')),'hex')")
        .bind(token)
        .fetch_one(pool)
        .await
        .unwrap()
}

#[sqlx::test(migrator = "tracker_api::db::MIGRATOR")]
async fn r12_enlace_mapa_matriz_de_visibilidad(pool: PgPool) {
    sembrar(&pool).await;
    // Posición reciente dentro de la ventana del viaje en curso (921).
    assert_eq!(
        registrar(&pool, "EQ-1", "now() - interval '10 minutes'", 21.2, -101.7).await,
        "guardada"
    );
    let tok_ok = token("ok921");
    let tok_sin_mapa = token("sinmapa");
    let tok_vencido = token("vencido");
    let tok_revocado = token("revocado");
    let tok_completado = token("completado");
    enlace(&pool, &tok_ok, V_EN_CURSO, true, false, "1 day").await;
    enlace(&pool, &tok_sin_mapa, V_OTRO, false, false, "1 day").await;
    // Vencido: se creó hace dos dias y venció hace uno (ck_enlaces_vigencia
    // exige vence_el dentro de los 720 h siguientes a creado_en).
    sqlx::query(
        "INSERT INTO enlaces (viaje_id, token_hash, token, mostrar_mapa, mostrar_horarios, \
             mostrar_operador, vence_el, creado_en, creado_por) \
         SELECT $3, encode(sha256(convert_to($1,'UTF8')),'hex'), $1, true, true, true, \
                now() - interval '1 day', now() - interval '2 days', 991",
    )
    .bind(&tok_vencido)
    .bind(V_VENCIDO)
    .bind(V_VENCIDO)
    .execute(&pool)
    .await
    .unwrap();
    // Revocado: el token ya no se guarda (ck_enlaces_token_revocado); la
    // huella queda como la de un token que existio.
    sqlx::query(
        "INSERT INTO enlaces (viaje_id, token_hash, token, mostrar_mapa, mostrar_horarios, \
             mostrar_operador, vence_el, revocado_en, creado_por) \
         SELECT $3, encode(sha256(convert_to($1,'UTF8')),'hex'), NULL, true, true, true, \
                now() + interval '1 day', now(), 991",
    )
    .bind(&tok_revocado)
    .bind(V_REVOCADO)
    .bind(V_REVOCADO)
    .execute(&pool)
    .await
    .unwrap();
    enlace(&pool, &tok_completado, V_COMPLETADO, true, false, "1 day").await;

    let contar = |tok: String| {
        let pool = pool.clone();
        async move {
            sqlx::query_scalar::<_, i64>(AssertSqlSafe(format!(
                "SELECT count(*) FROM tracker_enlace_mapa('{}')",
                huella(&pool, &tok).await
            )))
            .fetch_one(&pool)
            .await
            .unwrap()
        }
    };
    assert_eq!(
        contar(tok_sin_mapa.clone()).await,
        0,
        "sin mostrar_mapa no hay mapa"
    );
    assert_eq!(contar(tok_vencido.clone()).await, 0, "vencido no hay mapa");
    assert_eq!(
        contar(tok_revocado.clone()).await,
        0,
        "revocado no hay mapa"
    );
    assert_eq!(
        contar(tok_completado.clone()).await,
        0,
        "viaje no en curso no hay mapa"
    );
    assert_eq!(contar(token("inexistente")).await, 0);

    // El bueno: una fila, con la posición de la ventana y sus lugares.
    let fila = sqlx::query_as::<_, (f64, f64, String, String)>(AssertSqlSafe(format!(
        "SELECT gps_lat, gps_lng, origen, destino FROM tracker_enlace_mapa('{}')",
        huella(&pool, &tok_ok).await
    )))
    .fetch_one(&pool)
    .await
    .unwrap();
    assert_eq!(fila.0, 21.2);
    assert_eq!(fila.1, -101.7);
    // El tramo en curso es el 932 (CEDIS -> Patio), no el primero.
    assert_eq!(fila.2, "CEDIS Querétaro");
    assert_eq!(fila.3, "Patio León");

    // Una posición lejana en el futuro no tapa la reciente dentro de la ventana.
    assert_eq!(
        registrar(&pool, "EQ-1", "now() + interval '4 minutes'", 22.9, -102.9).await,
        "guardada"
    );
    assert_eq!(
        registrar_error(&pool, "EQ-1", "now() + interval '30 days'", 22.9, -102.9).await,
        "22023"
    );
    let lat = sqlx::query_scalar::<_, f64>(AssertSqlSafe(format!(
        "SELECT gps_lat FROM tracker_enlace_mapa('{}')",
        huella(&pool, &tok_ok).await
    )))
    .fetch_one(&pool)
    .await
    .unwrap();
    // La de +4 minutos entra en la tolerancia y es la última; la de +30 días
    // ni se guardó. Insertada a mano (sin pasar por el registro), la del
    // enlace tampoco la toma: su lateral corta en 5 minutos en el futuro.
    assert_eq!(
        lat, 22.9,
        "la de +4 minutos (dentro de la tolerancia) manda"
    );
    sqlx::raw_sql(
        "INSERT INTO posiciones_gps (unidad_id, cliente_id, ts, punto, velocidad, rumbo) \
         VALUES (911,901,now()+interval '30 days',ST_SetSRID(ST_MakePoint(-103.9,23.9),4326)::geography,50,90);",
    )
    .execute(&pool)
    .await
    .unwrap();
    let lat_futura = sqlx::query_scalar::<_, f64>(AssertSqlSafe(format!(
        "SELECT gps_lat FROM tracker_enlace_mapa('{}')",
        huella(&pool, &tok_ok).await
    )))
    .fetch_one(&pool)
    .await
    .unwrap();
    assert_eq!(lat_futura, 22.9, "la futura lejana no tapa a la útil");

    // Fuera de la ventana no sale posición (queda la fila con el GPS en null).
    sqlx::query("DELETE FROM posiciones_gps WHERE unidad_id = 911")
        .execute(&pool)
        .await
        .unwrap();
    sqlx::raw_sql(
        "INSERT INTO posiciones_gps (unidad_id, cliente_id, ts, punto, velocidad, rumbo) \
         VALUES (911,901,now()-interval '3 days',ST_SetSRID(ST_MakePoint(-101.9,21.9),4326)::geography,10,10);",
    )
    .execute(&pool)
    .await
    .unwrap();
    let fuera: Option<f64> = sqlx::query_scalar(AssertSqlSafe(format!(
        "SELECT gps_lat FROM tracker_enlace_mapa('{}')",
        huella(&pool, &tok_ok).await
    )))
    .fetch_one(&pool)
    .await
    .unwrap();
    assert_eq!(fuera, None);
}

#[sqlx::test(migrator = "tracker_api::db::MIGRATOR")]
async fn r4_lugares_de_tramos_segun_quien_pregunta(pool: PgPool) {
    sembrar(&pool).await;
    let mon = Usuario {
        id: MON,
        rol: Rol::Monitorista,
        clientes: vec![],
    };
    let lec = Usuario {
        id: LECTOR_A,
        rol: Rol::ClienteLector,
        clientes: vec![CLI_A],
    };
    // Monitoreo ve los dos tramos; el cliente, solo el suyo.
    let mut tx = transaccion_de_usuario(&pool, &mon).await.unwrap();
    let todos: Vec<i64> = sqlx::query_scalar(
        "SELECT tramo_id FROM tracker_lugares_de_tramos(ARRAY[931,934]) ORDER BY 1",
    )
    .fetch_all(tx.conexion())
    .await
    .unwrap();
    assert_eq!(todos, vec![T1, T_OTRO]);
    tx.rollback().await.unwrap();

    let mut tx = transaccion_de_usuario(&pool, &lec).await.unwrap();
    let propios: Vec<i64> = sqlx::query_scalar(
        "SELECT tramo_id FROM tracker_lugares_de_tramos(ARRAY[931,934]) ORDER BY 1",
    )
    .fetch_all(tx.conexion())
    .await
    .unwrap();
    assert_eq!(propios, vec![T1]);
    // Tramo en papelera: tampoco para monitoreo.
    tx.rollback().await.unwrap();
    sqlx::query("UPDATE viaje_tramos SET eliminado_at = now() WHERE id = 934")
        .execute(&pool)
        .await
        .unwrap();
    let mut tx = transaccion_de_usuario(&pool, &mon).await.unwrap();
    let vivos: Vec<i64> = sqlx::query_scalar(
        "SELECT tramo_id FROM tracker_lugares_de_tramos(ARRAY[931,934]) ORDER BY 1",
    )
    .fetch_all(tx.conexion())
    .await
    .unwrap();
    assert_eq!(vivos, vec![T1]);
    tx.rollback().await.unwrap();
}

#[sqlx::test(migrator = "tracker_api::db::MIGRATOR")]
async fn r4_tramo_en_curso_orden_y_cancelados(pool: PgPool) {
    sembrar(&pool).await;
    let de = |viaje: i64| {
        let pool = pool.clone();
        async move {
            sqlx::query_scalar::<_, Option<i64>>("SELECT tracker_tramo_en_curso($1)")
                .bind(viaje)
                .fetch_one(&pool)
                .await
                .unwrap()
        }
    };
    // En curso manda sobre pendiente y completado; entre en curso, el primero.
    assert_eq!(de(V_EN_CURSO).await, Some(T2));
    // Completado el primero y sin en curso: el ultimo completado... aqui el 937
    // esta completado y el 938 pendiente: manda el pendiente.
    assert_eq!(de(V_SIN_REAL).await, Some(T_PENDIENTE));
    // Viaje completado: el ultimo tramo.
    assert_eq!(de(V_COMPLETADO).await, Some(T_COMPLETADO));
    // En curso con el unico tramo cancelado: sin tramo (decision 2k/9).
    assert_eq!(de(V_SOLO_CANCELADO).await, None);
    assert_eq!(de(999999).await, None);
}

#[sqlx::test(migrator = "tracker_api::db::MIGRATOR")]
async fn r4_ventana_del_viaje_minimos_y_cierre(pool: PgPool) {
    sembrar(&pool).await;
    // En curso: inicio = primer real capturado, fin abierto.
    let (inicio, fin): (Option<String>, Option<String>) =
        sqlx::query_as("SELECT inicio::text, fin::text FROM tracker_ventana_del_viaje(921)")
            .fetch_one(&pool)
            .await
            .unwrap();
    assert!(inicio.unwrap().contains("2026"), "inicio presente");
    assert_eq!(fin, None);
    // Completado: fin = ultimo real.
    let (inicio_c, fin_c): (Option<String>, Option<String>) =
        sqlx::query_as("SELECT inicio::text, fin::text FROM tracker_ventana_del_viaje(923)")
            .fetch_one(&pool)
            .await
            .unwrap();
    assert!(inicio_c.is_some() && fin_c.is_some());
    // Sin reales: inicio null (ninguna posicion es de este viaje).
    let (inicio_vacio, fin_vacio): (Option<String>, Option<String>) =
        sqlx::query_as("SELECT inicio::text, fin::text FROM tracker_ventana_del_viaje(925)")
            .fetch_one(&pool)
            .await
            .unwrap();
    assert_eq!(inicio_vacio, None);
    assert_eq!(fin_vacio, None);
    // Inexistente: ninguna fila.
    let filas: i64 = sqlx::query_scalar("SELECT count(*) FROM tracker_ventana_del_viaje(999999)")
        .fetch_one(&pool)
        .await
        .unwrap();
    assert_eq!(filas, 0);
}
