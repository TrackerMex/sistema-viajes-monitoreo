//! Conversación de un viaje (mensajes-viaje, R1–R4 y R9): contrato, permisos,
//! aislamiento, reintentos, fase y mensajes de una regla.

#![allow(clippy::unwrap_used)]

mod comun;

use axum::http::{Method, header};
use comun::administracion::{Con, comprobar, contar, enviar_crudo, rechazada, sql};
use comun::enlaces::{DE_BAJIO, DEL_NORTE, OTRO_DE_BAJIO, preparar};
use comun::lectura::{
    ADMIN, Api, BAJIO, EDITOR_BAJIO, LECTOR_BAJIO, LECTOR_DOS_CLIENTES, LECTOR_NORTE, MONITORISTA,
    NORTE, Respuesta, SIN_CLIENTES,
};
use serde_json::{Value, json};
use sqlx::{PgPool, Postgres, Transaction};
use tracker_api::casos::mensajes::publicar_aviso_regla::{AvisoDeRegla, publicar_aviso_regla};
use tracker_api::db::sesion::{TransaccionDeUsuario, transaccion_de_usuario};
use tracker_api::domain::roles::{Rol, Usuario};
use tracker_api::error::AppError;

const CAMPANA: &str = "/api/v2/notificaciones/mensajes";
const MARCAR_LEIDA: &str = "/api/v2/notificaciones/mensajes/marcar-leida";
const MARCAR_TODAS: &str = "/api/v2/notificaciones/mensajes/marcar-todas";

fn mensajes(viaje: i64) -> String {
    format!("/api/v2/viajes/{viaje}/mensajes")
}

fn avisos(viaje: i64) -> String {
    format!("/api/v2/viajes/{viaje}/avisos-operador")
}

/// Un mensaje escrito directo en la base, sin evento, con la hora indicada.
async fn escribir(pool: &PgPool, viaje: i64, origen: &str, cuerpo: &str, hora: &str) -> i64 {
    sqlx::query_scalar(
        "INSERT INTO viaje_mensajes (viaje_id, cliente_id, autor_id, autor_nombre, origen, cuerpo, \
                                     regla_proponente, created_at) \
         SELECT id, cliente_id, CASE WHEN $2 = 'regla' THEN NULL ELSE 1 END, 'Autor de prueba', \
                $2, $3, CASE WHEN $2 = 'regla' THEN 'cita-vencida' END, $4::text::timestamptz \
           FROM viajes WHERE id = $1 RETURNING id",
    )
    .bind(viaje)
    .bind(origen)
    .bind(cuerpo)
    .bind(hora)
    .fetch_one(pool)
    .await
    .unwrap()
}

/// Los textos de una lista de mensajes, en su orden.
fn textos(respuesta: &Value) -> Vec<&str> {
    respuesta["mensajes"]
        .as_array()
        .unwrap()
        .iter()
        .map(|mensaje| mensaje["cuerpo"].as_str().unwrap())
        .collect()
}

fn campos(valor: &Value) -> Vec<&str> {
    let mut campos: Vec<&str> = valor
        .as_object()
        .unwrap()
        .keys()
        .map(String::as_str)
        .collect();
    campos.sort_unstable();
    campos
}

// ── R1 ──────────────────────────────────────────────────────────────────

#[sqlx::test(migrator = "tracker_api::db::MIGRATOR")]
async fn r1_todas_las_rutas_piden_sesion_y_nunca_se_guardan_en_cache(pool: PgPool) {
    let api = preparar(&pool).await;
    let rutas = [
        (Method::GET, mensajes(DE_BAJIO)),
        (Method::POST, mensajes(DE_BAJIO)),
        (Method::POST, avisos(DE_BAJIO)),
        (Method::GET, CAMPANA.to_owned()),
        (Method::POST, MARCAR_LEIDA.to_owned()),
        (Method::POST, MARCAR_TODAS.to_owned()),
    ];
    for (metodo, ruta) in rutas {
        let sin_acceso = api.token_de(SIN_CLIENTES, true);
        let sin_segundo_factor = api.token_de(MONITORISTA, false);
        for (token, estado, codigo) in [
            (None, 401, "sin_sesion"),
            (Some(&sin_acceso), 403, "sin_acceso"),
            (Some(&sin_segundo_factor), 403, "doble_factor_requerido"),
        ] {
            let respuesta = api
                .pedir(metodo.clone(), &ruta, token.map(String::as_str))
                .await;
            rechazada(&respuesta, estado, codigo);
            assert_eq!(
                respuesta.cabecera(header::CACHE_CONTROL),
                "no-store",
                "{ruta}"
            );
        }
    }
}

// ── R2 ──────────────────────────────────────────────────────────────────

#[sqlx::test(migrator = "tracker_api::db::MIGRATOR")]
async fn r2_la_conversacion_trae_sus_campos_exactos_en_orden(pool: PgPool) {
    let api = preparar(&pool).await;
    // El segundo se guardó antes que el primero: manda la hora, y a la misma
    // hora, el id.
    escribir(&pool, DE_BAJIO, "cliente", "tres", "2026-12-11T18:00:00Z").await;
    escribir(&pool, DE_BAJIO, "monitoreo", "uno", "2026-12-11T17:00:00Z").await;
    escribir(&pool, DE_BAJIO, "regla", "cuatro", "2026-12-11T18:00:00Z").await;
    escribir(&pool, DE_BAJIO, "cliente", "dos", "2026-12-11T17:30:00Z").await;
    escribir(&pool, DEL_NORTE, "cliente", "ajeno", "2026-12-11T17:30:00Z").await;

    for usuario in [
        ADMIN,
        MONITORISTA,
        EDITOR_BAJIO,
        LECTOR_BAJIO,
        LECTOR_DOS_CLIENTES,
    ] {
        let respuesta = api.get(&mensajes(DE_BAJIO), usuario).await;
        let lista = comprobar(&respuesta, 200);
        assert_eq!(respuesta.cabecera(header::CACHE_CONTROL), "no-store");
        assert_eq!(
            campos(&lista),
            ["hay_anteriores", "limite", "mensajes", "total"]
        );
        assert_eq!(textos(&lista), ["uno", "dos", "tres", "cuatro"]);
        assert_eq!(lista["total"], 4);
        assert_eq!(lista["limite"], 50);
        assert_eq!(lista["hay_anteriores"], false);
        let regla = &lista["mensajes"][3];
        assert_eq!(
            campos(regla),
            [
                "autor_nombre",
                "created_at",
                "cuerpo",
                "id",
                "origen",
                "regla_proponente",
                "viaje_id"
            ]
        );
        assert_eq!(regla["viaje_id"], DE_BAJIO);
        assert_eq!(regla["origen"], "regla");
        assert_eq!(regla["regla_proponente"], "cita-vencida");
        assert_eq!(regla["created_at"], "2026-12-11T12:00:00-06:00");
        assert_eq!(lista["mensajes"][0]["regla_proponente"], Value::Null);
    }

    let vacia = api.ok(&mensajes(OTRO_DE_BAJIO), EDITOR_BAJIO).await;
    assert_eq!(
        vacia,
        json!({"mensajes": [], "total": 0, "hay_anteriores": false, "limite": 50})
    );
}

