//! migracion-lectura-viajes, R1–R4: lo común a las rutas de lectura (sesión,
//! roles, cabeceras, 405, parámetros de URL, errores de la base y formato de
//! fechas, booleanos y nulos).
//!
//! Necesita las bases de compose.dev.yml arriba (AGENTS.md §9.4).

#![allow(clippy::expect_used, clippy::unwrap_used)]

mod comun;

use axum::http::{Method, StatusCode, header};
use comun::clerk::{JwksLocal, RelojDePrueba, RespuestaJwks, estado, pool_sin_base};
use comun::lectura::{
    ADMIN, Api, EDITOR_BAJIO, LECTOR_BAJIO, LECTOR_DOS_CLIENTES, MONITORISTA, Respuesta,
    SIN_CLIENTES, escenario,
};
use sqlx::PgPool;
use tracker_api::routes::router;

/// Las 8 rutas de lectura, con una petición válida para los cuatro roles.
const RUTAS: &[&str] = &[
    "/api/v2/viajes",
    "/api/v2/viajes/5",
    "/api/v2/unidades?cliente=2",
    "/api/v2/kpis/hoy",
    "/api/v2/despachos",
    "/api/v2/seguimiento",
    "/api/v2/origen-destino",
    "/api/v2/openapi.json",
];

/// Los métodos que declara cada ruta. Las del portal del cliente también
/// escriben (migracion-portal-cliente); ninguna admite HEAD.
const METODOS: &[(&str, &str)] = &[
    ("/api/v2/viajes", "GET, POST"),
    ("/api/v2/viajes/5", "GET, PATCH"),
    ("/api/v2/viajes/5/tramos", "POST"),
    ("/api/v2/unidades?cliente=2", "GET, POST"),
    ("/api/v2/unidades/5", "PATCH"),
    ("/api/v2/operadores", "GET, POST"),
    ("/api/v2/operadores/5", "PATCH, DELETE"),
    ("/api/v2/contactos", "GET, POST"),
    ("/api/v2/contactos/5", "PATCH, DELETE"),
    ("/api/v2/rutas-frecuentes", "GET"),
    ("/api/v2/rutas-frecuentes/ocultar", "POST"),
    ("/api/v2/empalmes", "GET"),
    ("/api/v2/numeros-emergencia", "GET"),
    ("/api/v2/kpis/hoy", "GET"),
    ("/api/v2/despachos", "GET"),
    ("/api/v2/seguimiento", "GET"),
    ("/api/v2/origen-destino", "GET"),
    ("/api/v2/openapi.json", "GET"),
];

fn assert_error(respuesta: &Respuesta, estado: StatusCode, codigo: &str, contexto: &str) {
    assert_eq!(respuesta.estado, estado, "{contexto}: {}", respuesta.texto);
    assert_eq!(
        respuesta.error().0,
        codigo,
        "{contexto}: {}",
        respuesta.texto
    );
}

// ── R1 ──────────────────────────────────────────────────────────────────

#[tokio::test]
async fn r1_sin_token_es_401_y_no_consulta_la_base() {
    // Con un pool que no conecta: si la ruta consultara algo antes de la
    // sesión, respondería 503 base_no_disponible.
    let jwks = JwksLocal::con_la_principal().await;
    let app = router(estado(
        pool_sin_base(),
        jwks.verificador(RelojDePrueba::nuevo()),
    ));
    let api = Api::con_router(app, jwks);
    for ruta in RUTAS {
        let respuesta = api.pedir(Method::GET, ruta, None).await;
        assert_error(&respuesta, StatusCode::UNAUTHORIZED, "sin_sesion", ruta);
        assert_eq!(
            respuesta.cabecera(header::CACHE_CONTROL),
            "no-store",
            "{ruta}"
        );
    }
}

