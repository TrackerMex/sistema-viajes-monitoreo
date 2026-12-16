//! Vista pública del enlace (specs/enlace-publico-seguimiento, R7–R9):
//! filtrada por permisos, el mismo 404 para los cuatro casos de R8 y las
//! cabeceras de siempre. La parte 1 aún no publica la migración `0016`: este
//! archivo levanta en su base de prueba la tabla `enlaces` y la función
//! `tracker_enlace_publico` con la forma que consume
//! `db::seguimiento_publico` (si la 0016 ya existe, la respeta y solo crea lo
//! que falte).

#![allow(clippy::unwrap_used)]

mod comun;

use std::collections::BTreeSet;
use std::net::{IpAddr, SocketAddr};

use axum::body::{Body, to_bytes};
use axum::extract::ConnectInfo;
use axum::http::{Method, Request};
use comun::lectura::{Api, escenario};
use serde_json::Value;
use sqlx::PgPool;
use tower::ServiceExt;

const TOKEN: &str = "AAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAA";

async fn asegurar_esquema(pool: &PgPool) {
    sqlx::raw_sql(
        "CREATE TABLE IF NOT EXISTS enlaces (
            id bigserial PRIMARY KEY,
            viaje_id bigint NOT NULL,
            token_hash text NOT NULL UNIQUE,
            token text,
            mostrar_mapa boolean NOT NULL DEFAULT true,
            mostrar_horarios boolean NOT NULL DEFAULT true,
            mostrar_operador boolean NOT NULL DEFAULT false,
            vence_el timestamptz NOT NULL,
            creado_por bigint,
            creado_en timestamptz NOT NULL DEFAULT now(),
            revocado_en timestamptz NULL
        )",
    )
    .execute(pool)
    .await
    .unwrap();
    // La función solo si no existe todavía (la de la 0016 manda al integrarse).
    let existe: bool = sqlx::query_scalar(
        "SELECT EXISTS (SELECT FROM pg_proc WHERE proname = 'tracker_enlace_publico')",
    )
    .fetch_one(pool)
    .await
    .unwrap();
    if !existe {
        sqlx::raw_sql(
            "CREATE FUNCTION tracker_enlace_publico(p_huella text)
             RETURNS TABLE(
                 folio text, economico text, estado text, con_retraso boolean,
                 mostrar_operador boolean, mostrar_horarios boolean,
                 operador_nombre text, tramos jsonb)
             LANGUAGE sql SECURITY DEFINER SET search_path = pg_catalog, public, pg_temp AS $$
             SELECT v.folio::text, u.economico, v.estado::text,
                    EXISTS (
                        SELECT 1 FROM viaje_tramos tr
                        WHERE tr.viaje_id = v.id AND tr.eliminado_at IS NULL
                          AND tr.estado <> 'cancelado' AND (
                            (tr.estado IN ('pendiente', 'en_curso') AND tr.salida_patio IS NOT NULL
                              AND COALESCE(tr.salida_patio_real, now()) > tr.salida_patio)
                         OR (tr.estado = 'en_curso' AND tr.cita_carga IS NOT NULL
                              AND COALESCE(tr.cita_carga_real, now()) > tr.cita_carga)
                         OR (tr.descarga_programada IS NOT NULL
                              AND COALESCE(tr.descarga_real, now()) > tr.descarga_programada)
                         OR (tr.requiere_regreso_origen AND tr.regreso_origen_programado IS NOT NULL
                              AND COALESCE(tr.regreso_origen_real, now()) > tr.regreso_origen_programado))),
                    e.mostrar_operador, e.mostrar_horarios,
                    (SELECT o.nombre FROM unidades uu
                     LEFT JOIN operadores o ON o.id = uu.operador_id
                     WHERE uu.id = v.unidad_id),
                    COALESCE((
                        SELECT jsonb_agg(jsonb_build_object(
                            'tramo_numero', t.tramo_numero,
                            'ruta', t.ruta, 'origen', t.origen,
                            'lugar_carga', t.lugar_carga, 'destino', t.destino,
                            'salida_patio', to_char(t.salida_patio, 'YYYY-MM-DD\"T\"HH24:MI:SSTZH:TZM'),
                            'cita_carga', to_char(t.cita_carga, 'YYYY-MM-DD\"T\"HH24:MI:SSTZH:TZM'),
                            'salida_carga', to_char(t.salida_carga, 'YYYY-MM-DD\"T\"HH24:MI:SSTZH:TZM'),
                            'descarga_programada', to_char(t.descarga_programada, 'YYYY-MM-DD\"T\"HH24:MI:SSTZH:TZM'),
                            'salida_patio_real', to_char(t.salida_patio_real, 'YYYY-MM-DD\"T\"HH24:MI:SSTZH:TZM'),
                            'cita_carga_real', to_char(t.cita_carga_real, 'YYYY-MM-DD\"T\"HH24:MI:SSTZH:TZM'),
                            'salida_carga_real', to_char(t.salida_carga_real, 'YYYY-MM-DD\"T\"HH24:MI:SSTZH:TZM'),
                            'descarga_real', to_char(t.descarga_real, 'YYYY-MM-DD\"T\"HH24:MI:SSTZH:TZM'),
                            'requiere_regreso_origen', t.requiere_regreso_origen,
                            'regreso_origen_programado', to_char(t.regreso_origen_programado, 'YYYY-MM-DD\"T\"HH24:MI:SSTZH:TZM'))
                        ORDER BY t.tramo_numero)
                        FROM viaje_tramos t
                        WHERE t.viaje_id = v.id AND t.eliminado_at IS NULL),
                    '[]'::jsonb)
             FROM enlaces e
             JOIN viajes v ON v.id = e.viaje_id AND v.eliminado_at IS NULL
             JOIN unidades u ON u.id = v.unidad_id
             WHERE e.token_hash = p_huella
               AND e.revocado_en IS NULL AND e.vence_el > now()
             $$",
        )
        .execute(pool)
        .await
        .unwrap();
        sqlx::query("GRANT EXECUTE ON FUNCTION tracker_enlace_publico(text) TO tracker_servicio")
            .execute(pool)
            .await
            .unwrap();
    }
}

