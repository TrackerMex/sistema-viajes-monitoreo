//! migracion-escritura-monitoreo, R1–R16 y R43. HTTP real contra el router,
//! con la importación de las fotografías de PHP en la base de cada prueba.
#![allow(clippy::expect_used, clippy::unwrap_used)]

mod comun;

use axum::body::{Body, to_bytes};
use axum::http::{Method, Request, header};
use comun::clerk::RespuestaJwks;
use comun::lectura::{
    ADMIN, Api, EDITOR_BAJIO, LECTOR_BAJIO, MONITORISTA, Respuesta, SIN_CLIENTES, escenario,
};
use serde_json::{Value, json};
use sqlx::PgPool;
use tower::ServiceExt;

const RAIZ: &str = "/api/v2/viajes";
const RUTAS: [(Method, &str); 6] = [
    (Method::PATCH, "5/tramos/12/seguimiento"),
    (Method::PUT, "5/tramos/12/gps"),
    (Method::PUT, "5/tramos/12/estado"),
    (Method::PUT, "5/estado"),
    (Method::POST, "5/reaperturas"),
    (Method::POST, "5/notas"),
];

async fn ejecutar(api: &Api, req: Request<Body>) -> Respuesta {
    let (partes, cuerpo) = api.app.clone().oneshot(req).await.unwrap().into_parts();
    Respuesta {
        estado: partes.status,
        cabeceras: partes.headers,
        texto: String::from_utf8(to_bytes(cuerpo, usize::MAX).await.unwrap().to_vec()).unwrap(),
    }
}

fn error(r: &Respuesta, estado: u16, codigo: &str) {
    assert_eq!(r.estado, estado, "{}", r.texto);
    assert_eq!(r.error().0, codigo, "{}", r.texto);
}

async fn preparar(pool: &PgPool, cambios: &'static str) -> Api {
    escenario(pool).await;
    if !cambios.is_empty() {
        sqlx::raw_sql(cambios).execute(pool).await.unwrap();
    }
    sqlx::query("SELECT tracker_cambiar_fase(true, 'prueba de monitoreo')")
        .execute(pool)
        .await
        .unwrap();
    Api::nueva(pool.clone()).await
}

async fn cantidades(pool: &PgPool) -> (i64, i64) {
    sqlx::query_as(
        "SELECT (SELECT count(*) FROM bitacora_eventos),(SELECT count(*) FROM recibos_escritura)",
    )
    .fetch_one(pool)
    .await
    .unwrap()
}

#[sqlx::test(migrator = "tracker_api::db::MIGRATOR")]
async fn r1_r2_r3_autoriza_antes_de_fase_y_cuerpo_incluso_para_el_propio_cliente(pool: PgPool) {
    escenario(&pool).await;
    let api = Api::nueva(pool.clone()).await;
    for (metodo, ruta) in RUTAS {
        let solicitud = || {
            Request::builder()
                .method(metodo.clone())
                .uri(format!("{RAIZ}/{ruta}"))
        };
        let r = ejecutar(&api, solicitud().body(Body::empty()).unwrap()).await;
        error(&r, 401, "sin_sesion");
        for (usuario, mfa, estado, codigo) in [
            (SIN_CLIENTES, true, 403, "sin_acceso"),
            (MONITORISTA, false, 403, "doble_factor_requerido"),
            (ADMIN, false, 403, "doble_factor_requerido"),
            (LECTOR_BAJIO, true, 403, "sin_permiso"),
            (EDITOR_BAJIO, true, 403, "sin_permiso"),
            (MONITORISTA, true, 503, "solo_lectura"),
            (ADMIN, true, 503, "solo_lectura"),
        ] {
            let r = ejecutar(
                &api,
                solicitud()
                    .header(
                        header::AUTHORIZATION,
                        format!("Bearer {}", api.token_de(usuario, mfa)),
                    )
                    .body(Body::from("{"))
                    .unwrap(),
            )
            .await;
            error(&r, estado, codigo);
            if estado == 503 {
                assert_eq!(r.error().1, "La aplicación está en modo de solo lectura.");
            }
        }
    }
    api.ok(&format!("{RAIZ}/5"), ADMIN).await;
    sqlx::query("DELETE FROM capacidad_escritura")
        .execute(&pool)
        .await
        .unwrap();
    let r = api
        .pedir(
            Method::POST,
            &format!("{RAIZ}/5/notas"),
            Some(&api.token_de(ADMIN, true)),
        )
        .await;
    error(&r, 503, "solo_lectura");
    assert_eq!(cantidades(&pool).await, (0, 0));
}

#[sqlx::test(migrator = "tracker_api::db::MIGRATOR")]
async fn r1_no_escribe_si_clerk_no_esta_disponible(pool: PgPool) {
    let api = preparar(&pool, "").await;
    api.jwks.responder(RespuestaJwks::Estado(503));
    let r = api
        .pedir(
            Method::PUT,
            &format!("{RAIZ}/5/estado"),
            Some(&api.token_de(ADMIN, true)),
        )
        .await;
    error(&r, 503, "autenticacion_no_disponible");
    assert_eq!(cantidades(&pool).await, (0, 0));
}

async fn detalle(api: &Api, id: i64) -> Value {
    api.ok(&format!("{RAIZ}/{id}"), MONITORISTA).await["viaje"].take()
}

fn version(v: &Value) -> &str {
    v["version"]
        .as_str()
        .filter(|v| !v.is_empty())
        .expect("versión opaca")
}