#[tokio::test]
async fn r1_sin_llaves_de_clerk_es_503() {
    let jwks = JwksLocal::iniciar(RespuestaJwks::Estado(500)).await;
    let app = router(estado(
        pool_sin_base(),
        jwks.verificador(RelojDePrueba::nuevo()),
    ));
    let api = Api::con_router(app, jwks);
    let token = api.token_de(ADMIN, true);
    for ruta in RUTAS {
        let respuesta = api.pedir(Method::GET, ruta, Some(&token)).await;
        assert_error(
            &respuesta,
            StatusCode::SERVICE_UNAVAILABLE,
            "autenticacion_no_disponible",
            ruta,
        );
    }
}

#[sqlx::test(migrator = "tracker_api::db::MIGRATOR")]
async fn r1_sin_rol_efectivo_es_403_y_monitoreo_sin_doble_factor_tambien(pool: PgPool) {
    escenario(&pool).await;
    let api = Api::nueva(pool).await;
    for ruta in RUTAS {
        let respuesta = api.get(ruta, SIN_CLIENTES).await;
        assert_error(&respuesta, StatusCode::FORBIDDEN, "sin_acceso", ruta);

        let token = api.token_de(MONITORISTA, false);
        let respuesta = api.pedir(Method::GET, ruta, Some(&token)).await;
        assert_error(
            &respuesta,
            StatusCode::FORBIDDEN,
            "doble_factor_requerido",
            ruta,
        );
    }
}

#[sqlx::test(migrator = "tracker_api::db::MIGRATOR")]
async fn r1_los_cuatro_roles_entran_con_json_y_no_store(pool: PgPool) {
    escenario(&pool).await;
    let api = Api::nueva(pool).await;
    for usuario in [
        ADMIN,
        MONITORISTA,
        EDITOR_BAJIO,
        LECTOR_BAJIO,
        LECTOR_DOS_CLIENTES,
    ] {
        for ruta in RUTAS {
            let respuesta = api.get(ruta, usuario).await;
            assert_eq!(
                respuesta.estado,
                StatusCode::OK,
                "{ruta} como {usuario}: {}",
                respuesta.texto
            );
            assert!(
                respuesta
                    .cabecera(header::CONTENT_TYPE)
                    .starts_with("application/json"),
                "{ruta}: {}",
                respuesta.cabecera(header::CONTENT_TYPE)
            );
            assert_eq!(
                respuesta.cabecera(header::CACHE_CONTROL),
                "no-store",
                "{ruta}"
            );
            let _ = respuesta.json();
        }
    }
}

#[tokio::test]
async fn r1_otro_metodo_es_405_sin_consultar_la_base() {
    let jwks = JwksLocal::con_la_principal().await;
    let app = router(estado(
        pool_sin_base(),
        jwks.verificador(RelojDePrueba::nuevo()),
    ));
    let api = Api::con_router(app, jwks);
    let token = api.token_de(ADMIN, true);
    for (ruta, permitidos) in METODOS {
        for metodo in [
            Method::HEAD,
            Method::OPTIONS,
            Method::POST,
            Method::PUT,
            Method::PATCH,
            Method::DELETE,
        ] {
            if permitidos.split(", ").any(|m| m == metodo.as_str()) {
                let respuesta = api.pedir(metodo.clone(), ruta, None).await;
                assert_error(&respuesta, StatusCode::UNAUTHORIZED, "sin_sesion", ruta);
                continue;
            }
            for token in [Some(token.as_str()), None] {
                let respuesta = api.pedir(metodo.clone(), ruta, token).await;
                assert_eq!(
                    respuesta.estado,
                    StatusCode::METHOD_NOT_ALLOWED,
                    "{metodo} {ruta}: {}",
                    respuesta.texto
                );
                assert_eq!(
                    respuesta.cabecera(header::ALLOW),
                    *permitidos,
                    "{metodo} {ruta}"
                );
                assert_eq!(
                    respuesta.cabecera(header::CACHE_CONTROL),
                    "no-store",
                    "{metodo} {ruta}"
                );
                if metodo == Method::HEAD {
                    assert_eq!(respuesta.texto, "", "HEAD {ruta} sin cuerpo");
                } else {
                    assert_error(
                        &respuesta,
                        StatusCode::METHOD_NOT_ALLOWED,
                        "metodo_no_permitido",
                        ruta,
                    );
                }
            }
        }
    }
}