#[sqlx::test(migrator = "tracker_api::db::MIGRATOR")]
async fn r2_abre_en_lo_mas_reciente_y_antes_de_va_hacia_atras(pool: PgPool) {
    let api = preparar(&pool).await;
    // Los cinco a la misma hora: el corte no puede depender solo de ella.
    for texto in ["a", "b", "c", "d", "e"] {
        escribir(&pool, DE_BAJIO, "cliente", texto, "2026-12-11T18:00:00Z").await;
    }
    let ruta = mensajes(DE_BAJIO);
    let ultimos = api.ok(&format!("{ruta}?limite=2"), LECTOR_BAJIO).await;
    assert_eq!(textos(&ultimos), ["d", "e"]);
    assert_eq!(ultimos["total"], 5);
    assert_eq!(ultimos["limite"], 2);
    assert_eq!(ultimos["hay_anteriores"], true);

    let antes_de = |lista: &Value| lista["mensajes"][0]["id"].as_i64().unwrap();
    let medios = api
        .ok(
            &format!("{ruta}?limite=2&antes_de={}", antes_de(&ultimos)),
            LECTOR_BAJIO,
        )
        .await;
    assert_eq!(textos(&medios), ["b", "c"]);
    assert_eq!(medios["total"], 5);
    assert_eq!(medios["hay_anteriores"], true);
    let primeros = api
        .ok(
            &format!("{ruta}?limite=2&antes_de={}", antes_de(&medios)),
            LECTOR_BAJIO,
        )
        .await;
    assert_eq!(textos(&primeros), ["a"]);
    assert_eq!(primeros["hay_anteriores"], false);
    let nada = api
        .ok(
            &format!("{ruta}?antes_de={}", antes_de(&primeros)),
            LECTOR_BAJIO,
        )
        .await;
    assert_eq!(textos(&nada), [""; 0]);
    assert_eq!(nada["hay_anteriores"], false);
}

#[sqlx::test(migrator = "tracker_api::db::MIGRATOR")]
async fn r2_un_parametro_invalido_o_un_mensaje_de_otro_viaje_da_400(pool: PgPool) {
    let api = preparar(&pool).await;
    let propio = escribir(&pool, DE_BAJIO, "cliente", "a", "2026-12-11T18:00:00Z").await;
    let ajeno = escribir(&pool, DEL_NORTE, "cliente", "b", "2026-12-11T18:00:00Z").await;
    let del_otro = escribir(&pool, OTRO_DE_BAJIO, "cliente", "c", "2026-12-11T18:00:00Z").await;
    let ruta = mensajes(DE_BAJIO);
    comprobar(
        &api.get(&format!("{ruta}?limite=100&antes_de={propio}"), ADMIN)
            .await,
        200,
    );
    for consulta in [
        "limite=0".to_owned(),
        "limite=101".to_owned(),
        "pagina=1".to_owned(),
        "antes_de=0".to_owned(),
        "antes_de=999999".to_owned(),
        format!("antes_de={ajeno}"),
        format!("antes_de={del_otro}"),
    ] {
        for usuario in [ADMIN, LECTOR_BAJIO] {
            let respuesta = api.get(&format!("{ruta}?{consulta}"), usuario).await;
            rechazada(&respuesta, 400, "datos_invalidos");
        }
    }
    // El 400 no dice si ese mensaje existe en otro viaje.
    let error = |id: i64| {
        let (api, ruta) = (&api, &ruta);
        async move {
            api.get(&format!("{ruta}?antes_de={id}"), LECTOR_BAJIO)
                .await
                .error()
        }
    };
    assert_eq!(error(ajeno).await, error(999_999).await);
}

/// Los viajes que un usuario no puede ver: uno ajeno si es cliente, uno en la
/// papelera, uno sin unidad activa y uno que no existe.
async fn no_visibles(pool: &PgPool, usuario: i64) -> Vec<String> {
    sql(
        pool,
        "UPDATE viajes SET eliminado_at = now() WHERE id = 6; \
         UPDATE unidades SET activo = false \
          WHERE id = (SELECT unidad_id FROM viajes WHERE id = 11);",
    )
    .await;
    let mut viajes: Vec<String> = ["6", "11", "999999", "0", "abc", "9223372036854775808"]
        .map(str::to_owned)
        .to_vec();
    if [EDITOR_BAJIO, LECTOR_BAJIO].contains(&usuario) {
        viajes.push(DEL_NORTE.to_string());
    }
    if usuario == LECTOR_NORTE {
        viajes.push(DE_BAJIO.to_string());
    }
    viajes
}

#[sqlx::test(migrator = "tracker_api::db::MIGRATOR")]
async fn r2_un_viaje_que_no_se_ve_da_siempre_el_mismo_404(pool: PgPool) {
    let api = preparar(&pool).await;
    for viaje in [DE_BAJIO, OTRO_DE_BAJIO, DEL_NORTE, 11] {
        escribir(&pool, viaje, "cliente", "secreto", "2026-12-11T18:00:00Z").await;
    }
    for usuario in [ADMIN, MONITORISTA, EDITOR_BAJIO, LECTOR_BAJIO, LECTOR_NORTE] {
        for viaje in no_visibles(&pool, usuario).await {
            let respuesta = api
                .get(&format!("/api/v2/viajes/{viaje}/mensajes"), usuario)
                .await;
            rechazada(&respuesta, 404, "no_encontrado");
            assert_eq!(
                respuesta.json(),
                json!({"error": {"code": "no_encontrado", "message": "No encontramos ese viaje."}}),
                "{usuario} {viaje}"
            );
        }
    }
}

// ── R3 ──────────────────────────────────────────────────────────────────

async fn post(api: &Api, usuario: i64, ruta: &str, con: Con<'_>, cuerpo: Value) -> Respuesta {
    enviar_crudo(api, usuario, Method::POST, ruta, con, cuerpo.to_string()).await
}

async fn enviar(api: &Api, usuario: i64, viaje: i64, clave: u32, texto: &str) -> Respuesta {
    let cuerpo = json!({ "cuerpo": texto });
    post(api, usuario, &mensajes(viaje), Con::Clave(clave), cuerpo).await
}

const MENSAJES: &str = "SELECT count(*) FROM viaje_mensajes";
const EVENTOS: &str = "SELECT count(*) FROM bitacora_eventos";
const RECIBOS: &str = "SELECT count(*) FROM recibos_escritura";

/// No quedó ningún mensaje, evento ni recibo.
async fn nada_guardado(pool: &PgPool) {
    for consulta in [MENSAJES, EVENTOS, RECIBOS] {
        assert_eq!(contar(pool, consulta).await, 0, "{consulta}");
    }
}

/// Todo lo que guardan la bitácora y los recibos, como texto.
async fn rastro(pool: &PgPool) -> String {
    sqlx::query_scalar(
        "SELECT coalesce((SELECT string_agg(to_jsonb(e)::text, ' ') FROM bitacora_eventos e), '') \
             || coalesce((SELECT string_agg(to_jsonb(r)::text, ' ') FROM recibos_escritura r), '')",
    )
    .fetch_one(pool)
    .await
    .unwrap()
}

async fn fase(pool: &PgPool, encendida: bool) {
    sqlx::query("SELECT tracker_cambiar_fase($1, 'prueba de mensajes')")
        .bind(encendida)
        .execute(pool)
        .await
        .unwrap();
}

#[sqlx::test(migrator = "tracker_api::db::MIGRATOR")]
async fn r3_los_cuatro_roles_envian_con_su_origen_y_dejan_un_evento(pool: PgPool) {
    let api = preparar(&pool).await;
    for (clave, usuario, origen) in [
        (1, ADMIN, "monitoreo"),
        (2, MONITORISTA, "monitoreo"),
        (3, EDITOR_BAJIO, "cliente"),
        (4, LECTOR_BAJIO, "cliente"),
        (5, LECTOR_DOS_CLIENTES, "cliente"),
    ] {
        let texto = format!("Mensaje reservado de {usuario}\n<b>ñ</b>");
        let respuesta = enviar(&api, usuario, DE_BAJIO, clave, &format!("  {texto}\t\n")).await;
        let mensaje = comprobar(&respuesta, 201);
        assert_eq!(respuesta.cabecera(header::CACHE_CONTROL), "no-store");
        let nombre: String = sqlx::query_scalar("SELECT nombre FROM usuarios WHERE id = $1")
            .bind(usuario)
            .fetch_one(&pool)
            .await
            .unwrap();
        assert_eq!(mensaje["cuerpo"], texto);
        assert_eq!(mensaje["origen"], origen);
        assert_eq!(mensaje["autor_nombre"], nombre);
        assert_eq!(mensaje["viaje_id"], DE_BAJIO);
        assert_eq!(mensaje["regla_proponente"], Value::Null);
        // Es el mismo objeto que después da la lectura.
        let lista = api.ok(&mensajes(DE_BAJIO), usuario).await;
        assert_eq!(lista["mensajes"].as_array().unwrap().last(), Some(&mensaje));

        let evento: Value = sqlx::query_scalar(
            "SELECT jsonb_build_object('accion', accion, 'entidad', entidad, 'actor', actor_id, \
                        'nombre', actor_nombre, 'viaje', viaje_id, 'cliente', cliente_id, \
                        'folio', folio, 'antes', antes, 'despues', despues, \
                        'regla', regla_proponente) \
               FROM bitacora_eventos WHERE entidad_id = $1",
        )
        .bind(mensaje["id"].as_i64())
        .fetch_one(&pool)
        .await
        .unwrap();
        assert_eq!(
            evento,
            json!({"accion": "mensaje_enviado", "entidad": "mensaje", "actor": usuario,
                "nombre": nombre, "viaje": DE_BAJIO, "cliente": BAJIO, "folio": "LB-0202",
                "antes": null, "despues": {"origen": origen}, "regla": null})
        );
    }
    assert_eq!(contar(&pool, MENSAJES).await, 5);
    assert_eq!(contar(&pool, EVENTOS).await, 5);
    assert!(!rastro(&pool).await.contains("reservado"));
}