async fn preparar(pool: &PgPool) -> Api {
    escenario(pool).await;
    asegurar_esquema(pool).await;
    Api::nueva(pool.clone()).await
}

/// Siembra un enlace activo para el primer viaje del escenario.
async fn sembrar(pool: &PgPool, mostrar_operador: bool, mostrar_horarios: bool) -> i64 {
    let viaje: i64 = sqlx::query_scalar("SELECT id FROM viajes ORDER BY id LIMIT 1")
        .fetch_one(pool)
        .await
        .unwrap();
    sqlx::query(
        "INSERT INTO enlaces (viaje_id, token_hash, token, mostrar_mapa, mostrar_horarios, \
         mostrar_operador, vence_el, creado_por) \
         VALUES ($1, encode(sha256($2::bytea), 'hex'), $2, true, $3, $4, now() + interval '1 day', 1) \
         ON CONFLICT (token_hash) DO UPDATE SET mostrar_operador = EXCLUDED.mostrar_operador, \
         mostrar_horarios = EXCLUDED.mostrar_horarios, revocado_en = NULL, \
         vence_el = now() + interval '1 day'",
    )
    .bind(viaje)
    .bind(TOKEN)
    .bind(mostrar_horarios)
    .bind(mostrar_operador)
    .execute(pool)
    .await
    .unwrap();
    viaje
}

struct RespuestaPublica {
    estado: u16,
    cabeceras: axum::http::HeaderMap,
    texto: String,
}

async fn pedir(api: &Api, token: &str) -> RespuestaPublica {
    pedir_desde(api, token, "203.0.113.10".parse::<IpAddr>().unwrap(), None).await
}

async fn pedir_desde(
    api: &Api,
    token: &str,
    conexion: IpAddr,
    xff: Option<&str>,
) -> RespuestaPublica {
    let mut peticion = Request::builder()
        .method(Method::GET)
        .uri(format!("/api/v2/s/{token}"));
    if let Some(xff) = xff {
        peticion = peticion.header("x-forwarded-for", xff);
    }
    let mut peticion = peticion.body(Body::empty()).unwrap();
    peticion
        .extensions_mut()
        .insert(ConnectInfo(SocketAddr::new(conexion, 443)));
    let respuesta = api
        .app
        .clone()
        .oneshot(peticion)
        .await
        .expect("la API no respondió");
    let estado = respuesta.status().as_u16();
    let cabeceras = respuesta.headers().clone();
    let cuerpo = to_bytes(respuesta.into_body(), 4 * 1024 * 1024)
        .await
        .unwrap();
    RespuestaPublica {
        estado,
        cabeceras,
        texto: String::from_utf8(cuerpo.to_vec()).unwrap(),
    }
}

fn claves(valor: &Value, salida: &mut BTreeSet<String>) {
    match valor {
        Value::Object(mapa) => {
            for (clave, hijo) in mapa {
                salida.insert(clave.clone());
                claves(hijo, salida);
            }
        }
        Value::Array(elementos) => {
            for elemento in elementos {
                claves(elemento, salida);
            }
        }
        _ => {}
    }
}