// ── R2 ──────────────────────────────────────────────────────────────────

/// Un caso de R2: la consulta y el parámetro que el mensaje debe nombrar.
struct Invalido {
    consulta: String,
    parametro: &'static str,
}

fn invalido(consulta: impl Into<String>, parametro: &'static str) -> Invalido {
    Invalido {
        consulta: consulta.into(),
        parametro,
    }
}

/// Casos comunes a toda ruta: desconocido (incluido `ahora`), repetido y vacío.
fn casos_comunes(conocido: Option<(&'static str, &'static str)>) -> Vec<Invalido> {
    let mut casos = vec![
        invalido("ahora=2026-12-11%2012:00:00", "ahora"),
        invalido("cualquiera=1", "cualquiera"),
    ];
    if let Some((parametro, valido)) = conocido {
        casos.push(invalido(
            format!("{parametro}={valido}&{parametro}={valido}"),
            parametro,
        ));
        casos.push(invalido(format!("{parametro}="), parametro));
        casos.push(invalido(parametro.to_owned(), parametro));
    }
    casos
}

fn ids(n: usize) -> String {
    (1..=n).map(|i| i.to_string()).collect::<Vec<_>>().join(",")
}

fn formato_id(parametro: &'static str) -> Vec<Invalido> {
    [
        "0",
        "-1",
        "%2B1",
        "1a",
        "1.0",
        "9223372036854775808",
        "99999999999999999999",
        "%201",
    ]
    .into_iter()
    .map(|valor| invalido(format!("{parametro}={valor}"), parametro))
    .collect()
}

fn formato_lista(parametro: &'static str) -> Vec<Invalido> {
    let mut casos: Vec<Invalido> = ["1,,2", ",1", "1,", "0", "1,x", "1;2"]
        .into_iter()
        .map(|valor| invalido(format!("{parametro}={valor}"), parametro))
        .collect();
    casos.push(invalido(format!("{parametro}={}", ids(101)), parametro));
    casos
}

fn formato_fechas() -> Vec<Invalido> {
    let mut casos: Vec<Invalido> = [
        "2026-02-30",
        "2025-02-29",
        "2026-13-01",
        "2026-00-10",
        "11/12/2026",
        "2026-12-1",
        "2026-12-11T00:00:00",
        "20261211",
    ]
    .into_iter()
    .flat_map(|valor| {
        [
            invalido(format!("desde={valor}"), "desde"),
            invalido(format!("hasta={valor}"), "hasta"),
        ]
    })
    .collect();
    casos.push(invalido("desde=2026-12-12&hasta=2026-12-11", "desde"));
    // El rango invertido es el primer error aunque después venga otro.
    casos.push(invalido(
        "desde=2026-12-12&hasta=2026-12-11&limite=0",
        "desde",
    ));
    casos.push(invalido(
        "hasta=2026-12-11&desde=2026-12-12&limite=0",
        "desde",
    ));
    casos
}

fn formato_bandera(parametro: &'static str) -> Vec<Invalido> {
    ["1", "0", "si", "TRUE", "verdadero"]
        .into_iter()
        .map(|valor| invalido(format!("{parametro}={valor}"), parametro))
        .collect()
}

fn formato_texto(parametro: &'static str) -> Vec<Invalido> {
    vec![
        invalido(format!("{parametro}=%20%20%20"), parametro),
        invalido(format!("{parametro}={}", "x".repeat(101)), parametro),
        // Caracteres de control (el nulo no cabe en un `text` de PostgreSQL).
        invalido(format!("{parametro}=ab%00cd"), parametro),
        invalido(format!("{parametro}=ab%01cd"), parametro),
    ]
}