fn peticion(
    api: &Api,
    usuario: i64,
    ruta: &str,
    v: &str,
    clave: u64,
    cuerpo: impl Into<Body>,
) -> Request<Body> {
    let metodo = match ruta.rsplit('/').next().unwrap() {
        "seguimiento" => Method::PATCH,
        "notas" | "reaperturas" => Method::POST,
        "estado" | "gps" => Method::PUT,
        otra => panic!("ruta inesperada: {otra}"),
    };
    Request::builder()
        .method(metodo)
        .uri(format!("{RAIZ}/{ruta}"))
        .header(
            header::AUTHORIZATION,
            format!("Bearer {}", api.token_de(usuario, true)),
        )
        .header(header::CONTENT_TYPE, "application/json")
        .header(header::IF_MATCH, format!(r#""{v}""#))
        .header(
            "Idempotency-Key",
            format!("00000000-0000-4000-8000-{clave:012x}"),
        )
        .body(cuerpo.into())
        .unwrap()
}

fn padre(ruta: &str) -> i64 {
    ruta.split('/').next().unwrap().parse().unwrap()
}

async fn enviar(api: &Api, usuario: i64, ruta: &str, datos: Value) -> Respuesta {
    use std::sync::atomic::{AtomicU64, Ordering};
    static CLAVE: AtomicU64 = AtomicU64::new(100);
    let v = detalle(api, padre(ruta)).await;
    ejecutar(
        api,
        peticion(
            api,
            usuario,
            ruta,
            version(&v),
            CLAVE.fetch_add(1, Ordering::Relaxed),
            datos.to_string(),
        ),
    )
    .await
}

async fn guardar(api: &Api, usuario: i64, ruta: &str, datos: Value) -> Value {
    let r = enviar(api, usuario, ruta, datos).await;
    let alta = ruta.ends_with("/notas") || ruta.ends_with("/reaperturas");
    assert_eq!(r.estado, if alta { 201 } else { 200 }, "{ruta} {}", r.texto);
    assert!(r.cabecera(header::CACHE_CONTROL).contains("no-store"));
    let resultado = r.json();
    assert!(resultado["id"].is_i64());
    assert!(resultado["efectos"].is_array());
    assert!(resultado.get("siguiente_tramo_id").is_some());
    assert_eq!(
        version(&resultado),
        version(&detalle(api, padre(ruta)).await)
    );
    resultado
}

fn efecto<'a>(respuesta: &'a Value, entidad: &str, id: i64) -> &'a Value {
    respuesta["efectos"]
        .as_array()
        .unwrap()
        .iter()
        .find(|e| e["entidad"] == entidad && e["entidad_id"] == id && e["accion"].is_string())
        .unwrap_or_else(|| panic!("Falta {entidad} {id} en {respuesta}"))
}

fn gps() -> Value {
    json!({"gps_estado":{"desactivar_puerta":"ok","paro_motor":"pending","boton_panico":"na","motor_puerta":"ok","camara":"pending","ubicacion_correcta":"na"}})
}

const MOTIVO: &str = "Corrección del cierre anticipado";
fn reabrir(ids: &[i64]) -> Value {
    json!({"motivo":MOTIVO,"tramos":ids})
}

#[sqlx::test(migrator = "tracker_api::db::MIGRATOR")]
async fn r4_recurso_ausente_ajeno_al_viaje_o_en_papelera_da_el_mismo_error(pool: PgPool) {
    let api = preparar(&pool, "").await;
    let v = detalle(&api, 6).await;
    let mut previo = None;
    for (ruta, cuerpo) in [
        ("6/tramos/999/seguimiento", json!({"vacio_real":null})),
        ("6/tramos/12/seguimiento", json!({"vacio_real":null})),
        ("6/tramos/16/gps", gps()),
        ("7/tramos/17/estado", json!({"estado":"cancelado"})),
        ("7/notas", json!({"texto":"Prueba"})),
        ("7/reaperturas", reabrir(&[17])),
        ("999/estado", json!({"estado":"cancelado"})),
    ] {
        let r = ejecutar(
            &api,
            peticion(&api, ADMIN, ruta, version(&v), 1, cuerpo.to_string()),
        )
        .await;
        error(&r, 404, "no_encontrado");
        if let Some(e) = previo {
            assert_eq!(r.error(), e);
        }
        previo = Some(r.error());
    }
    assert_eq!(cantidades(&pool).await, (0, 0));
}