#[sqlx::test(migrator = "tracker_api::db::MIGRATOR")]
async fn r3_el_cuerpo_lleva_de_1_a_2000_caracteres_y_ningun_campo_mas(pool: PgPool) {
    let api = preparar(&pool).await;
    let ruta = mensajes(DE_BAJIO);
    for cuerpo in [
        json!({}),
        json!({"cuerpo": ""}),
        json!({"cuerpo": " \n\t "}),
        json!({"cuerpo": "ñ".repeat(2001)}),
        json!({"cuerpo": "a\0b"}),
        json!({"cuerpo": null}),
        json!({"cuerpo": 5}),
        json!({"cuerpo": ["hola"]}),
        json!({"cuerpo": "hola", "origen": "monitoreo"}),
        json!({"mensaje": "hola"}),
        json!(["hola"]),
    ] {
        let respuesta = post(&api, EDITOR_BAJIO, &ruta, Con::Clave(1), cuerpo.clone()).await;
        assert_eq!(respuesta.estado, 400, "{cuerpo}");
        rechazada(&respuesta, 400, "datos_invalidos");
    }
    let sin_clave = post(&api, EDITOR_BAJIO, &ruta, Con::Nada, json!({"cuerpo": "a"})).await;
    rechazada(&sin_clave, 400, "datos_invalidos");
    nada_guardado(&pool).await;

    // El tope cuenta caracteres, no bytes, y sin los espacios de los lados.
    let largo = "ñ".repeat(2000);
    let enviado = enviar(&api, EDITOR_BAJIO, DE_BAJIO, 2, &format!("  {largo}  ")).await;
    assert_eq!(comprobar(&enviado, 201)["cuerpo"], largo);
}

#[sqlx::test(migrator = "tracker_api::db::MIGRATOR")]
async fn r3_un_viaje_que_no_se_ve_da_el_mismo_404_sin_guardar_nada(pool: PgPool) {
    let api = preparar(&pool).await;
    for usuario in [MONITORISTA, EDITOR_BAJIO, LECTOR_BAJIO, LECTOR_NORTE] {
        for viaje in no_visibles(&pool, usuario).await {
            let ruta = format!("/api/v2/viajes/{viaje}/mensajes");
            // También con un cuerpo inválido: no se distingue de uno ajeno.
            for cuerpo in [json!({"cuerpo": "hola"}), json!({"cuerpo": ""})] {
                let respuesta = post(&api, usuario, &ruta, Con::Clave(1), cuerpo).await;
                assert_eq!(respuesta.estado, 404, "{usuario} {viaje}");
                assert_eq!(
                    respuesta.error(),
                    (
                        "no_encontrado".to_owned(),
                        "No encontramos ese viaje.".to_owned()
                    )
                );
            }
        }
    }
    nada_guardado(&pool).await;
}