fn formato_paginacion() -> Vec<Invalido> {
    let mut casos: Vec<Invalido> = ["0", "501", "-5", "abc", "50.5"]
        .into_iter()
        .map(|valor| invalido(format!("limite={valor}"), "limite"))
        .collect();
    casos.extend(
        ["0", "10001", "-1", "x"]
            .into_iter()
            .map(|valor| invalido(format!("pagina={valor}"), "pagina")),
    );
    casos
}

/// Los casos de R2 de cada ruta de lectura.
fn casos_por_ruta() -> Vec<(&'static str, Vec<Invalido>)> {
    let mut viajes = casos_comunes(Some(("limite", "10")));
    viajes.extend(formato_lista("clientes"));
    viajes.extend(formato_id("unidad"));
    viajes.extend(formato_fechas());
    for bandera in [
        "con_tramos",
        "incluir_resumen",
        "incluir_cancelados",
        "solo_activos",
        "con_incidencias",
        "con_retraso",
    ] {
        viajes.extend(formato_bandera(bandera));
    }
    viajes.extend(
        ["pendiente", "Planificado", "todos"]
            .into_iter()
            .map(|valor| invalido(format!("estado={valor}"), "estado")),
    );
    viajes.extend(
        ["fecha", "RECIENTE", "llegada"]
            .into_iter()
            .map(|valor| invalido(format!("orden={valor}"), "orden")),
    );
    viajes.extend(formato_texto("q"));
    viajes.extend(formato_texto("monitorista"));
    viajes.extend(formato_paginacion());
    // El primero inválido, en el orden de la consulta.
    viajes.push(invalido("limite=0&pagina=0", "limite"));
    viajes.push(invalido("pagina=0&limite=0", "pagina"));

    let mut detalle = casos_comunes(Some(("pagina_eventos", "2")));
    detalle.extend([
        invalido("pagina_eventos=0", "pagina_eventos"),
        invalido("pagina_eventos=10001", "pagina_eventos"),
        invalido("limite_eventos=501", "limite_eventos"),
        invalido("limite_eventos=1&limite_eventos=2", "limite_eventos"),
    ]);

    let mut unidades = casos_comunes(Some(("cliente", "2")));
    unidades.extend(formato_id("cliente"));
    unidades.push(invalido("", "cliente"));

    let mut kpis = casos_comunes(Some(("clientes", "1")));
    kpis.extend(formato_lista("clientes"));
    kpis.push(invalido("desde=2026-12-11", "desde"));

    let mut despachos = casos_comunes(Some(("pagina", "1")));
    despachos.extend(formato_lista("clientes"));
    despachos.extend(formato_fechas());
    despachos.extend(
        [
            "sinarroba",
            "a@",
            format!("a@{}", "b".repeat(254)).as_str(),
            "ab%00@b.mx",
        ]
        .into_iter()
        .map(|valor| invalido(format!("lector={valor}"), "lector")),
    );
    despachos.extend(formato_paginacion());

    let mut seguimiento = casos_comunes(Some(("despachos", "3")));
    seguimiento.extend(formato_lista("clientes"));
    seguimiento.extend(formato_lista("despachos"));
    seguimiento.extend(formato_fechas());
    seguimiento.extend(formato_paginacion());

    let mut origen_destino = casos_comunes(Some(("limite", "5")));
    origen_destino.extend(formato_paginacion());
    origen_destino.push(invalido("clientes=1", "clientes"));

    let openapi = casos_comunes(None);

    vec![
        ("/api/v2/viajes", viajes),
        ("/api/v2/viajes/5", detalle),
        ("/api/v2/unidades", unidades),
        ("/api/v2/kpis/hoy", kpis),
        ("/api/v2/despachos", despachos),
        ("/api/v2/seguimiento", seguimiento),
        ("/api/v2/origen-destino", origen_destino),
        ("/api/v2/openapi.json", openapi),
    ]
}