#[sqlx::test(migrator = "tracker_api::db::MIGRATOR")]
async fn r2_r5_r7_exige_json_limitado_y_cabeceras_unicas_y_validas(pool: PgPool) {
    let api = preparar(&pool, "").await;
    let v = detalle(&api, 5).await;
    let req = || {
        peticion(
            &api,
            ADMIN,
            "5/notas",
            version(&v),
            1,
            r#"{"texto":"Prueba"}"#,
        )
    };
    for (nombre, mala) in [("if-match", "*"), ("idempotency-key", "texto")] {
        let mut ausente = req();
        ausente.headers_mut().remove(nombre);
        let mut repetida = req();
        let valor = repetida.headers()[nombre].clone();
        repetida.headers_mut().append(nombre, valor);
        let mut invalida = req();
        invalida.headers_mut().insert(nombre, mala.parse().unwrap());
        for solicitud in [ausente, repetida, invalida] {
            error(&ejecutar(&api, solicitud).await, 400, "datos_invalidos");
        }
    }
    let mut tipo = req();
    tipo.headers_mut()
        .insert(header::CONTENT_TYPE, "text/plain".parse().unwrap());
    assert_eq!(ejecutar(&api, tipo).await.estado, 415);
    let mut grande = req();
    *grande.body_mut() = Body::from(format!("{}{}", " ".repeat(65536), r#"{"texto":"A"}"#));
    assert_eq!(ejecutar(&api, grande).await.estado, 413);
    let mut metodo = req();
    *metodo.method_mut() = Method::DELETE;
    assert_eq!(ejecutar(&api, metodo).await.estado, 405);
    for (rol, esperado, codigo) in [
        (EDITOR_BAJIO, 403, "sin_permiso"),
        (LECTOR_BAJIO, 403, "sin_permiso"),
        (ADMIN, 400, "datos_invalidos"),
    ] {
        for cuerpo in [
            "{",
            r#"{"vacio_real":null,"vacio_real":"valor privado"}"#,
            r#"{"salida_patio":"valor privado","operador_monitoreo":"GEO-01"}"#,
        ] {
            let r = ejecutar(
                &api,
                peticion(&api, rol, "5/tramos/12/seguimiento", version(&v), 1, cuerpo),
            )
            .await;
            error(&r, esperado, codigo);
            assert!(!r.texto.contains("valor privado"));
        }
    }
    assert_eq!(cantidades(&pool).await, (0, 0));
}

#[sqlx::test(migrator = "tracker_api::db::MIGRATOR")]
async fn r2_r6_r7_doble_envio_revalida_permisos_y_huella_sin_duplicar_ni_copiar_notas(
    pool: PgPool,
) {
    let api = preparar(&pool, "").await;
    let antes = detalle(&api, 5).await;
    let texto = "Confirmación privada del patio";
    let nota = |ruta, ver: &str, t: &str| {
        peticion(
            &api,
            MONITORISTA,
            ruta,
            ver,
            1,
            json!({"texto":t}).to_string(),
        )
    };
    let original = || nota("5/notas", version(&antes), texto);
    let (a, b) = tokio::join!(ejecutar(&api, original()), ejecutar(&api, original()));
    assert_eq!(a.estado, 201, "{}", a.texto);
    assert_eq!(b.estado, 201, "{}", b.texto);
    assert_eq!(a.json(), b.json());
    let despues = detalle(&api, 5).await;
    assert_ne!(version(&antes), version(&despues));
    let normalizada = ejecutar(
        &api,
        nota("5/notas", version(&antes), &format!(" {texto} ")),
    )
    .await;
    assert_eq!(normalizada.json(), a.json());
    for req in [
        nota("5/notas", version(&antes), "Otra nota"),
        nota("6/notas", version(&antes), texto),
        nota("5/notas", version(&despues), texto),
    ] {
        error(&ejecutar(&api, req).await, 409, "conflicto");
    }
    let recibo: String = sqlx::query_scalar("SELECT resultado::text FROM recibos_escritura")
        .fetch_one(&pool)
        .await
        .unwrap();
    assert!(!recibo.contains(texto));
    sqlx::query("DELETE FROM vinculos_clerk WHERE usuario_id=2")
        .execute(&pool)
        .await
        .unwrap();
    error(&ejecutar(&api, original()).await, 403, "sin_acceso");
    assert_eq!(cantidades(&pool).await, (1, 1));
}

#[sqlx::test(migrator = "tracker_api::db::MIGRATOR")]
async fn r6_r7_dos_actores_con_la_misma_version_solo_confirman_un_cambio(pool: PgPool) {
    let api = preparar(&pool, "").await;
    let v = detalle(&api, 5).await;
    let req = |actor, geo| {
        peticion(
            &api,
            actor,
            "5/tramos/12/seguimiento",
            version(&v),
            1,
            json!({"operador_monitoreo":geo}).to_string(),
        )
    };
    let (a, b) = tokio::join!(
        ejecutar(&api, req(ADMIN, "GEO-01")),
        ejecutar(&api, req(MONITORISTA, "GEO-06"))
    );
    let (ganador, perdedor, geo) = if a.estado == 200 {
        (a, b, "GEO-01")
    } else {
        (b, a, "GEO-06")
    };
    assert_eq!(ganador.estado, 200, "{}", ganador.texto);
    error(&perdedor, 409, "conflicto");
    let despues = detalle(&api, 5).await;
    assert_eq!(despues["tramos"][0]["operador_monitoreo"], geo);
    assert_eq!(version(&ganador.json()), version(&despues));
    assert_ne!(version(&v), version(&despues));
    assert_eq!(cantidades(&pool).await, (1, 1));
}

// La lectura del cuerpo ocurre entre EscrituraNativa y la transacción. Cambiar
// la fase justo ahí evita depender de temporizadores o del orden de las tareas.
#[sqlx::test(migrator = "tracker_api::db::MIGRATOR")]
async fn r3_si_la_fase_cambia_durante_la_peticion_no_hay_recibo_ni_evento(pool: PgPool) {
    use http_body_util::BodyExt;
    use sqlx::Connection;
    let api = preparar(&pool, "").await;
    let antes = detalle(&api, 5).await;
    let opciones = pool.connect_options();
    let cuerpo = Body::from(r#"{"estado":"completado"}"#).map_frame(move |frame| {
        let opciones = opciones.clone();
        std::thread::spawn(move || {
            tokio::runtime::Builder::new_current_thread()
                .enable_all()
                .build()
                .unwrap()
                .block_on(async {
                    let mut conexion = sqlx::PgConnection::connect_with(&opciones).await.unwrap();
                    sqlx::query("SELECT tracker_cambiar_fase(false,'vuelta en prueba')")
                        .execute(&mut conexion)
                        .await
                        .unwrap();
                });
        })
        .join()
        .unwrap();
        frame
    });
    let req = peticion(
        &api,
        ADMIN,
        "5/estado",
        version(&antes),
        1,
        Body::new(cuerpo),
    );
    error(&ejecutar(&api, req).await, 503, "solo_lectura");
    assert_eq!(cantidades(&pool).await, (0, 0));
    assert_eq!(version(&antes), version(&detalle(&api, 5).await));
}

#[sqlx::test(migrator = "tracker_api::db::MIGRATOR")]
async fn r5_r6_r7_fallo_del_segundo_evento_revierte_la_cascada_y_permite_reintento(pool: PgPool) {
    let api = preparar(
        &pool,
        "
        CREATE FUNCTION fallar_segundo_evento() RETURNS trigger LANGUAGE plpgsql AS $$
        BEGIN
          IF EXISTS (SELECT 1 FROM bitacora_eventos WHERE operacion_id = NEW.operacion_id)
          THEN RAISE EXCEPTION 'detalle interno de SQL en prueba';
          END IF;
          RETURN NEW;
        END $$;
        CREATE TRIGGER fallo_de_prueba BEFORE INSERT ON bitacora_eventos
        FOR EACH ROW EXECUTE FUNCTION fallar_segundo_evento();
    ",
    )
    .await;
    let antes = detalle(&api, 5).await;
    let req = || {
        peticion(
            &api,
            ADMIN,
            "5/estado",
            version(&antes),
            1,
            r#"{"estado":"completado"}"#,
        )
    };
    let r = ejecutar(&api, req()).await;
    match r.estado.as_u16() {
        500 => error(&r, 500, "error_interno"),
        _ => error(&r, 503, "base_no_disponible"),
    }
    assert!(!r.texto.contains("detalle interno") && !r.texto.contains("bitacora_eventos"));
    assert_eq!(cantidades(&pool).await, (0, 0));
    assert_eq!(detalle(&api, 5).await, antes);
    sqlx::query("DROP TRIGGER fallo_de_prueba ON bitacora_eventos")
        .execute(&pool)
        .await
        .unwrap();
    let guardado = ejecutar(&api, req()).await;
    assert_eq!(guardado.estado, 200, "{}", guardado.texto);
    assert_eq!(cantidades(&pool).await, (5, 1));
    let datos: (i64, bool) = sqlx::query_as(
        "
        SELECT count(DISTINCT operacion_id), bool_and((
            instante IS NOT NULL AND actor_id=1 AND actor_nombre=(SELECT nombre FROM usuarios WHERE id=1)
            AND cliente_id=2 AND viaje_id=5 AND folio='LB-0202' AND regla_proponente IS NULL
            AND motivo IS NULL AND accion <> ''
            AND CASE WHEN entidad='tramo_catalogo' THEN
                 (despues->>'veces_usada')::int=(antes->>'veces_usada')::int+1
                ELSE antes->>'estado' IN ('pendiente','en_curso') AND despues->>'estado'='completado'
                 AND ((entidad='viaje' AND entidad_id=5 AND tramo_numero IS NULL)
                    OR (entidad='tramo' AND (entidad_id,tramo_numero) IN ((12,1),(13,2))))
                END) IS TRUE)
        FROM bitacora_eventos",
    ).fetch_one(&pool).await.unwrap();
    assert_eq!(datos, (1, true));
}

#[sqlx::test(migrator = "tracker_api::db::MIGRATOR")]
async fn r5_r8_r9_nota_inmutable_aun_en_cierre_paginacion_y_privacidad(pool: PgPool) {
    let api = preparar(&pool, CON_OPERADOR).await;
    for texto in [" ".to_owned(), "ñ".repeat(4001)] {
        error(
            &enviar(&api, MONITORISTA, "5/notas", json!({"texto":texto})).await,
            400,
            "datos_invalidos",
        );
    }
    assert_eq!(cantidades(&pool).await, (0, 0));
    let privada = "Revisar con el turno anterior";
    guardar(
        &api,
        MONITORISTA,
        "5/notas",
        json!({"texto":format!("  {privada}  ")}),
    )
    .await;
    guardar(&api, ADMIN, "5/estado", json!({"estado":"cancelado"})).await;
    guardar(&api, ADMIN, "5/notas", json!({"texto":"ñ".repeat(4000)})).await;
    guardar(&api, MONITORISTA, "5/reaperturas", reabrir(&[12, 13])).await;
    let notas: String = sqlx::query_scalar("SELECT notas FROM viajes WHERE id=5")
        .fetch_one(&pool)
        .await
        .unwrap();
    assert_eq!(notas, "Traslado León - Querétaro");
    // Forzar empate de reloj para comprobar el segundo criterio de orden.
    sqlx::query("UPDATE bitacora_eventos SET instante='2026-12-11 12:00-06'")
        .execute(&pool)
        .await
        .unwrap();
    let viaje = detalle(&api, 5).await;
    let filas = viaje["eventos"]["eventos"].as_array().unwrap();
    assert_eq!(filas.len(), 9);
    assert!(
        filas
            .windows(2)
            .all(|w| w[0]["id"].as_i64().unwrap() > w[1]["id"].as_i64().unwrap())
    );
    let nota = filas.last().unwrap();
    assert_eq!(nota["accion"], "nota_agregada");
    let autor: String = sqlx::query_scalar("SELECT nombre FROM usuarios WHERE id=2")
        .fetch_one(&pool)
        .await
        .unwrap();
    assert_eq!(nota["actor_nombre"], autor);
    assert!(nota["actor_nombre"].is_string() && nota["instante"].is_string());
    assert!(nota["antes"].is_null());
    assert_eq!(nota["despues"]["texto"], privada);
    assert_eq!(
        filas
            .iter()
            .filter(|f| f["accion"] == "nota_agregada")
            .count(),
        2
    );
    let pagina = api
        .ok("/api/v2/viajes/5?pagina_eventos=2&limite_eventos=3", ADMIN)
        .await;
    assert_eq!(
        pagina["viaje"]["eventos"],
        json!({"pagina":2,"limite":3,"total":9,"eventos":&filas[3..6]})
    );
    for metodo in [Method::PATCH, Method::DELETE] {
        let ruta = format!("{RAIZ}/5/notas/{}", nota["id"]);
        let r = api
            .pedir(metodo, &ruta, Some(&api.token_de(ADMIN, true)))
            .await;
        assert!(matches!(r.estado.as_u16(), 404 | 405));
    }
    for usuario in [LECTOR_BAJIO, EDITOR_BAJIO] {
        let resultado = api.ok("/api/v2/viajes/5", usuario).await;
        let v = &resultado["viaje"];
        assert!(v.get("eventos").is_none());
        assert!(!resultado.to_string().contains(privada));
        assert_eq!(v["estado"], viaje["estado"]);
        let t = &v["tramos"][0];
        assert!(t.get("operador_monitoreo").is_none());
        assert_eq!(t["salida_patio_real"], "2026-12-11T08:05:00-06:00");
        let incidencias = t["incidencias"].as_array().unwrap();
        assert!(!incidencias.is_empty());
        for fila in incidencias {
            assert_eq!(fila.as_object().unwrap().len(), 4);
            for campo in ["tipo", "severidad", "fecha", "estado"] {
                assert!(fila.get(campo).is_some());
            }
        }
    }
}

// B y P actualizar_tramo. V2 separa lo programado y el estado de la captura
// para que los operadores no puedan reprogramar un viaje (P1 y P3).
#[sqlx::test(migrator = "tracker_api::db::MIGRATOR")]
async fn r5_r10_r43_fecha_invalida_no_borra_reales_ni_admite_programacion(pool: PgPool) {
    let api = preparar(&pool, "").await;
    let antes = detalle(&api, 5).await;
    for datos in [
        json!({}),
        json!({"estado":"completado"}),
        json!({"_method":"DELETE"}),
        json!({"operador_monitoreo":"GEO-07"}),
        json!({"operador_monitoreo":"GEO-1"}),
        json!({"gps_estado":null}),
        json!({"salida_patio":null}),
        json!({"tramos":[{"salida_carga":null}]}),
        json!({"salida_patio_real":"2026-02-29T15:20:01-06:00"}),
        json!({"salida_patio_real":"2026-01-01T15:20:01"}),
        json!({"salida_patio_real":"2026-01-01T15:20Z"}),
        json!({"salida_patio_real":false}),
        json!({"salida_patio_real":""}),
    ] {
        let r = enviar(&api, MONITORISTA, "5/tramos/12/seguimiento", datos.clone()).await;
        error(&r, 400, "datos_invalidos");
        if let Some(valor) = datos["salida_patio_real"]
            .as_str()
            .filter(|s| !s.is_empty())
        {
            let mensaje = r.error().1;
            assert!(mensaje.contains("salida_patio_real") && !mensaje.contains(valor));
        }
    }
    for ruta in ["5/estado", "5/tramos/12/estado"] {
        error(
            &enviar(&api, ADMIN, ruta, json!({"estado":"extraviado"})).await,
            400,
            "datos_invalidos",
        );
        error(
            &enviar(
                &api,
                ADMIN,
                ruta,
                json!({"estado":"cancelado","motivo":MOTIVO}),
            )
            .await,
            400,
            "datos_invalidos",
        );
    }
    assert_eq!(antes, detalle(&api, 5).await);
    assert_eq!(cantidades(&pool).await, (0, 0));
}

async fn historico(pool: &PgPool) -> String {
    sqlx::query_scalar("SELECT jsonb_agg(s ORDER BY id)::text FROM seguimiento_despacho s")
        .fetch_one(pool)
        .await
        .unwrap()
}

// B actualizar_tramo devuelve GEO anterior. V2 devuelve el valor persistido.
// B guardar_seguimiento también escribía citas e incidencias por folio.
// R10 conserva ese histórico intacto y opera únicamente sobre el tramo.
#[sqlx::test(migrator = "tracker_api::db::MIGRATOR")]
async fn r6_r10_r11_r14_r43_captura_parcial_conserva_omitidos_y_limpia_con_null(pool: PgPool) {
    let api = preparar(&pool, "").await;
    let antes = detalle(&api, 5).await;
    let legado = historico(&pool).await;
    let ruta = "5/tramos/12/seguimiento";
    let datos = json!({"operador_monitoreo":"GEO-04","salida_patio_real":null,"descarga_real":"2026-12-13T01:30:00Z"});
    let r = guardar(&api, MONITORISTA, ruta, datos.clone()).await;
    let valores = &efecto(&r, "tramo", 12)["despues"];
    assert_eq!(valores["operador_monitoreo"], "GEO-04");
    assert_eq!(valores["descarga_real"], "2026-12-12T19:30:00-06:00");
    assert_eq!(valores.get("salida_patio_real"), Some(&Value::Null));
    let despues = detalle(&api, 5).await;
    let t = &despues["tramos"][0];
    for campo in ["operador_monitoreo", "salida_patio_real", "descarga_real"] {
        assert_eq!(t[campo], valores[campo]);
    }
    assert_eq!(t["estado"], "en_curso");
    for campo in [
        "salida_patio",
        "cita_carga",
        "salida_carga",
        "descarga_programada",
        "cita_carga_real",
        "salida_carga_real",
        "gps_estado",
        "gps_timestamp",
        "incidencias",
    ] {
        assert_eq!(t[campo], antes["tramos"][0][campo], "{campo}");
    }
    assert_eq!(antes["tramos"][1], despues["tramos"][1]);
    let mismo = guardar(&api, ADMIN, ruta, datos).await;
    assert_eq!(mismo["efectos"], json!([]));
    assert_eq!(detalle(&api, 5).await, despues);
    guardar(&api,ADMIN,ruta,json!({"cita_carga_real":null,"salida_carga_real":null,"descarga_real":null,"operador_monitoreo":null})).await;
    let limpio = detalle(&api, 5).await;
    assert_eq!(limpio["tramos"][0]["estado"], "pendiente");
    assert_eq!(limpio["tramos"][0]["operador_monitoreo"], Value::Null);
    assert_eq!(limpio["estado"], "planificado");
    assert_eq!(historico(&pool).await, legado);
    assert_eq!(cantidades(&pool).await.0, 3);
}

#[sqlx::test(migrator = "tracker_api::db::MIGRATOR")]
async fn r10_r11_r14_seis_reales_en_varios_dias_avanzan_sin_completar(pool: PgPool) {
    let api = preparar(&pool, "").await;
    let ruta = "6/tramos/14/seguimiento";
    guardar(&api, ADMIN, ruta, json!({"operador_monitoreo":"GEO-01"})).await;
    let inicial = detalle(&api, 6).await;
    assert_eq!(inicial["estado"], "planificado");
    assert_eq!(inicial["tramos"][0]["estado"], "pendiente");
    let seis = json!({
        "salida_patio_real":"2026-12-11T20:05:00-06:00","cita_carga_real":"2026-12-11T21:00:00-06:00",
        "salida_carga_real":"2026-12-11T22:00:00-06:00","descarga_real":"2026-12-12T02:00:00-06:00",
        "vacio_real":"2026-12-12T03:00:00-06:00","regreso_origen_real":"2026-12-13T06:00:00-06:00"
    });
    let guardado = guardar(&api, MONITORISTA, ruta, seis.clone()).await;
    assert_eq!(
        efecto(&guardado, "viaje", 6)["despues"]["estado"],
        "en_curso"
    );
    let v = detalle(&api, 6).await;
    assert_eq!(v["estado"], "en_curso");
    assert_eq!(v["tramos"][0]["estado"], "en_curso");
    let mut borrar = json!({});
    for (campo, hora) in seis.as_object().unwrap() {
        assert_eq!(v["tramos"][0][campo], *hora);
        borrar[campo] = Value::Null;
    }
    guardar(&api, MONITORISTA, ruta, borrar).await;
    assert_eq!(detalle(&api, 6).await["estado"], "planificado");
}

// B guardar_gps usaba la hora de base pero permitía una lista vacía.
// P aceptaba texto libre y la hora del cliente. V2 exige la lista de B
// (key, status, ok) completa, ordenada y con hora del servidor.
#[sqlx::test(migrator = "tracker_api::db::MIGRATOR")]
async fn r5_r11_r12_r43_gps_seis_estados_con_sello_de_servidor_y_sin_avance(pool: PgPool) {
    let api = preparar(&pool, "").await;
    let antes = detalle(&api, 6).await;
    let ruta = "6/tramos/14/gps";
    let mut extra = gps();
    extra["gps_timestamp"] = json!("2020-12-11T12:00:00Z");
    let mut fuera = gps();
    fuera["gps_estado"]["camara"] = json!("validado");
    let mut desconocida = gps();
    desconocida["gps_estado"]
        .as_object_mut()
        .unwrap()
        .remove("camara");
    desconocida["gps_estado"]["camaras"] = json!("ok");
    for invalido in [
        json!({"gps_estado":"texto"}),
        json!({"gps_estado":[]}),
        json!({"gps_estado":{"camara":"na"}}),
        extra,
        fuera,
        desconocida,
    ] {
        error(
            &enviar(&api, ADMIN, ruta, invalido).await,
            400,
            "datos_invalidos",
        );
    }
    let repetido = r#"{"gps_estado":{"desactivar_puerta":"ok","paro_motor":"pending","boton_panico":"na","motor_puerta":"ok","camara":"pending","camara":"ok","ubicacion_correcta":"na"}}"#;
    error(
        &ejecutar(
            &api,
            peticion(&api, MONITORISTA, ruta, version(&antes), 1, repetido),
        )
        .await,
        400,
        "datos_invalidos",
    );
    assert_eq!(cantidades(&pool).await, (0, 0));
    let inicio: String = sqlx::query_scalar("SELECT clock_timestamp()::text")
        .fetch_one(&pool)
        .await
        .unwrap();
    let r = guardar(&api, MONITORISTA, ruta, gps()).await;
    let despues = detalle(&api, 6).await;
    let t = &despues["tramos"][0];
    let lista: Value = serde_json::from_str(t["gps_estado"].as_str().unwrap()).unwrap();
    assert_eq!(
        lista,
        json!([
            {"key":"desactivar_puerta","status":"ok","ok":true},{"key":"paro_motor","status":"pending","ok":false},
            {"key":"boton_panico","status":"na","ok":false},{"key":"motor_puerta","status":"ok","ok":true},
            {"key":"camara","status":"pending","ok":false},{"key":"ubicacion_correcta","status":"na","ok":false}
        ])
    );
    let sellado: bool = sqlx::query_scalar(
        "SELECT gps_timestamp BETWEEN $1::text::timestamptz AND clock_timestamp()
           FROM viaje_tramos WHERE id=14",
    )
    .bind(inicio)
    .fetch_one(&pool)
    .await
    .unwrap();
    assert!(sellado);
    for campo in ["gps_estado", "gps_timestamp"] {
        assert!(t[campo].is_string());
        assert_eq!(efecto(&r, "tramo", 14)["despues"][campo], t[campo]);
    }
    for campo in [
        "salida_patio",
        "cita_carga",
        "salida_carga",
        "descarga_programada",
        "estado",
        "regreso_origen_real",
    ] {
        assert_eq!(t[campo], antes["tramos"][0][campo], "{campo}");
    }
    assert_eq!(despues["estado"], "planificado");
    assert_eq!(cantidades(&pool).await, (1, 1));
}

// Un conductor activo y exclusivo para los casos de reapertura, incluso
// si la fotografía del operador de LB-201 solo trae su nombre de PHP.
const CON_OPERADOR: &str = "
  INSERT INTO operadores (id,cliente_id,nombre,activo) VALUES (91,2,'Operador de prueba',true);
  UPDATE unidades SET operador_id=91, operador='Operador de prueba' WHERE id=3;
";

async fn estado(api: &Api, ruta: &str, nuevo: &str) -> Value {
    guardar(api, MONITORISTA, ruta, json!({"estado":nuevo})).await
}

async fn estados(api: &Api, id: i64, esperado: &str, tramos: &[&str]) {
    let v = detalle(api, id).await;
    assert_eq!(v["estado"], esperado);
    let estados: Vec<_> = v["tramos"]
        .as_array()
        .unwrap()
        .iter()
        .map(|t| t["estado"].as_str().unwrap())
        .collect();
    assert_eq!(estados, tramos);
}

async fn conflicto(api: &Api, ruta: &str, cuerpo: Value) {
    let r = enviar(api, ADMIN, ruta, cuerpo).await;
    error(&r, 409, "conflicto");
}

async fn usos(pool: &PgPool) -> Vec<(String, i64, bool)> {
    sqlx::query_as("SELECT ruta,veces_usada,activo FROM tramos_catalogo WHERE cliente_id=2 AND ruta IN ('LEO-QRO','QRO-LEO') ORDER BY ruta").fetch_all(pool).await.unwrap()
}

// P eliminar_tramo cancelaba también completados. En v2 R13 una vez cerrado
// se exige reapertura antes de volver a editar el seguimiento o su estado.
#[sqlx::test(migrator = "tracker_api::db::MIGRATOR")]
async fn r13_r14_r43_iniciar_regresar_cancelar_ultimo_y_rechazar_edicion_de_cerrados(pool: PgPool) {
    let api = preparar(&pool, "").await;
    conflicto(&api, "5/tramos/12/estado", json!({"estado":"pendiente"})).await;
    for id in ["6/tramos/15", "10/tramos/20"] {
        conflicto(&api, &format!("{id}/estado"), json!({"estado":"cancelado"})).await;
        conflicto(&api, &format!("{id}/gps"), gps()).await;
        conflicto(
            &api,
            &format!("{id}/seguimiento"),
            json!({"vacio_real":null}),
        )
        .await;
    }
    assert_eq!(cantidades(&pool).await, (0, 0));
    let ruta = "6/tramos/14/estado";
    estado(&api, ruta, "en_curso").await;
    estados(&api, 6, "en_curso", &["en_curso", "cancelado"]).await;
    estado(&api, ruta, "pendiente").await;
    estados(&api, 6, "planificado", &["pendiente", "cancelado"]).await;
    estado(&api, ruta, "cancelado").await;
    estados(&api, 6, "cancelado", &["cancelado", "cancelado"]).await;
    conflicto(&api, ruta, json!({"estado":"en_curso"})).await;
    assert_eq!(cantidades(&pool).await, (6, 3));
}

// B completar_tramo devuelve el siguiente y recalcula el viaje. P suma
// el uso de la firma activa. R13 conserva ambos efectos solo al primer cierre.
#[sqlx::test(migrator = "tracker_api::db::MIGRATOR")]
async fn r13_r14_r15_r16_r43_siguiente_una_vez_y_reabrir_completado_en_viaje_abierto(pool: PgPool) {
    let api = preparar(&pool, CON_OPERADOR).await;
    let ruta = "5/tramos/12/estado";
    let primero = estado(&api, ruta, "completado").await;
    assert_eq!(primero["siguiente_tramo_id"], 13);
    assert_eq!(
        efecto(&primero, "tramo", 13)["despues"]["estado"],
        "en_curso"
    );
    estados(&api, 5, "en_curso", &["completado", "en_curso"]).await;
    assert_eq!(
        usos(&pool).await,
        [("LEO-QRO".into(), 6, true), ("QRO-LEO".into(), 2, true)]
    );
    conflicto(&api, ruta, json!({"estado":"completado"})).await;
    conflicto(&api, "5/estado", json!({"estado":"planificado"})).await;
    let antes = detalle(&api, 5).await;
    for ids in [&[12, 13][..], &[12, 14], &[12, 99]] {
        conflicto(&api, "5/reaperturas", reabrir(ids)).await;
    }
    assert_eq!(detalle(&api, 5).await, antes);
    guardar(&api, MONITORISTA, "5/reaperturas", reabrir(&[12])).await;
    estados(&api, 5, "en_curso", &["en_curso", "en_curso"]).await;
    let cierre = estado(&api, "5/estado", "completado").await;
    assert_eq!(cierre["siguiente_tramo_id"], Value::Null);
    estados(&api, 5, "completado", &["completado", "completado"]).await;
    assert_eq!(
        usos(&pool).await,
        [("LEO-QRO".into(), 6, true), ("QRO-LEO".into(), 3, true)]
    );
    let cerrado = detalle(&api, 5).await;
    let mismo = estado(&api, "5/estado", "completado").await;
    assert_eq!(mismo["efectos"], json!([]));
    assert_eq!(detalle(&api, 5).await, cerrado);
    guardar(
        &api,
        ADMIN,
        "5/reaperturas",
        json!({"motivo":"á".repeat(500),"tramos":[12,13]}),
    )
    .await;
    estados(&api, 5, "en_curso", &["en_curso", "en_curso"]).await;
    estado(&api, "5/estado", "completado").await;
    assert_eq!(
        usos(&pool).await,
        [("LEO-QRO".into(), 6, true), ("QRO-LEO".into(), 3, true)]
    );
}

// B podía activar la papelera y P ignoraba otro en curso y reactivaba firmas
// ocultas. V2 preserva esos tres límites y elige por número, no por id.
#[sqlx::test(migrator = "tracker_api::db::MIGRATOR")]
async fn r13_r14_r43_omite_papelera_activas_y_rutas_ocultas(pool: PgPool) {
    let api = preparar(
        &pool,
        "
        UPDATE tramos_catalogo SET activo=false WHERE cliente_id=2 AND ruta='LEO-QRO';
        UPDATE viaje_tramos SET estado='en_curso' WHERE id=13;
        INSERT INTO viaje_tramos(id,viaje_id,tramo_numero) VALUES
            (91,5,3),(92,6,5),(93,6,4);
    ",
    )
    .await;
    let a = estado(&api, "5/tramos/12/estado", "completado").await;
    assert_eq!(a["siguiente_tramo_id"], Value::Null);
    estados(
        &api,
        5,
        "en_curso",
        &["completado", "en_curso", "pendiente"],
    )
    .await;
    assert_eq!(usos(&pool).await[0], ("LEO-QRO".into(), 5, false));
    let b = estado(&api, "6/tramos/14/estado", "completado").await;
    assert_eq!(b["siguiente_tramo_id"], 93);
    estados(
        &api,
        6,
        "en_curso",
        &["completado", "cancelado", "en_curso", "pendiente"],
    )
    .await;
    let papelera: String = sqlx::query_scalar("SELECT estado::text FROM viaje_tramos WHERE id=16")
        .fetch_one(&pool)
        .await
        .unwrap();
    assert_eq!(papelera, "pendiente");
    estado(&api, "6/tramos/93/estado", "cancelado").await;
    estados(
        &api,
        6,
        "en_curso",
        &["completado", "cancelado", "cancelado", "pendiente"],
    )
    .await;
}

// B cambiar_estado_viaje respeta cerrados y P eliminar_viaje los sobrescribe.
// R15 conserva el cierre previo e impide tocar papelera desde la cascada.
#[sqlx::test(migrator = "tracker_api::db::MIGRATOR")]
async fn r14_r15_r43_cascada_solo_sobre_abiertos_sin_inventar_reales(pool: PgPool) {
    let api = preparar(&pool, "").await;
    let tramos = detalle(&api, 6).await["tramos"].take();
    estado(&api, "6/estado", "en_curso").await;
    assert_eq!(detalle(&api, 6).await["tramos"], tramos);
    estado(&api, "6/estado", "planificado").await;
    estados(&api, 6, "planificado", &["pendiente", "cancelado"]).await;
    estado(&api, "6/estado", "completado").await;
    estados(&api, 6, "completado", &["completado", "cancelado"]).await;
    let papelera: String = sqlx::query_scalar("SELECT estado::text FROM viaje_tramos WHERE id=16")
        .fetch_one(&pool)
        .await
        .unwrap();
    assert_eq!(papelera, "pendiente");
    for destino in ["en_curso", "planificado", "cancelado"] {
        conflicto(&api, "6/estado", json!({"estado":destino})).await;
    }
    conflicto(&api, "5/estado", json!({"estado":"planificado"})).await;
    estado(&api, "5/tramos/12/estado", "completado").await;
    estado(&api, "5/estado", "cancelado").await;
    estados(&api, 5, "cancelado", &["completado", "cancelado"]).await;
    conflicto(&api, "5/estado", json!({"estado":"en_curso"})).await;
}

#[sqlx::test(migrator = "tracker_api::db::MIGRATOR")]
async fn r14_r15_viaje_aun_abierto_con_todo_completado_no_admite_cancelacion(pool: PgPool) {
    let api = preparar(
        &pool,
        "UPDATE viaje_tramos SET estado='completado' WHERE viaje_id=5",
    )
    .await;
    conflicto(&api, "5/estado", json!({"estado":"cancelado"})).await;
    assert_eq!(cantidades(&pool).await, (0, 0));
}

// B reabrir_viaje solo permitía admin. R16 habilita también al monitorista,
// mantiene la distinción con/sin reales y registra cada selección y su motivo.
#[sqlx::test(migrator = "tracker_api::db::MIGRATOR")]
async fn r5_r6_r14_r16_r43_reabre_cancelados_con_y_sin_reales_y_deja_historial(pool: PgPool) {
    let api = preparar(&pool, CON_OPERADOR).await;
    estado(&api, "5/estado", "cancelado").await;
    let antes = detalle(&api, 5).await;
    for invalido in [
        reabrir(&[]),
        reabrir(&[12, 12]),
        json!({"motivo":"á".repeat(9),"tramos":[12]}),
        json!({"motivo":"á".repeat(501),"tramos":[12]}),
        json!({"motivo":MOTIVO}),
        json!({"tramos":[12]}),
    ] {
        error(
            &enviar(&api, ADMIN, "5/reaperturas", invalido).await,
            400,
            "datos_invalidos",
        );
    }
    assert_eq!(antes, detalle(&api, 5).await);
    assert_eq!(cantidades(&pool).await, (3, 1));
    let r = guardar(&api, MONITORISTA, "5/reaperturas", reabrir(&[12, 13])).await;
    estados(&api, 5, "en_curso", &["en_curso", "pendiente"]).await;
    let despues = detalle(&api, 5).await;
    assert_eq!(
        despues["tramos"][0]["salida_patio_real"],
        antes["tramos"][0]["salida_patio_real"]
    );
    let historial: (i64, i64, String, String, String) = sqlx::query_as(
        "
      SELECT id,usuario_id,estado_previo,motivo,tramo_ids FROM viaje_reaperturas WHERE viaje_id=5
    ",
    )
    .fetch_one(&pool)
    .await
    .unwrap();
    assert_eq!(r["id"], historial.0);
    assert_eq!(historial.1, MONITORISTA);
    assert_eq!(historial.2, "cancelado");
    assert_eq!(historial.3, MOTIVO);
    assert_eq!(
        serde_json::from_str::<Value>(&historial.4).unwrap(),
        json!([12, 13])
    );
    let evento = despues["eventos"]["eventos"]
        .as_array()
        .unwrap()
        .iter()
        .find(|e| e["entidad"] == "reapertura")
        .unwrap();
    assert!(evento["antes"].is_null());
    assert_eq!(evento["motivo"], MOTIVO);
    assert_eq!(cantidades(&pool).await, (7, 2));
}

#[sqlx::test(migrator = "tracker_api::db::MIGRATOR")]
async fn r14_r16_sin_seleccion_solo_si_cancelado_conserva_tramos_no_cancelados(pool: PgPool) {
    let api = preparar(&pool, CON_OPERADOR).await;
    conflicto(&api, "6/reaperturas", reabrir(&[15])).await;
    estado(&api, "5/tramos/12/estado", "completado").await;
    estado(&api, "5/estado", "cancelado").await;
    guardar(
        &api,
        ADMIN,
        "5/reaperturas",
        json!({"motivo":"1234567890","tramos":[]}),
    )
    .await;
    estados(&api, 5, "completado", &["completado", "cancelado"]).await;
}