/// El orden de R3 es fase, viaje y cuerpo. Un viaje ajeno y uno que no existe
/// contestan igual aunque el envío esté mal, y el cuerpo no se llega a leer.
#[sqlx::test(migrator = "tracker_api::db::MIGRATOR")]
async fn r3_r6_el_viaje_se_comprueba_antes_que_el_contenido(pool: PgPool) {
    let api = preparar(&pool).await;
    let grande = format!(r#"{{"cuerpo":"{}"}}"#, "a".repeat(70_000));
    let casos = [
        (Con::Clave(1), "{}", 400, "datos_invalidos"),
        (Con::Clave(1), r#"{"cuerpo":"#, 400, "datos_invalidos"),
        (Con::Nada, r#"{"cuerpo":"a"}"#, 400, "datos_invalidos"),
        (
            Con::Clave(1),
            grande.as_str(),
            413,
            "cuerpo_demasiado_grande",
        ),
    ];
    for (usuario, ruta_de, ajeno) in [
        (LECTOR_BAJIO, mensajes as fn(i64) -> String, DEL_NORTE),
        (MONITORISTA, avisos, 999_998),
    ] {
        for (con, cuerpo, estado, codigo) in casos {
            for viaje in [ajeno, 999_999] {
                let ruta = ruta_de(viaje);
                let cuerpo = cuerpo.to_owned();
                let respuesta = enviar_crudo(&api, usuario, Method::POST, &ruta, con, cuerpo).await;
                rechazada(&respuesta, 404, "no_encontrado");
            }
            // Con el viaje a la vista, cada error es el suyo.
            let (ruta, cuerpo) = (ruta_de(DE_BAJIO), cuerpo.to_owned());
            let respuesta = enviar_crudo(&api, usuario, Method::POST, &ruta, con, cuerpo).await;
            rechazada(&respuesta, estado, codigo);
        }
    }
    nada_guardado(&pool).await;
}

#[sqlx::test(migrator = "tracker_api::db::MIGRATOR")]
async fn r3_en_convivencia_responde_solo_lectura_antes_que_el_cuerpo(pool: PgPool) {
    let api = preparar(&pool).await;
    escribir(&pool, DE_BAJIO, "cliente", "previo", "2026-12-11T18:00:00Z").await;
    fase(&pool, false).await;
    for usuario in [MONITORISTA, EDITOR_BAJIO, LECTOR_BAJIO] {
        for (con, cuerpo) in [
            (Con::Clave(1), json!({"cuerpo": "hola"})),
            (Con::Clave(1), json!({"cuerpo": ""})),
            (Con::Nada, json!([])),
        ] {
            let respuesta = post(&api, usuario, &mensajes(DE_BAJIO), con, cuerpo).await;
            rechazada(&respuesta, 503, "solo_lectura");
            assert_eq!(
                respuesta.error().1,
                "La aplicación está en modo de solo lectura."
            );
        }
        // Leer la conversación no depende de la fase.
        let lista = api.ok(&mensajes(DE_BAJIO), usuario).await;
        assert_eq!(textos(&lista), ["previo"]);
    }
    assert_eq!(contar(&pool, MENSAJES).await, 1);
    assert_eq!(contar(&pool, EVENTOS).await, 0);
}

#[sqlx::test(migrator = "tracker_api::db::MIGRATOR")]
async fn r3_repetir_la_clave_devuelve_el_mismo_mensaje_sin_duplicarlo(pool: PgPool) {
    let api = preparar(&pool).await;
    for (n, usuario) in [(1, MONITORISTA), (2, EDITOR_BAJIO), (3, LECTOR_BAJIO)] {
        let primero = comprobar(&enviar(&api, usuario, DE_BAJIO, 1, "hola").await, 201);
        // Un reintento manda el mismo texto; los espacios de los lados no cuentan.
        for texto in ["hola", " hola "] {
            let repetido = comprobar(&enviar(&api, usuario, DE_BAJIO, 1, texto).await, 201);
            assert_eq!(repetido, primero);
        }
        // La misma clave con otro texto o en otro viaje.
        for (viaje, texto) in [(DE_BAJIO, "adiós"), (OTRO_DE_BAJIO, "hola")] {
            let otro = enviar(&api, usuario, viaje, 1, texto).await;
            rechazada(&otro, 409, "conflicto");
            assert_eq!(
                otro.error().1,
                "Ese envío ya se usó con otros datos. Vuelve a capturarlo."
            );
        }
        assert_eq!(contar(&pool, MENSAJES).await, n);
        assert_eq!(contar(&pool, EVENTOS).await, n);
        assert_eq!(contar(&pool, RECIBOS).await, n);
    }
    // Otra clave con el mismo texto sí es otro mensaje.
    comprobar(&enviar(&api, LECTOR_BAJIO, DE_BAJIO, 2, "hola").await, 201);
    assert_eq!(contar(&pool, MENSAJES).await, 4);
}

#[sqlx::test(migrator = "tracker_api::db::MIGRATOR")]
async fn r3_envios_simultaneos_con_la_misma_clave_dejan_un_mensaje(pool: PgPool) {
    let api = preparar(&pool).await;
    let (a, b, c) = tokio::join!(
        enviar(&api, LECTOR_BAJIO, DE_BAJIO, 1, "hola"),
        enviar(&api, LECTOR_BAJIO, DE_BAJIO, 1, "hola"),
        enviar(&api, LECTOR_BAJIO, DE_BAJIO, 1, "hola"),
    );
    let a = comprobar(&a, 201);
    assert_eq!(a, comprobar(&b, 201));
    assert_eq!(a, comprobar(&c, 201));
    assert_eq!(contar(&pool, MENSAJES).await, 1);
    assert_eq!(contar(&pool, EVENTOS).await, 1);
}

#[sqlx::test(migrator = "tracker_api::db::MIGRATOR")]
async fn r3_un_reintento_no_recupera_un_mensaje_de_un_cliente_que_ya_no_es_suyo(pool: PgPool) {
    let api = preparar(&pool).await;
    let envio = || enviar(&api, LECTOR_DOS_CLIENTES, DE_BAJIO, 1, "hola");
    comprobar(&envio().await, 201);
    sql(
        &pool,
        "DELETE FROM usuario_clientes WHERE usuario_id = 3 AND cliente_id = 2",
    )
    .await;
    rechazada(&envio().await, 404, "no_encontrado");
    assert_eq!(contar(&pool, MENSAJES).await, 1);
}

/// Si falla el evento, se revierten también el mensaje y el recibo.
#[sqlx::test(migrator = "tracker_api::db::MIGRATOR")]
async fn r3_sin_evento_no_queda_el_mensaje(pool: PgPool) {
    let api = preparar(&pool).await;
    sql(
        &pool,
        "ALTER TABLE bitacora_eventos ADD CONSTRAINT ck_falla_de_prueba CHECK (false)",
    )
    .await;
    for usuario in [MONITORISTA, LECTOR_BAJIO] {
        let respuesta = enviar(&api, usuario, DE_BAJIO, 1, "hola").await;
        rechazada(&respuesta, 500, "error_interno");
    }
    nada_guardado(&pool).await;
}

/// Un mensaje no es un cambio del viaje: no vence la versión de quien tiene
/// abierto un formulario en monitoreo.
#[sqlx::test(migrator = "tracker_api::db::MIGRATOR")]
async fn r3_un_mensaje_no_cambia_la_version_del_viaje(pool: PgPool) {
    let api = preparar(&pool).await;
    let detalle = format!("/api/v2/viajes/{DE_BAJIO}");
    let version = |detalle: &Value| detalle.pointer("/viaje/version").cloned();
    let antes = version(&api.ok(&detalle, MONITORISTA).await);
    assert!(antes.as_ref().is_some_and(Value::is_string), "{antes:?}");
    comprobar(&enviar(&api, LECTOR_BAJIO, DE_BAJIO, 1, "hola").await, 201);
    assert_eq!(version(&api.ok(&detalle, MONITORISTA).await), antes);
}

/// Espera a que alguna petición quede detenida en un bloqueo asesor.
async fn esperar_bloqueo(pool: &PgPool) {
    for _ in 0..400 {
        let espera: bool = sqlx::query_scalar(
            "SELECT EXISTS (SELECT FROM pg_locks WHERE locktype = 'advisory' AND NOT granted \
                AND database = (SELECT oid FROM pg_database WHERE datname = current_database()))",
        )
        .fetch_one(pool)
        .await
        .unwrap();
        if espera {
            return;
        }
        tokio::time::sleep(std::time::Duration::from_millis(25)).await;
    }
    panic!("la petición no esperó el bloqueo");
}

/// Envía `peticion` con `clave` bloqueada, aplica `cambio` mientras espera y
/// devuelve su respuesta.
async fn durante(
    pool: &PgPool,
    clave: &str,
    cambio: &'static str,
    peticion: impl Future<Output = Respuesta>,
) -> Respuesta {
    let mut bloqueo = pool.begin().await.unwrap();
    sqlx::query("SELECT pg_advisory_xact_lock(hashtextextended($1, 0))")
        .bind(clave)
        .execute(&mut *bloqueo)
        .await
        .unwrap();
    let cambiar = async {
        esperar_bloqueo(pool).await;
        sql(pool, cambio).await;
        bloqueo.commit().await.unwrap();
    };
    tokio::join!(peticion, cambiar).0
}

#[sqlx::test(migrator = "tracker_api::db::MIGRATOR")]
async fn r3_perder_el_acceso_antes_de_escribir_da_403(pool: PgPool) {
    let api = preparar(&pool).await;
    let respuesta = durante(
        &pool,
        "viaje:5",
        "UPDATE decisiones_rol SET rol = 'cliente_editor' WHERE usuario_id = 2; \
         INSERT INTO usuario_clientes (usuario_id, cliente_id) VALUES (2, 2) \
             ON CONFLICT DO NOTHING",
        enviar(&api, MONITORISTA, DE_BAJIO, 1, "hola"),
    )
    .await;
    rechazada(&respuesta, 403, "sin_permiso");
    let respuesta = durante(
        &pool,
        "viaje:5",
        "UPDATE usuarios SET activo = false WHERE id = 5",
        enviar(&api, EDITOR_BAJIO, DE_BAJIO, 1, "hola"),
    )
    .await;
    rechazada(&respuesta, 403, "sin_acceso");
    nada_guardado(&pool).await;
}

/// Entre la comprobación y cada escritura la única defensa es la RLS: su
/// rechazo también es un 403 y no deja nada a medias.
#[sqlx::test(migrator = "tracker_api::db::MIGRATOR")]
async fn r3_perder_el_acceso_mientras_escribe_da_403(pool: PgPool) {
    let api = preparar(&pool).await;
    sql(
        &pool,
        "CREATE FUNCTION esperar_en_la_prueba() RETURNS trigger LANGUAGE plpgsql AS $$ \
         BEGIN \
             PERFORM pg_advisory_xact_lock(hashtextextended('prueba', 0)); \
             RETURN NEW; \
         END $$",
    )
    .await;
    // Antes del mensaje, entre el mensaje y el evento, y entre el evento y el
    // recibo.
    for (momento, usuario, disparador, cambio, arreglo) in [
        (
            "antes del mensaje",
            LECTOR_BAJIO,
            "CREATE TRIGGER espera BEFORE INSERT ON viaje_mensajes \
                FOR EACH ROW EXECUTE FUNCTION esperar_en_la_prueba()",
            "DELETE FROM usuario_clientes WHERE usuario_id = 4",
            "DROP TRIGGER espera ON viaje_mensajes; \
             INSERT INTO usuario_clientes (usuario_id, cliente_id) VALUES (4, 2)",
        ),
        (
            "antes del evento",
            MONITORISTA,
            "CREATE TRIGGER espera AFTER INSERT ON viaje_mensajes \
                FOR EACH ROW EXECUTE FUNCTION esperar_en_la_prueba()",
            "UPDATE usuarios SET activo = false WHERE id = 2",
            "DROP TRIGGER espera ON viaje_mensajes; \
             UPDATE usuarios SET activo = true WHERE id = 2",
        ),
        (
            "antes del recibo",
            EDITOR_BAJIO,
            "CREATE TRIGGER espera AFTER INSERT ON bitacora_eventos \
                FOR EACH ROW EXECUTE FUNCTION esperar_en_la_prueba()",
            "UPDATE usuarios SET activo = false WHERE id = 5",
            "DROP TRIGGER espera ON bitacora_eventos; \
             UPDATE usuarios SET activo = true WHERE id = 5",
        ),
    ] {
        sql(&pool, disparador).await;
        let envio = enviar(&api, usuario, DE_BAJIO, 1, "hola");
        let respuesta = durante(&pool, "prueba", cambio, envio).await;
        assert_eq!(respuesta.estado, 403, "{momento}: {}", respuesta.texto);
        rechazada(&respuesta, 403, "sin_permiso");
        nada_guardado(&pool).await;
        sql(&pool, arreglo).await;
    }
    // Con todo en su lugar, los tres pueden enviar.
    for usuario in [LECTOR_BAJIO, MONITORISTA, EDITOR_BAJIO] {
        comprobar(&enviar(&api, usuario, DE_BAJIO, 1, "hola").await, 201);
    }
}

/// El acceso se pierde entre la comprobación y el mensaje: la petición espera
/// al leer su recibo, con el viaje ya comprobado.
#[sqlx::test(migrator = "tracker_api::db::MIGRATOR")]
async fn r3_perder_el_acceso_tras_la_comprobacion_da_403(pool: PgPool) {
    let api = preparar(&pool).await;
    for (usuario, cambio) in [
        (
            LECTOR_BAJIO,
            "DELETE FROM usuario_clientes WHERE usuario_id = 4",
        ),
        (
            MONITORISTA,
            "UPDATE usuarios SET activo = false WHERE id = 2",
        ),
    ] {
        let mut bloqueo = pool.begin().await.unwrap();
        sqlx::query("LOCK TABLE recibos_escritura IN ACCESS EXCLUSIVE MODE")
            .execute(&mut *bloqueo)
            .await
            .unwrap();
        let cambiar = async {
            for _ in 0..400 {
                let esperan = contar(
                    &pool,
                    "SELECT count(*) FROM pg_stat_activity \
                      WHERE datname = current_database() AND wait_event_type = 'Lock'",
                )
                .await;
                if esperan > 0 {
                    sql(&pool, cambio).await;
                    bloqueo.commit().await.unwrap();
                    return;
                }
                tokio::time::sleep(std::time::Duration::from_millis(25)).await;
            }
            panic!("la petición no esperó su recibo");
        };
        let (respuesta, ()) = tokio::join!(enviar(&api, usuario, DE_BAJIO, 1, "hola"), cambiar);
        assert_eq!(respuesta.estado, 403, "{usuario}: {}", respuesta.texto);
        rechazada(&respuesta, 403, "sin_permiso");
        nada_guardado(&pool).await;
    }
}

// ── R4 y aislamiento con SQL directo ────────────────────────────────────

#[sqlx::test(migrator = "tracker_api::db::MIGRATOR")]
async fn r4_los_demas_metodos_dan_405_con_sus_metodos_permitidos(pool: PgPool) {
    let api = preparar(&pool).await;
    let sesion = api.token_de(ADMIN, true);
    for (ruta, permitidos) in [
        (mensajes(DE_BAJIO), "GET, POST"),
        (avisos(DE_BAJIO), "POST"),
        (CAMPANA.to_owned(), "GET"),
        (MARCAR_LEIDA.to_owned(), "POST"),
        (MARCAR_TODAS.to_owned(), "POST"),
    ] {
        for metodo in [
            Method::GET,
            Method::HEAD,
            Method::POST,
            Method::PUT,
            Method::PATCH,
            Method::DELETE,
        ] {
            if permitidos.split(", ").any(|uno| uno == metodo.as_str()) {
                continue;
            }
            let cabeza = metodo == Method::HEAD;
            let respuesta = api.pedir(metodo, &ruta, Some(&sesion)).await;
            assert_eq!(respuesta.estado, 405, "{ruta}");
            assert_eq!(respuesta.cabecera(header::ALLOW), permitidos, "{ruta}");
            assert_eq!(respuesta.cabecera(header::CACHE_CONTROL), "no-store");
            if !cabeza {
                rechazada(&respuesta, 405, "metodo_no_permitido");
            }
        }
    }
}

/// Una transacción como `tracker_app` de un usuario del escenario.
async fn como(pool: &PgPool, usuario: i64) -> TransaccionDeUsuario {
    let (rol, clientes) = match usuario {
        ADMIN => (Rol::Admin, vec![]),
        MONITORISTA => (Rol::Monitorista, vec![]),
        EDITOR_BAJIO => (Rol::ClienteEditor, vec![BAJIO]),
        LECTOR_BAJIO => (Rol::ClienteLector, vec![BAJIO]),
        _ => (Rol::ClienteLector, vec![NORTE]),
    };
    let usuario = Usuario {
        id: usuario,
        rol,
        clientes,
    };
    transaccion_de_usuario(pool, &usuario).await.unwrap()
}

/// El SQLSTATE de una sentencia que tiene que fallar como `usuario`.
async fn falla(pool: &PgPool, usuario: i64, sentencia: &str) -> String {
    let mut tx = como(pool, usuario).await;
    let hecho = sqlx::query(sqlx::AssertSqlSafe(sentencia.to_owned()))
        .execute(tx.conexion())
        .await;
    assert!(hecho.is_err(), "{usuario} pudo: {sentencia}");
    hecho
        .unwrap_err()
        .as_database_error()
        .and_then(|base| base.code())
        .unwrap_or_default()
        .into_owned()
}

#[sqlx::test(migrator = "tracker_api::db::MIGRATOR")]
async fn r4_la_base_no_deja_editar_ni_borrar_un_mensaje_ni_a_un_admin(pool: PgPool) {
    preparar(&pool).await;
    escribir(&pool, DE_BAJIO, "monitoreo", "a", "2026-12-11T18:00:00Z").await;
    for usuario in [ADMIN, MONITORISTA, EDITOR_BAJIO, LECTOR_BAJIO] {
        for sentencia in [
            "UPDATE viaje_mensajes SET cuerpo = 'b'",
            "UPDATE viaje_mensajes SET created_at = now()",
            "DELETE FROM viaje_mensajes",
            "TRUNCATE viaje_mensajes",
        ] {
            assert_eq!(
                falla(&pool, usuario, sentencia).await,
                "42501",
                "{usuario}: {sentencia}"
            );
        }
    }
    let cuerpo: String = sqlx::query_scalar("SELECT cuerpo FROM viaje_mensajes")
        .fetch_one(&pool)
        .await
        .unwrap();
    assert_eq!(cuerpo, "a");
}

#[sqlx::test(migrator = "tracker_api::db::MIGRATOR")]
async fn r2_rls_aisla_la_conversacion_sin_ningun_filtro(pool: PgPool) {
    preparar(&pool).await;
    for (viaje, texto) in [
        (DE_BAJIO, "bajio"),
        (OTRO_DE_BAJIO, "papelera"),
        (DEL_NORTE, "norte"),
    ] {
        escribir(&pool, viaje, "monitoreo", texto, "2026-12-11T18:00:00Z").await;
    }
    sql(
        &pool,
        "UPDATE viajes SET eliminado_at = now() WHERE id = 6; \
         INSERT INTO viaje_mensajes (viaje_id, cliente_id, autor_id, autor_nombre, origen, cuerpo) \
         VALUES (9, 2, 1, 'Otro', 'monitoreo', 'cliente que no es el del viaje')",
    )
    .await;
    for (usuario, esperados) in [
        (EDITOR_BAJIO, vec!["bajio"]),
        (LECTOR_BAJIO, vec!["bajio"]),
        (LECTOR_NORTE, vec!["norte"]),
    ] {
        let mut tx = como(&pool, usuario).await;
        let vistos: Vec<String> =
            sqlx::query_scalar("SELECT cuerpo FROM viaje_mensajes ORDER BY id")
                .fetch_all(tx.conexion())
                .await
                .unwrap();
        assert_eq!(vistos, esperados, "usuario {usuario}");
    }
    // Sin usuario en la sesión no se ve nada.
    let mut tx = pool.begin().await.unwrap();
    sqlx::query("SET LOCAL ROLE tracker_app")
        .execute(&mut *tx)
        .await
        .unwrap();
    let vistos: i64 = sqlx::query_scalar(MENSAJES)
        .fetch_one(&mut *tx)
        .await
        .unwrap();
    assert_eq!(vistos, 0);
}

/// Un alta directa de mensaje. Sin `RETURNING`: fallaría por la política de
/// lectura y no por la de alta.
fn alta(viaje: i64, cliente: i64, autor: i64, origen: &str) -> String {
    format!(
        "INSERT INTO viaje_mensajes (viaje_id, cliente_id, autor_id, autor_nombre, origen, cuerpo) \
         VALUES ({viaje}, {cliente}, {autor}, \
                 (SELECT nombre FROM usuarios WHERE id = tracker_usuario_actual()), \
                 '{origen}', 'x')"
    )
}

/// La política de los mensajes no depende de la de los viajes.
#[sqlx::test(migrator = "tracker_api::db::MIGRATOR")]
async fn r2_rls_de_los_mensajes_aisla_por_si_sola(pool: PgPool) {
    preparar(&pool).await;
    for viaje in [DE_BAJIO, DEL_NORTE] {
        escribir(&pool, viaje, "monitoreo", "m", "2026-12-11T18:00:00Z").await;
    }
    sql(&pool, "ALTER TABLE viajes DISABLE ROW LEVEL SECURITY").await;
    for (usuario, propio) in [(LECTOR_BAJIO, DE_BAJIO), (LECTOR_NORTE, DEL_NORTE)] {
        let mut tx = como(&pool, usuario).await;
        let vistos: Vec<i64> = sqlx::query_scalar("SELECT viaje_id FROM viaje_mensajes")
            .fetch_all(tx.conexion())
            .await
            .unwrap();
        assert_eq!(vistos, [propio], "{usuario}");
    }
}

#[sqlx::test(migrator = "tracker_api::db::MIGRATOR")]
async fn r3_rls_fija_autor_origen_viaje_y_fase_de_un_mensaje(pool: PgPool) {
    preparar(&pool).await;
    sql(&pool, "UPDATE viajes SET eliminado_at = now() WHERE id = 6").await;
    for (usuario, sentencia) in [
        // Viaje de otro cliente, también si dice ser del propio.
        (
            EDITOR_BAJIO,
            alta(DEL_NORTE, NORTE, EDITOR_BAJIO, "cliente"),
        ),
        (
            EDITOR_BAJIO,
            alta(DEL_NORTE, BAJIO, EDITOR_BAJIO, "cliente"),
        ),
        (
            LECTOR_BAJIO,
            alta(DEL_NORTE, BAJIO, LECTOR_BAJIO, "cliente"),
        ),
        // En la papelera, inexistente o con otro cliente.
        (
            LECTOR_BAJIO,
            alta(OTRO_DE_BAJIO, BAJIO, LECTOR_BAJIO, "cliente"),
        ),
        (
            MONITORISTA,
            alta(OTRO_DE_BAJIO, BAJIO, MONITORISTA, "monitoreo"),
        ),
        (MONITORISTA, alta(999_999, BAJIO, MONITORISTA, "monitoreo")),
        (MONITORISTA, alta(DE_BAJIO, NORTE, MONITORISTA, "monitoreo")),
        // En nombre de otra persona o de la otra parte.
        (EDITOR_BAJIO, alta(DE_BAJIO, BAJIO, LECTOR_BAJIO, "cliente")),
        (
            EDITOR_BAJIO,
            alta(DE_BAJIO, BAJIO, EDITOR_BAJIO, "monitoreo"),
        ),
        (MONITORISTA, alta(DE_BAJIO, BAJIO, MONITORISTA, "cliente")),
        (ADMIN, alta(DE_BAJIO, BAJIO, ADMIN, "regla")),
        // Con otro nombre, con otra hora o firmando como una regla.
        (
            EDITOR_BAJIO,
            "INSERT INTO viaje_mensajes (viaje_id, cliente_id, autor_id, autor_nombre, origen, \
                                         cuerpo) VALUES (5, 2, 5, 'Otro nombre', 'cliente', 'x')"
                .to_owned(),
        ),
        (
            ADMIN,
            "INSERT INTO viaje_mensajes (viaje_id, created_at) VALUES (5, now())".to_owned(),
        ),
        (
            ADMIN,
            "INSERT INTO viaje_mensajes (viaje_id, regla_proponente) VALUES (5, 'r')".to_owned(),
        ),
    ] {
        assert_eq!(
            falla(&pool, usuario, &sentencia).await,
            "42501",
            "{usuario}: {sentencia}"
        );
    }
    // Lo propio sí entra, y con la escritura apagada deja de entrar.
    let propias = [
        (ADMIN, alta(DE_BAJIO, BAJIO, ADMIN, "monitoreo")),
        (
            MONITORISTA,
            alta(DEL_NORTE, NORTE, MONITORISTA, "monitoreo"),
        ),
        (EDITOR_BAJIO, alta(DE_BAJIO, BAJIO, EDITOR_BAJIO, "cliente")),
        (LECTOR_BAJIO, alta(DE_BAJIO, BAJIO, LECTOR_BAJIO, "cliente")),
    ];
    for (usuario, sentencia) in &propias {
        let mut tx = como(&pool, *usuario).await;
        sqlx::query(sqlx::AssertSqlSafe(sentencia.clone()))
            .execute(tx.conexion())
            .await
            .unwrap();
    }
    fase(&pool, false).await;
    for (usuario, sentencia) in &propias {
        assert_eq!(falla(&pool, *usuario, sentencia).await, "42501");
    }
}

/// Un evento directo de un mensaje.
fn evento(mensaje: i64, actor: i64, viaje: i64, cliente: i64, despues: &str) -> String {
    format!(
        "INSERT INTO bitacora_eventos (operacion_id, actor_id, actor_nombre, accion, entidad, \
                                       entidad_id, cliente_id, viaje_id, folio, despues) \
         VALUES (gen_random_uuid(), {actor}, \
                 (SELECT nombre FROM usuarios WHERE id = tracker_usuario_actual()), \
                 'mensaje_enviado', 'mensaje', {mensaje}, {cliente}, {viaje}, \
                 (SELECT folio FROM viajes WHERE id = {viaje}), {despues})"
    )
}

#[sqlx::test(migrator = "tracker_api::db::MIGRATOR")]
async fn r3_un_evento_solo_puede_ser_de_un_mensaje_propio_y_sin_su_texto(pool: PgPool) {
    let api = preparar(&pool).await;
    let propio = comprobar(&enviar(&api, LECTOR_BAJIO, DE_BAJIO, 1, "a").await, 201);
    let propio = propio["id"].as_i64().unwrap();
    let ajeno = comprobar(&enviar(&api, LECTOR_NORTE, DEL_NORTE, 1, "b").await, 201);
    let ajeno = ajeno["id"].as_i64().unwrap();
    let cliente = r#"'{"origen": "cliente"}'"#;
    let monitoreo = r#"'{"origen": "monitoreo"}'"#;
    for (usuario, sentencia) in [
        (
            LECTOR_BAJIO,
            evento(ajeno, LECTOR_BAJIO, DEL_NORTE, NORTE, cliente),
        ),
        (
            LECTOR_BAJIO,
            evento(ajeno, LECTOR_BAJIO, DE_BAJIO, BAJIO, cliente),
        ),
        (
            LECTOR_BAJIO,
            evento(propio, LECTOR_BAJIO, OTRO_DE_BAJIO, BAJIO, cliente),
        ),
        (
            LECTOR_BAJIO,
            evento(propio, EDITOR_BAJIO, DE_BAJIO, BAJIO, cliente),
        ),
        (
            LECTOR_BAJIO,
            evento(propio, LECTOR_BAJIO, DE_BAJIO, BAJIO, monitoreo),
        ),
        // Ni otro cliente ni monitoreo firman el mensaje de alguien más.
        (
            EDITOR_BAJIO,
            evento(propio, EDITOR_BAJIO, DE_BAJIO, BAJIO, cliente),
        ),
        (
            MONITORISTA,
            evento(propio, MONITORISTA, DE_BAJIO, BAJIO, cliente),
        ),
    ] {
        assert_eq!(
            falla(&pool, usuario, &sentencia).await,
            "42501",
            "{usuario}: {sentencia}"
        );
    }
    // La restricción de la tabla cierra los campos, también para el dueño.
    for despues in [
        "NULL",
        "'{}'",
        r#"'{"origen": "cliente", "cuerpo": "a"}'"#,
        r#"'{"origen": "regla"}'"#,
        r#"'{"origen": "otro"}'"#,
    ] {
        let sentencia = evento(propio, LECTOR_BAJIO, DE_BAJIO, BAJIO, despues);
        let hecho = sqlx::query(sqlx::AssertSqlSafe(
            sentencia.replace("tracker_usuario_actual()", "4"),
        ))
        .execute(&pool)
        .await;
        assert!(hecho.is_err(), "entró: {despues}");
        let error = hecho.unwrap_err();
        let codigo = error.as_database_error().and_then(|base| base.code());
        assert_eq!(codigo.as_deref(), Some("23514"), "{despues}");
    }
    // El propio y completo sí entra.
    let mut tx = como(&pool, LECTOR_BAJIO).await;
    let sentencia = evento(propio, LECTOR_BAJIO, DE_BAJIO, BAJIO, cliente);
    sqlx::query(sqlx::AssertSqlSafe(sentencia))
        .execute(tx.conexion())
        .await
        .unwrap();
}

/// Un rol cliente no ve los recibos de otro ni los de un rol que ya no tiene.
#[sqlx::test(migrator = "tracker_api::db::MIGRATOR")]
async fn r3_rls_de_los_recibos_de_un_lector(pool: PgPool) {
    let api = preparar(&pool).await;
    for usuario in [LECTOR_BAJIO, EDITOR_BAJIO, MONITORISTA] {
        comprobar(&enviar(&api, usuario, DE_BAJIO, 1, "hola").await, 201);
    }
    let visibles = |usuario| {
        let pool = &pool;
        async move {
            let mut tx = como(pool, usuario).await;
            sqlx::query_scalar::<_, i64>("SELECT actor_id FROM recibos_escritura ORDER BY 1")
                .fetch_all(tx.conexion())
                .await
                .unwrap()
        }
    };
    assert_eq!(visibles(LECTOR_BAJIO).await, [LECTOR_BAJIO]);
    assert_eq!(visibles(LECTOR_NORTE).await, [0_i64; 0]);
    let recibo = |actor: i64, cliente: &str| {
        format!(
            "INSERT INTO recibos_escritura (actor_id, cliente_id, clave, huella, estado, resultado) \
             VALUES ({actor}, {cliente}, gen_random_uuid(), 'h', 201, '{{}}')"
        )
    };
    for (actor, cliente) in [
        (LECTOR_BAJIO, "1"),
        (LECTOR_BAJIO, "NULL"),
        (EDITOR_BAJIO, "2"),
    ] {
        assert_eq!(
            falla(&pool, LECTOR_BAJIO, &recibo(actor, cliente)).await,
            "42501"
        );
    }
    sql(
        &pool,
        "INSERT INTO decisiones_rol (usuario_id, rol, rol_legacy_al_decidir, decidido_por) \
         VALUES (4, 'cliente_editor', 'lector', 'Prueba')",
    )
    .await;
    assert_eq!(visibles(LECTOR_BAJIO).await, [0_i64; 0]);
}

// ── R9 ──────────────────────────────────────────────────────────────────

const TEXTO_DE_REGLA: &str = "La cita de carga de las 08:00 está en riesgo.";

fn aviso_de_regla(viaje: i64) -> AvisoDeRegla<'static> {
    AvisoDeRegla {
        viaje,
        regla: "cita-en-riesgo",
        nombre: "Cita de carga en riesgo",
        cuerpo: TEXTO_DE_REGLA,
    }
}

/// La transacción del motor: la conexión del pool con el rol de servicio.
async fn de_servicio(pool: &PgPool) -> Transaction<'static, Postgres> {
    let mut tx = pool.begin().await.unwrap();
    sqlx::query("SET LOCAL ROLE tracker_servicio")
        .execute(&mut *tx)
        .await
        .unwrap();
    tx
}

#[sqlx::test(migrator = "tracker_api::db::MIGRATOR")]
async fn r9_una_regla_publica_su_mensaje_con_su_evento(pool: PgPool) {
    let api = preparar(&pool).await;
    let mut tx = de_servicio(&pool).await;
    let id = publicar_aviso_regla(&mut tx, &aviso_de_regla(DE_BAJIO))
        .await
        .unwrap();
    // No confirma por su cuenta: hasta que el motor lo hace, nadie lo ve.
    assert_eq!(contar(&pool, MENSAJES).await, 0);
    tx.commit().await.unwrap();

    for usuario in [EDITOR_BAJIO, LECTOR_BAJIO, MONITORISTA] {
        let lista = api.ok(&mensajes(DE_BAJIO), usuario).await;
        let mensaje = &lista["mensajes"][0];
        assert_eq!(mensaje["id"], id);
        assert_eq!(mensaje["origen"], "regla");
        assert_eq!(mensaje["autor_nombre"], "Cita de carga en riesgo");
        assert_eq!(mensaje["regla_proponente"], "cita-en-riesgo");
        assert_eq!(mensaje["cuerpo"], TEXTO_DE_REGLA);
    }
    let evento: Value = sqlx::query_scalar(
        "SELECT jsonb_build_object('accion', accion, 'entidad', entidad, 'id', entidad_id, \
                    'actor', actor_id, 'nombre', actor_nombre, 'viaje', viaje_id, \
                    'cliente', cliente_id, 'folio', folio, 'antes', antes, 'despues', despues, \
                    'regla', regla_proponente) \
           FROM bitacora_eventos",
    )
    .fetch_one(&pool)
    .await
    .unwrap();
    assert_eq!(
        evento,
        json!({"accion": "mensaje_enviado", "entidad": "mensaje", "id": id, "actor": null,
            "nombre": "Cita de carga en riesgo", "viaje": DE_BAJIO, "cliente": BAJIO,
            "folio": "LB-0202", "antes": null, "despues": {"origen": "regla"},
            "regla": "cita-en-riesgo"})
    );
    assert!(!rastro(&pool).await.contains("08:00"));
}

/// Es aviso para el cliente del viaje y para nadie más (R7).
#[sqlx::test(migrator = "tracker_api::db::MIGRATOR")]
async fn r9_el_mensaje_de_una_regla_avisa_al_cliente(pool: PgPool) {
    let api = preparar(&pool).await;
    let mut tx = de_servicio(&pool).await;
    publicar_aviso_regla(&mut tx, &aviso_de_regla(DE_BAJIO))
        .await
        .unwrap();
    tx.commit().await.unwrap();
    for (usuario, no_leidos) in [
        (EDITOR_BAJIO, 1),
        (LECTOR_BAJIO, 1),
        (LECTOR_NORTE, 0),
        (MONITORISTA, 0),
    ] {
        let campana = api.ok(CAMPANA, usuario).await;
        assert_eq!(campana["no_leidos"], no_leidos, "usuario {usuario}");
    }
}

#[sqlx::test(migrator = "tracker_api::db::MIGRATOR")]
async fn r9_si_el_motor_revierte_no_queda_nada(pool: PgPool) {
    preparar(&pool).await;
    let mut tx = de_servicio(&pool).await;
    publicar_aviso_regla(&mut tx, &aviso_de_regla(DE_BAJIO))
        .await
        .unwrap();
    tx.rollback().await.unwrap();
    nada_guardado(&pool).await;
}

#[sqlx::test(migrator = "tracker_api::db::MIGRATOR")]
async fn r9_rechaza_textos_invalidos_viajes_ocultos_y_la_convivencia(pool: PgPool) {
    preparar(&pool).await;
    sql(
        &pool,
        "UPDATE viajes SET eliminado_at = now() WHERE id = 6; \
         UPDATE unidades SET activo = false \
          WHERE id = (SELECT unidad_id FROM viajes WHERE id = 11);",
    )
    .await;
    for viaje in [OTRO_DE_BAJIO, 11, 999_999] {
        let mut tx = de_servicio(&pool).await;
        let error = publicar_aviso_regla(&mut tx, &aviso_de_regla(viaje)).await;
        assert_eq!(error, Err(AppError::NoEncontrado), "{viaje}");
        tx.commit().await.unwrap();
    }
    let largo = "ñ".repeat(2001);
    let bueno = aviso_de_regla(DE_BAJIO);
    for (aviso, campo) in [
        (
            AvisoDeRegla {
                cuerpo: " ",
                ..bueno
            },
            "cuerpo",
        ),
        (
            AvisoDeRegla {
                cuerpo: &largo,
                ..bueno
            },
            "cuerpo",
        ),
        (
            AvisoDeRegla {
                cuerpo: "a\0b",
                ..bueno
            },
            "cuerpo",
        ),
        (
            AvisoDeRegla {
                regla: "a\0b",
                ..bueno
            },
            "regla",
        ),
        (
            AvisoDeRegla {
                nombre: "a\0b",
                ..bueno
            },
            "nombre",
        ),
        (
            AvisoDeRegla {
                regla: " ",
                ..bueno
            },
            "regla",
        ),
        (
            AvisoDeRegla {
                nombre: "",
                ..bueno
            },
            "nombre",
        ),
    ] {
        let mut tx = de_servicio(&pool).await;
        match publicar_aviso_regla(&mut tx, &aviso).await {
            Err(AppError::Invalido { parametro, .. }) => assert_eq!(parametro, campo),
            otro => panic!("{campo}: {otro:?}"),
        }
    }
    fase(&pool, false).await;
    let mut tx = de_servicio(&pool).await;
    assert_eq!(
        publicar_aviso_regla(&mut tx, &bueno).await,
        Err(AppError::SoloLectura)
    );
    drop(tx);
    // La función tampoco escribe si alguien se salta el caso de uso.
    let mut tx = de_servicio(&pool).await;
    let error = sqlx::query("SELECT tracker_publicar_aviso_regla(5, 'r', 'Regla', 'x')")
        .execute(&mut *tx)
        .await
        .unwrap_err();
    let codigo = error.as_database_error().and_then(|base| base.code());
    assert_eq!(codigo.as_deref(), Some("42501"));
    nada_guardado(&pool).await;
}

/// Solo el servicio publica como una regla: ni un usuario de la API con la
/// función ni con las mismas sentencias.
#[sqlx::test(migrator = "tracker_api::db::MIGRATOR")]
async fn r9_solo_el_servicio_puede_firmar_como_una_regla(pool: PgPool) {
    preparar(&pool).await;
    for usuario in [ADMIN, MONITORISTA, EDITOR_BAJIO] {
        for sentencia in [
            "SELECT tracker_publicar_aviso_regla(5, 'r', 'Regla', 'x')",
            "INSERT INTO viaje_mensajes (viaje_id, cliente_id, autor_nombre, origen, cuerpo) \
             VALUES (5, 2, 'Regla', 'regla', 'x')",
            "INSERT INTO bitacora_eventos (operacion_id, actor_nombre, accion, entidad, \
                 entidad_id, cliente_id, viaje_id, folio, despues, regla_proponente) \
             VALUES (gen_random_uuid(), 'Regla', 'mensaje_enviado', 'mensaje', 1, 2, 5, \
                     'LB-0202', '{\"origen\": \"regla\"}', 'r')",
        ] {
            assert_eq!(
                falla(&pool, usuario, sentencia).await,
                "42501",
                "{usuario}: {sentencia}"
            );
        }
    }
    let mut tx = pool.begin().await.unwrap();
    sqlx::query("SET LOCAL ROLE tracker_app")
        .execute(&mut *tx)
        .await
        .unwrap();
    assert_eq!(
        publicar_aviso_regla(&mut tx, &aviso_de_regla(DE_BAJIO)).await,
        Err(AppError::SinPermiso)
    );
    drop(tx);
    // El servicio, en cambio, no toca las tablas por su cuenta.
    for sentencia in [
        "SELECT cuerpo FROM viaje_mensajes",
        "INSERT INTO viaje_mensajes (viaje_id, cliente_id, autor_nombre, origen, cuerpo, \
             regla_proponente) VALUES (5, 2, 'Regla', 'regla', 'x', 'r')",
        "SELECT telefono FROM viaje_avisos_operador",
    ] {
        let mut tx = de_servicio(&pool).await;
        let error = sqlx::query(sentencia).execute(&mut *tx).await.unwrap_err();
        let codigo = error.as_database_error().and_then(|base| base.code());
        assert_eq!(codigo.as_deref(), Some("42501"), "{sentencia}");
    }
    nada_guardado(&pool).await;
}

/// Una tabla temporal con el nombre de una real no desvía a la función. Hay dos
/// barreras: nadie de la API puede crearla (0015) y, si alguien devolviera el
/// permiso, la función busca al final en `pg_temp`.
#[sqlx::test(migrator = "tracker_api::db::MIGRATOR")]
async fn r9_una_tabla_temporal_no_engana_a_la_funcion(pool: PgPool) {
    preparar(&pool).await;
    for rol in [
        "SET LOCAL ROLE tracker_servicio",
        "SET LOCAL ROLE tracker_app",
    ] {
        let mut tx = pool.begin().await.unwrap();
        sqlx::query(rol).execute(&mut *tx).await.unwrap();
        let error = sqlx::query("CREATE TEMP TABLE viajes (id bigint)")
            .execute(&mut *tx)
            .await
            .unwrap_err();
        let codigo = error.as_database_error().and_then(|base| base.code());
        assert_eq!(codigo.as_deref(), Some("42501"), "{rol}");
    }

    sql(
        &pool,
        "DO $$ BEGIN \
             EXECUTE format('GRANT TEMPORARY ON DATABASE %I TO tracker_servicio', \
                            current_database()); \
         END $$",
    )
    .await;
    let mut tx = de_servicio(&pool).await;
    sqlx::raw_sql(
        "CREATE TEMP TABLE viaje_mensajes (id bigint GENERATED ALWAYS AS IDENTITY, \
             viaje_id bigint, cliente_id bigint, autor_nombre text, origen text, cuerpo text, \
             regla_proponente text); \
         CREATE TEMP TABLE viajes (id bigint, cliente_id bigint, unidad_id bigint, folio text, \
             estado text, eliminado_at timestamptz); \
         CREATE TEMP TABLE capacidad_escritura (unica boolean, encendida boolean); \
         CREATE TEMP TABLE bitacora_eventos (operacion_id uuid, actor_nombre text, accion text, \
             entidad text, entidad_id bigint, cliente_id bigint, viaje_id bigint, folio text, \
             despues jsonb, regla_proponente text); \
         GRANT ALL ON viaje_mensajes, viajes, capacidad_escritura, bitacora_eventos TO PUBLIC",
    )
    .execute(&mut *tx)
    .await
    .unwrap();
    // Sin esto la prueba pasaría aunque las temporales no taparan a las reales.
    let tapadas: bool = sqlx::query_scalar(
        "SELECT bool_and(to_regclass(tabla) <> to_regclass('public.' || tabla)) \
           FROM unnest(ARRAY['viaje_mensajes', 'viajes', 'capacidad_escritura', \
                             'bitacora_eventos']) tabla",
    )
    .fetch_one(&mut *tx)
    .await
    .unwrap();
    assert!(tapadas);
    let id: Option<i64> =
        sqlx::query_scalar("SELECT tracker_publicar_aviso_regla(5, 'r', 'Regla', 'x')")
            .fetch_one(&mut *tx)
            .await
            .unwrap();
    assert!(id.is_some());
    tx.commit().await.unwrap();
    assert_eq!(
        contar(&pool, "SELECT count(*) FROM public.viaje_mensajes").await,
        1
    );
    assert_eq!(
        contar(&pool, "SELECT count(*) FROM public.bitacora_eventos").await,
        1
    );
}