/// El valor de un caso, para comprobar que el mensaje no lo repite.
fn valores(consulta: &str) -> Vec<String> {
    consulta
        .split('&')
        .filter_map(|par| par.split_once('=').map(|(_, valor)| valor.to_owned()))
        .filter(|valor| valor.len() >= 3 && !valor.chars().all(|c| c == 'x'))
        .collect()
}

#[sqlx::test(migrator = "tracker_api::db::MIGRATOR")]
async fn r2_parametro_desconocido_repetido_vacio_o_fuera_de_formato_es_400(pool: PgPool) {
    escenario(&pool).await;
    // Sin las tablas de datos: si una ruta consultara la base después de un
    // parámetro inválido, respondería 500 y no 400.
    sqlx::raw_sql(
        "ALTER TABLE viajes RENAME TO viajes_r2; \
         ALTER TABLE unidades RENAME TO unidades_r2; \
         ALTER TABLE despachos RENAME TO despachos_r2; \
         ALTER TABLE seguimiento_despacho RENAME TO seguimiento_r2; \
         ALTER TABLE despacho_origen_destino RENAME TO origen_destino_r2;",
    )
    .execute(&pool)
    .await
    .unwrap();
    let api = Api::nueva(pool).await;
    for (ruta, casos) in casos_por_ruta() {
        for caso in casos {
            let url = if caso.consulta.is_empty() {
                ruta.to_owned()
            } else {
                format!("{ruta}?{}", caso.consulta)
            };
            for usuario in [ADMIN, LECTOR_BAJIO] {
                let respuesta = api.get(&url, usuario).await;
                assert_error(&respuesta, StatusCode::BAD_REQUEST, "datos_invalidos", &url);
                let (_, mensaje) = respuesta.error();
                assert!(
                    mensaje.starts_with(&format!("Revisa «{}»: ", caso.parametro)),
                    "{url}: {mensaje}"
                );
                assert!(mensaje.ends_with('.'), "{url}: {mensaje}");
                for valor in valores(&caso.consulta) {
                    assert!(
                        !mensaje.contains(&valor),
                        "{url}: repite el valor: {mensaje}"
                    );
                }
                assert_eq!(
                    respuesta.cabecera(header::CACHE_CONTROL),
                    "no-store",
                    "{url}"
                );
            }
        }
    }
}

#[tokio::test]
async fn r2_un_parametro_invalido_es_400_antes_de_resolver_el_acceso() {
    // Con un pool que no conecta: el token se verifica (sin base), la URL se
    // valida y solo entonces se busca el acceso en PostgreSQL.
    let jwks = JwksLocal::con_la_principal().await;
    let app = router(estado(
        pool_sin_base(),
        jwks.verificador(RelojDePrueba::nuevo()),
    ));
    let api = Api::con_router(app, jwks);
    let token = api.token_de(ADMIN, true);
    for ruta in RUTAS {
        let separador = if ruta.contains('?') { '&' } else { '?' };
        let url = format!("{ruta}{separador}cualquiera=1");
        let respuesta = api.pedir(Method::GET, &url, Some(&token)).await;
        assert_error(&respuesta, StatusCode::BAD_REQUEST, "datos_invalidos", &url);
        // Sin sesión, primero la sesión.
        let respuesta = api.pedir(Method::GET, &url, None).await;
        assert_error(&respuesta, StatusCode::UNAUTHORIZED, "sin_sesion", &url);
    }
}