#[sqlx::test(migrator = "tracker_api::db::MIGRATOR")]
async fn r7_vista_filtrada_por_permisos_y_lista_cerrada(pool: PgPool) {
    let api = preparar(&pool).await;
    // Sin operador y sin horarios: ni el nombre ni ningún horario sale.
    sembrar(&pool, false, false).await;
    let sin = pedir(&api, TOKEN).await;
    assert_eq!(sin.estado, 200, "{}", sin.texto);
    let cuerpo: Value = serde_json::from_str(&sin.texto).unwrap();
    assert_eq!(cuerpo["operador"], Value::Null);
    let mut todas = BTreeSet::new();
    claves(&cuerpo, &mut todas);
    for prohibida in [
        "id",
        "cliente_id",
        "unidad_id",
        "viaje_id",
        "placas",
        "telefonos",
        "equipos",
        "operador_monitoreo",
        "correos",
        "incidencias",
        "salida_patio",
        "cita_carga",
        "salida_carga",
        "descarga_programada",
        "salida_patio_real",
        "descarga_real",
        "mapa",
        "eta",
        "token",
        "token_hash",
    ] {
        assert!(!todas.contains(prohibida), "sale «{prohibida}» sin permiso");
    }
    assert!(cuerpo["tramos"][0]["origen"].is_string());

    // Con ambos permisos: operador y horarios presentes, y nada de más.
    sembrar(&pool, true, true).await;
    let con = pedir(&api, TOKEN).await;
    assert_eq!(con.estado, 200, "{}", con.texto);
    let cuerpo: Value = serde_json::from_str(&con.texto).unwrap();
    assert!(cuerpo["operador"].is_string(), "{}", con.texto);
    let mut todas = BTreeSet::new();
    claves(&cuerpo, &mut todas);
    let permitidas: BTreeSet<&str> = [
        "folio",
        "economico",
        "estado",
        "con_retraso",
        "operador",
        "tramos",
        "tramo_numero",
        "ruta",
        "origen",
        "lugar_carga",
        "destino",
        "horarios",
        "salida_patio",
        "cita_carga",
        "salida_carga",
        "descarga_programada",
        "salida_patio_real",
        "cita_carga_real",
        "salida_carga_real",
        "descarga_real",
        "requiere_regreso_origen",
        "regreso_origen_programado",
        "diferencia_descarga_minutos",
    ]
    .into_iter()
    .collect();
    for clave in &todas {
        assert!(
            permitidas.contains(clave.as_str()),
            "clave fuera de R7: {clave}"
        );
    }
    for prohibida in ["id", "cliente_id", "unidad_id", "placas", "telefonos"] {
        assert!(
            !todas.contains(prohibida),
            "sale «{prohibida}» con permisos"
        );
    }
}

#[sqlx::test(migrator = "tracker_api::db::MIGRATOR")]
async fn r8_los_cuatro_casos_dan_el_mismo_404(pool: PgPool) {
    let api = preparar(&pool).await;
    sembrar(&pool, true, true).await;
    let esperado = r#"{"error":{"code":"no_encontrado","message":"Este enlace venció o no está disponible."}}"#;
    // 1) Formato malo, 2) bien formado pero inexistente.
    for token in ["abc", "BBBBBBBBBBBBBBBBBBBBBBBBBBBBBBBBBBBBBBBBBBB"] {
        let respuesta = pedir(&api, token).await;
        assert_eq!(respuesta.estado, 404, "{token}: {}", respuesta.texto);
        assert_eq!(respuesta.texto, esperado, "{token}");
    }
    // 3) Revocado.
    sqlx::query(
        "UPDATE enlaces SET revocado_en = now() WHERE token_hash = encode(sha256($1::bytea),'hex')",
    )
    .bind(TOKEN)
    .execute(&pool)
    .await
    .unwrap();
    let respuesta = pedir(&api, TOKEN).await;
    assert_eq!(
        (respuesta.estado, respuesta.texto.as_str()),
        (404, esperado)
    );
    // 4) Vencido.
    sqlx::query(
        "UPDATE enlaces SET revocado_en = NULL, vence_el = now() - interval '1 hour' \
                 WHERE token_hash = encode(sha256($1::bytea),'hex')",
    )
    .bind(TOKEN)
    .execute(&pool)
    .await
    .unwrap();
    let respuesta = pedir(&api, TOKEN).await;
    assert_eq!(
        (respuesta.estado, respuesta.texto.as_str()),
        (404, esperado)
    );
}

#[sqlx::test(migrator = "tracker_api::db::MIGRATOR")]
async fn r9_cabeceras_en_200_y_404_y_sin_bitacora(pool: PgPool) {
    let api = preparar(&pool).await;
    sembrar(&pool, true, true).await;
    let antes: i64 = sqlx::query_scalar("SELECT count(*) FROM bitacora_eventos")
        .fetch_one(&pool)
        .await
        .unwrap();
    for (token, estado) in [(TOKEN, 200), ("abc", 404)] {
        let respuesta = pedir(&api, token).await;
        assert_eq!(respuesta.estado, estado, "{}", respuesta.texto);
        assert_eq!(
            respuesta.cabeceras.get("x-robots-tag").unwrap(),
            "noindex, nofollow"
        );
        assert_eq!(
            respuesta.cabeceras.get("cache-control").unwrap(),
            "no-store"
        );
        assert!(respuesta.cabeceras.get("referrer-policy").is_some());
    }
    let despues: i64 = sqlx::query_scalar("SELECT count(*) FROM bitacora_eventos")
        .fetch_one(&pool)
        .await
        .unwrap();
    assert_eq!(antes, despues, "las lecturas anónimas no dejan evento");
}