#[sqlx::test(migrator = "tracker_api::db::MIGRATOR")]
async fn r2_los_formatos_validos_se_aceptan(pool: PgPool) {
    escenario(&pool).await;
    let api = Api::nueva(pool).await;
    let largo = "x".repeat(100);
    let validos = [
        "/api/v2/viajes?clientes=1,2,2&unidad=9223372036854775807&desde=2024-02-29\
         &hasta=2026-12-31&estado=planificado&orden=salida_asc&limite=500&pagina=10000\
         &con_tramos=false&incluir_resumen=true&incluir_cancelados=false\
         &solo_activos=true&con_incidencias=false&con_retraso=false"
            .to_owned(),
        format!("/api/v2/viajes?q=%20{largo}%20&monitorista=%20geo-01%20"),
        format!("/api/v2/viajes?clientes={}", ids(100)),
        "/api/v2/viajes?desde=2026-12-11&hasta=2026-12-11".to_owned(),
        "/api/v2/unidades?cliente=1".to_owned(),
        "/api/v2/kpis/hoy?clientes=1,2".to_owned(),
        format!(
            "/api/v2/despachos?clientes=1&desde=2026-12-01&hasta=2026-12-31\
             &lector=a@{}&limite=1&pagina=1",
            "b".repeat(253)
        ),
        "/api/v2/despachos?lector=LECTOR@bitacora.local".to_owned(),
        "/api/v2/seguimiento?clientes=1&despachos=3,6&desde=2026-12-01&hasta=2026-12-31".to_owned(),
        "/api/v2/origen-destino?limite=1&pagina=2".to_owned(),
    ];
    for url in validos {
        let respuesta = api.get(&url, ADMIN).await;
        assert_eq!(
            respuesta.estado,
            StatusCode::OK,
            "{url}: {}",
            respuesta.texto
        );
    }
}

// ── R3 ──────────────────────────────────────────────────────────────────

/// Palabras que no pueden salir en un error 500 o 503.
const DETALLES_DE_LA_BASE: &[&str] = &[
    "relation",
    "relación",
    "SELECT",
    "viajes_r3",
    "pg_",
    "sqlx",
    "postgres",
    "42P01",
];

fn assert_sin_detalles(respuesta: &Respuesta, contexto: &str) {
    for palabra in DETALLES_DE_LA_BASE {
        assert!(
            !respuesta.texto.contains(palabra),
            "{contexto}: el error trae «{palabra}»: {}",
            respuesta.texto
        );
    }
}

#[sqlx::test(migrator = "tracker_api::db::MIGRATOR")]
async fn r3_una_tabla_que_falta_es_500_sin_texto_de_la_base(pool: PgPool) {
    escenario(&pool).await;
    let api = Api::nueva(pool.clone()).await;
    for (tabla, rutas) in [
        (
            "viajes",
            &["/api/v2/viajes", "/api/v2/viajes/5", "/api/v2/kpis/hoy"][..],
        ),
        ("unidades", &["/api/v2/unidades?cliente=2"][..]),
        ("despachos", &["/api/v2/despachos"][..]),
        ("seguimiento_despacho", &["/api/v2/seguimiento"][..]),
        ("despacho_origen_destino", &["/api/v2/origen-destino"][..]),
    ] {
        sqlx::raw_sql(sqlx::AssertSqlSafe(format!(
            "ALTER TABLE {tabla} RENAME TO {tabla}_r3"
        )))
        .execute(&pool)
        .await
        .unwrap();
        for ruta in rutas {
            for usuario in [ADMIN, LECTOR_BAJIO] {
                let respuesta = api.get(ruta, usuario).await;
                assert_error(
                    &respuesta,
                    StatusCode::INTERNAL_SERVER_ERROR,
                    "error_interno",
                    ruta,
                );
                assert_sin_detalles(&respuesta, ruta);
                assert_eq!(respuesta.cabecera(header::CACHE_CONTROL), "no-store");
            }
        }
        sqlx::raw_sql(sqlx::AssertSqlSafe(format!(
            "ALTER TABLE {tabla}_r3 RENAME TO {tabla}"
        )))
        .execute(&pool)
        .await
        .unwrap();
    }
}

#[tokio::test]
async fn r3_sin_postgresql_es_503() {
    // Un pool hacia un puerto sin PostgreSQL: la conexión se rechaza.
    let jwks = JwksLocal::con_la_principal().await;
    let app = router(estado(
        pool_sin_base(),
        jwks.verificador(RelojDePrueba::nuevo()),
    ));
    let api = Api::con_router(app, jwks);
    for ruta in RUTAS {
        let respuesta = api.get(ruta, ADMIN).await;
        assert_error(
            &respuesta,
            StatusCode::SERVICE_UNAVAILABLE,
            "base_no_disponible",
            ruta,
        );
        assert_sin_detalles(&respuesta, ruta);
        assert_eq!(respuesta.cabecera(header::CACHE_CONTROL), "no-store");
    }
}

#[sqlx::test(migrator = "tracker_api::db::MIGRATOR")]
async fn r3_con_el_pool_cerrado_es_503(pool: PgPool) {
    escenario(&pool).await;
    let api = Api::nueva(pool.clone()).await;
    pool.close().await;
    for ruta in RUTAS {
        let respuesta = api.get(ruta, ADMIN).await;
        assert_error(
            &respuesta,
            StatusCode::SERVICE_UNAVAILABLE,
            "base_no_disponible",
            ruta,
        );
        assert_sin_detalles(&respuesta, ruta);
    }
}

// ── R4 ──────────────────────────────────────────────────────────────────

#[sqlx::test(migrator = "tracker_api::db::MIGRATOR")]
async fn r4_instantes_con_el_desfase_de_mexico_fechas_booleanos_y_nulos(pool: PgPool) {
    escenario(&pool).await;
    // Un instante de verano de 2021 (México tenía horario de verano: -05:00),
    // una nota vacía y otra nula. El `updated_at` se fija a mano porque el
    // trigger lo movería a `now()`.
    sqlx::raw_sql(
        "UPDATE viajes SET created_at = '2021-07-01T12:00:00Z', notas = '', \
           updated_at = '2026-12-11T16:30:00Z' WHERE id = 5; \
         UPDATE viajes SET notas = NULL WHERE id = 6;",
    )
    .execute(&pool)
    .await
    .unwrap();
    let api = Api::nueva(pool).await;
    let cuerpo = api
        .ok("/api/v2/viajes?desde=2026-12-11&hasta=2026-12-11", ADMIN)
        .await;
    let viajes = cuerpo["viajes"].as_array().unwrap();
    let viaje = |id: i64| {
        viajes
            .iter()
            .find(|v| v["id"].as_i64() == Some(id))
            .unwrap_or_else(|| panic!("falta el viaje {id}: {cuerpo}"))
    };
    let cinco = viaje(5);
    assert_eq!(cinco["created_at"], "2021-07-01T07:00:00-05:00");
    assert_eq!(cinco["updated_at"], "2026-12-11T10:30:00-06:00");
    assert_eq!(cinco["fecha_inicio"], "2026-12-11");
    assert_eq!(cinco["fecha_fin"], "2026-12-11");
    assert_eq!(cinco["es_multi_dia"], false);
    assert_eq!(cinco["notas"], "");
    assert!(cinco["id"].is_i64() && cinco["total_tramos"].is_i64());
    let tramo = &cinco["tramos"][0];
    assert_eq!(tramo["salida_patio"], "2026-12-11T08:00:00-06:00");
    assert_eq!(tramo.get("descarga_real"), Some(&serde_json::Value::Null));
    assert_eq!(tramo["requiere_regreso_origen"], false);
    assert!(tramo["tramo_numero"].is_i64());

    let seis = viaje(6);
    assert_eq!(seis.get("notas"), Some(&serde_json::Value::Null));
    assert_eq!(seis["es_multi_dia"], true);
    assert_eq!(seis["fecha_fin"], "2026-12-12");
    assert_eq!(seis["tramos"][0]["requiere_regreso_origen"], true);
}
