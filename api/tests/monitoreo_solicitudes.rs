//! R25–R28. Fotos PHP, autorización local y cambios atómicos de programación.
#![allow(clippy::expect_used, clippy::unwrap_used)]
mod comun;
use axum::{
    body::{Body, to_bytes},
    http::{Request, header},
};
use comun::lectura::{
    ADMIN, Api, EDITOR_BAJIO as EDITOR, LECTOR_BAJIO as LECTOR, MONITORISTA, Respuesta, escenario,
};
use serde_json::{Value, json};
use sqlx::PgPool;
use tower::ServiceExt;

const BANDEJA: &str = "/api/v2/solicitudes-edicion";
const PROPIAS: &str = "/api/v2/solicitudes-edicion/propias";
const CREAR: &str = "/api/v2/despachos/12/solicitudes-edicion";

async fn sql(pool: &PgPool, s: &'static str) {
    sqlx::raw_sql(s).execute(pool).await.unwrap();
}
async fn preparar(pool: &PgPool) -> Api {
    escenario(pool).await;
    sql(pool,"
    UPDATE solicitudes_edicion_tramo SET estado='rechazada' WHERE id=2;
    INSERT INTO operadores (id,cliente_id,nombre,activo) VALUES (91,2,'Operador de prueba',true);
    UPDATE unidades SET operador_id=91 WHERE id=3;
    UPDATE despachos SET planificador_creado_at='2026-12-11 05:59:59Z' WHERE id=12;
    INSERT INTO despachos(id,cliente_id,unidad_id,folio,fecha_programada,tramo_numero,
        ruta,origen,lugar_carga,destino,salida_patio_programada,cita_carga,salida_carga_programada,descarga_programada)
    SELECT 98,2,3,'LB-0202','2026-12-11',2,ruta,origen,lugar_carga,destino,salida_patio,cita_carga,salida_carga,descarga_programada
     FROM viaje_tramos WHERE id=13;
    SELECT tracker_cambiar_fase(true,'prueba de solicitudes');
    ").await;
    Api::nueva(pool.clone()).await
}

async fn enviar(
    api: &Api,
    actor: i64,
    ruta: &str,
    version: &Value,
    clave: u64,
    cuerpo: Value,
) -> Respuesta {
    let req = Request::builder()
        .method(if ruta.ends_with("/estado") {
            "PUT"
        } else {
            "POST"
        })
        .uri(ruta)
        .header(
            header::AUTHORIZATION,
            format!("Bearer {}", api.token_de(actor, true)),
        )
        .header(header::CONTENT_TYPE, "application/json")
        .header(header::IF_MATCH, version.to_string())
        .header(
            "Idempotency-Key",
            format!("f90dc550-2379-48db-8b8c-{clave:012}"),
        )
        .body(Body::from(cuerpo.to_string()))
        .unwrap();
    let (p, b) = api.app.clone().oneshot(req).await.unwrap().into_parts();
    Respuesta {
        estado: p.status,
        cabeceras: p.headers,
        texto: String::from_utf8(to_bytes(b, usize::MAX).await.unwrap().to_vec()).unwrap(),
    }
}
async fn despacho(api: &Api) -> Value {
    api.ok("/api/v2/despachos", EDITOR).await["despachos"]
        .as_array()
        .unwrap()
        .iter()
        .find(|d| d["id"] == 12)
        .unwrap()
        .clone()
}
async fn solicitud(api: &Api, id: i64) -> Value {
    api.ok(BANDEJA, ADMIN).await["solicitudes"]
        .as_array()
        .unwrap()
        .iter()
        .find(|s| s["id"] == id)
        .unwrap()
        .clone()
}
fn propuesta() -> Value {
    json!({"motivo":"El cliente cambia de patio","cambios":{
        "folio":"LB-OTRO","origen":"Nueva base","lugar_carga":null,"destino":"Nuevo destino","instrucciones":"Avisar al llegar","ruta":"OTRA",
        "salida_patio_programada":"2026-12-11T08:10:00-06:00","cita_carga":"2026-12-11T09:10:00-06:00",
        "salida_carga_programada":"2026-12-11T10:10:00-06:00","descarga_programada":"2026-12-11T18:10:00-06:00"
    }})
}
fn comprobar(r: Respuesta, codigo: u16) -> Value {
    assert_eq!(r.estado, codigo, "{}", r.texto);
    r.json()
}

#[sqlx::test(migrator = "tracker_api::db::MIGRATOR")]
async fn r25_cliente_editor_ventana_cdmx_validaciones_y_altas_concurrentes(pool: PgPool) {
    let api = preparar(&pool).await;
    let d = despacho(&api).await;
    assert_eq!(d["puede_solicitar_edicion"], true, "{d}");
    assert_eq!(d["campos_solicitables"].as_array().unwrap().len(), 10);
    for usuario in [LECTOR, ADMIN, MONITORISTA] {
        comprobar(
            enviar(&api, usuario, CREAR, &d["version"], 1, json!({})).await,
            403,
        );
    }
    for cambios in [
        json!({"destino":"Patio Querétaro"}),
        json!({"folio":" "}),
        json!({"extra":"otro"}),
        json!({"salida_patio_programada":"ayer"}),
        json!({"origen":null}),
    ] {
        comprobar(
            enviar(
                &api,
                EDITOR,
                CREAR,
                &d["version"],
                2,
                json!({"motivo":"cambio real","cambios":cambios}),
            )
            .await,
            400,
        );
    }
    for cambios in [
        "UPDATE despachos SET planificador_creado_at='2026-12-11 06:00:00Z' WHERE id=12",
        "UPDATE despachos SET planificador_creado_at=NULL WHERE id=12",
    ] {
        sql(&pool, cambios).await;
        let hoy = despacho(&api).await;
        assert_eq!(hoy["puede_solicitar_edicion"], false);
        comprobar(
            enviar(&api, EDITOR, CREAR, &hoy["version"], 3, propuesta()).await,
            409,
        );
    }
    sql(
        &pool,
        "UPDATE despachos SET planificador_creado_at='2026-12-10 12:00-06' WHERE id=12",
    )
    .await;
    let antes = despacho(&api).await;
    let (a, b) = tokio::join!(
        enviar(&api, EDITOR, CREAR, &antes["version"], 4, propuesta()),
        enviar(&api, EDITOR, CREAR, &antes["version"], 5, propuesta())
    );
    let mut estados = [a.estado.as_u16(), b.estado.as_u16()];
    estados.sort();
    assert_eq!(estados, [201, 409], "{} {}", a.texto, b.texto);
    let nueva = despacho(&api).await;
    assert_eq!(nueva["folio"], "LB-0202");
    assert_eq!(nueva["puede_solicitar_edicion"], false);
    let (clave, hecha) = if a.estado == 201 { (4, a) } else { (5, b) };
    assert_eq!(
        comprobar(
            enviar(&api, EDITOR, CREAR, &antes["version"], clave, propuesta()).await,
            201
        ),
        hecha.json()
    );
}

#[sqlx::test(migrator = "tracker_api::db::MIGRATOR")]
async fn r26_historial_propio_filtro_y_resumen_independiente(pool: PgPool) {
    escenario(&pool).await;
    let api = Api::nueva(pool.clone()).await;
    for usuario in [LECTOR, EDITOR, MONITORISTA] {
        comprobar(api.get(BANDEJA, usuario).await, 403);
    }
    assert_eq!(api.ok(PROPIAS, LECTOR).await["total"], 0);
    let propias = api.ok(PROPIAS, EDITOR).await;
    assert_eq!(propias["total"], 5);
    assert!(propias["solicitudes"][0].get("version").is_none());
    let pendientes = api
        .ok(&format!("{BANDEJA}?cliente=2&estado=pendiente"), ADMIN)
        .await;
    assert_eq!(pendientes["total"], 3);
    assert_eq!(
        pendientes["resumen"],
        json!({"por_atender":4,"atendidas":2})
    );
    comprobar(
        api.get(
            &format!("{BANDEJA}?grupo=atendidas&estado=en_revision"),
            ADMIN,
        )
        .await,
        400,
    );
    sql(
        &pool,
        "UPDATE solicitudes_edicion_tramo SET solicitado_por_usuario_id=4 WHERE id=1",
    )
    .await;
    assert_eq!(api.ok(PROPIAS, LECTOR).await["total"], 1);
    sql(&pool,"DELETE FROM usuario_clientes WHERE usuario_id=4 AND cliente_id=2; INSERT INTO usuario_clientes(usuario_id,cliente_id) VALUES(4,1)").await;
    assert_eq!(api.ok(PROPIAS, LECTOR).await["total"], 0);
}

#[sqlx::test(migrator = "tracker_api::db::MIGRATOR")]
async fn r27_solo_admin_rechaza_con_motivo_y_no_reabre_terminales(pool: PgPool) {
    let api = preparar(&pool).await;
    let ruta = format!("{BANDEJA}/1/estado");
    let s = solicitud(&api, 1).await;
    let tomar = json!({"estado":"en_revision"});
    comprobar(
        enviar(&api, MONITORISTA, &ruta, &s["version"], 1, tomar.clone()).await,
        403,
    );
    comprobar(
        enviar(&api, ADMIN, &ruta, &s["version"], 1, tomar).await,
        200,
    );
    let s = solicitud(&api, 1).await;
    comprobar(
        enviar(
            &api,
            ADMIN,
            &ruta,
            &s["version"],
            2,
            json!({"estado":"rechazada"}),
        )
        .await,
        400,
    );
    comprobar(
        enviar(
            &api,
            ADMIN,
            &ruta,
            &s["version"],
            2,
            json!({"estado":"rechazada","comentario":"Sin permiso de la planta"}),
        )
        .await,
        200,
    );
    comprobar(
        enviar(
            &api,
            ADMIN,
            &ruta,
            &s["version"],
            3,
            json!({"estado":"en_revision"}),
        )
        .await,
        409,
    );
    let fila:(String,i64,bool)=sqlx::query_as("SELECT estado::text,revisado_por_usuario_id,reviewed_at IS NOT NULL FROM solicitudes_edicion_tramo WHERE id=1").fetch_one(&pool).await.unwrap();
    assert_eq!(fila, ("rechazada".into(), ADMIN, true));
}

#[sqlx::test(migrator = "tracker_api::db::MIGRATOR")]
async fn r28_diez_campos_sin_sustitucion_folio_del_viaje_y_original_vigente(pool: PgPool) {
    let api = preparar(&pool).await;
    let v = despacho(&api).await;
    let alta = comprobar(
        enviar(&api, EDITOR, CREAR, &v["version"], 1, propuesta()).await,
        201,
    );
    let id = alta["id"].as_i64().unwrap();
    let ruta = format!("{BANDEJA}/{id}/aplicaciones");
    let s = solicitud(&api, id).await;
    assert_eq!(alta["version"], s["version"]);
    assert_eq!(alta["efectos"], json!([]));
    assert_eq!(s["campos_solicitados"], propuesta()["cambios"]);
    assert_eq!(s["tiene_conflicto"], false, "{s}");
    comprobar(
        enviar(
            &api,
            ADMIN,
            &ruta,
            &s["version"],
            2,
            json!({"confirmar_conflicto":true}),
        )
        .await,
        400,
    );
    for cambio in [
        "UPDATE viaje_tramos SET origen='Cambio' WHERE id=12",
        "UPDATE viaje_tramos SET origen='Patio León' WHERE id=12; UPDATE despachos SET folio='Desvinculado' WHERE id=98",
        "UPDATE despachos SET folio='LB-0202' WHERE id=98; UPDATE viajes SET folio=' lb-ótrO ' WHERE id=6",
    ] {
        sql(&pool, cambio).await;
        let actualizado = solicitud(&api, id).await;
        comprobar(
            enviar(&api, ADMIN, &ruta, &actualizado["version"], 2, json!({})).await,
            409,
        );
        assert_eq!(despacho(&api).await["folio"], "LB-0202");
    }
    sql(&pool, "UPDATE viajes SET folio='LB-0203' WHERE id=6").await;
    let actualizado = solicitud(&api, id).await;
    let resultado = comprobar(
        enviar(
            &api,
            ADMIN,
            &ruta,
            &actualizado["version"],
            3,
            json!({"comentario":"De acuerdo"}),
        )
        .await,
        200,
    );
    assert_eq!(resultado["estado"], "aplicada");
    assert_eq!(resultado["version"].as_str().unwrap().len(), 64);
    assert_ne!(resultado["version"], actualizado["version"]);
    let efectos = resultado["efectos"].as_array().unwrap();
    assert_eq!(efectos.len(), 5);
    assert_eq!(
        efectos
            .iter()
            .filter(|e| e["entidad"] == "despacho")
            .count(),
        2
    );
    assert_eq!(efectos.last().unwrap()["entidad"], "solicitud");
    assert!(!resultado.to_string().contains("De acuerdo"));
    assert_eq!(
        comprobar(
            enviar(
                &api,
                ADMIN,
                &ruta,
                &actualizado["version"],
                3,
                json!({"comentario":"De acuerdo"})
            )
            .await,
            200
        ),
        resultado
    );
    for d in api.ok("/api/v2/despachos", EDITOR).await["despachos"]
        .as_array()
        .unwrap()
        .iter()
        .filter(|d| matches!(d["id"].as_i64(), Some(12 | 98)))
    {
        assert_eq!(d["folio"], "LB-OTRO");
    }
    let viaje = api.ok("/api/v2/viajes/5", ADMIN).await;
    assert_eq!(viaje["viaje"]["folio"], "LB-OTRO");
    assert_eq!(
        viaje["viaje"]["tramos"][0]["salida_patio"],
        "2026-12-11T08:10:00-06:00"
    );
    let propias = api.ok(PROPIAS, EDITOR).await;
    assert_eq!(
        propias["solicitudes"][0]["valores_aplicados"],
        propuesta()["cambios"]
    );
    assert_eq!(propias["solicitudes"][0]["comentario_admin"], "De acuerdo");
}

#[sqlx::test(migrator = "tracker_api::db::MIGRATOR")]
async fn r25_r26_r28_sql_sin_permiso_directo_ni_acceso_a_solicitudes_de_otro(pool: PgPool) {
    use tracker_api::{
        db::sesion::transaccion_de_usuario,
        domain::roles::{Rol, Usuario},
    };
    let _api = preparar(&pool).await;
    let protegido:bool=sqlx::query_scalar(
        "SELECT count(*)=3 AND bool_and(NOT r.rolcanlogin AND NOT r.rolsuper AND NOT r.rolbypassrls
            AND NOT has_function_privilege('public',p.oid,'EXECUTE')
            AND NOT EXISTS(SELECT FROM pg_class c WHERE c.relowner=r.oid AND c.relkind='r'))
         FROM pg_proc p JOIN pg_roles r ON r.oid=p.proowner
         WHERE p.proname IN ('tracker_edicion_pendiente','tracker_crear_solicitud','tracker_resolver_solicitud')
           AND p.prosecdef AND r.rolname='tracker_solicitudes'")
        .fetch_one(&pool).await.unwrap();
    assert!(protegido);
    for (id, rol, filas) in [
        (ADMIN, Rol::Admin, 9_i64),
        (MONITORISTA, Rol::Monitorista, 0),
        (LECTOR, Rol::ClienteLector, 0),
        (EDITOR, Rol::ClienteEditor, 5),
    ] {
        let u = Usuario {
            id,
            rol,
            clientes: vec![2],
        };
        let mut tx = transaccion_de_usuario(&pool, &u).await.unwrap();
        let visibles: i64 = sqlx::query_scalar("SELECT count(*) FROM solicitudes_edicion_tramo")
            .fetch_one(tx.conexion())
            .await
            .unwrap();
        assert_eq!(visibles, filas);
        let directo: bool = sqlx::query_scalar(
            "SELECT has_column_privilege('viajes','folio','UPDATE') OR
             has_column_privilege('despachos','destino','UPDATE') OR
             has_column_privilege('viaje_tramos','salida_patio','UPDATE') OR
             has_column_privilege('solicitudes_edicion_tramo','estado','UPDATE')",
        )
        .fetch_one(tx.conexion())
        .await
        .unwrap();
        assert!(!directo);
        if rol != Rol::Admin {
            let ok: bool = sqlx::query_scalar(
                "SELECT tracker_resolver_solicitud(1,'rechazada','Indebido',gen_random_uuid())",
            )
            .fetch_one(tx.conexion())
            .await
            .unwrap();
            assert!(!ok);
        }
        let ajena: Option<i64> = sqlx::query_scalar(
            "SELECT tracker_crear_solicitud(4,'Inválida','{}','{}',gen_random_uuid())",
        )
        .fetch_one(tx.conexion())
        .await
        .unwrap();
        assert!(ajena.is_none());
        tx.rollback().await.unwrap();
    }
}

#[sqlx::test(migrator = "tracker_api::db::MIGRATOR")]
async fn r25_r28_manipulacion_conflicto_y_rollback_del_ultimo_evento(pool: PgPool) {
    let api = preparar(&pool).await;
    let d = despacho(&api).await;
    let alta = comprobar(
        enviar(&api, EDITOR, CREAR, &d["version"], 1, propuesta()).await,
        201,
    );
    let id = alta["id"].as_i64().unwrap();
    let ruta = format!("{BANDEJA}/{id}/aplicaciones");
    let originales: String =
        sqlx::query_scalar("SELECT campos_solicitados FROM solicitudes_edicion_tramo WHERE id=$1")
            .bind(id)
            .fetch_one(&pool)
            .await
            .unwrap();
    for texto in [
        "{",
        "{\"gps_timestamp\":null}",
        "{\"origen\":\"Sustituido\"}",
    ] {
        sqlx::query("UPDATE solicitudes_edicion_tramo SET campos_solicitados=$1 WHERE id=$2")
            .bind(texto)
            .bind(id)
            .execute(&pool)
            .await
            .unwrap();
        let fila = solicitud(&api, id).await;
        assert_eq!(fila["tiene_conflicto"], true);
        comprobar(
            enviar(&api, ADMIN, &ruta, &fila["version"], 2, json!({})).await,
            409,
        );
    }
    sqlx::query("UPDATE solicitudes_edicion_tramo SET campos_solicitados=$1 WHERE id=$2")
        .bind(originales)
        .bind(id)
        .execute(&pool)
        .await
        .unwrap();
    sql(&pool,"
       CREATE FUNCTION rechazar_ultimo_evento() RETURNS trigger LANGUAGE plpgsql AS $$
       BEGIN RAISE EXCEPTION 'Fallo provocado en la aplicación'; END $$;
       CREATE TRIGGER fallo_ultimo BEFORE INSERT ON bitacora_eventos
         FOR EACH ROW WHEN (NEW.accion = 'solicitud_aplicada') EXECUTE FUNCTION rechazar_ultimo_evento();").await;
    let fila = solicitud(&api, id).await;
    comprobar(
        enviar(&api, ADMIN, &ruta, &fila["version"], 2, json!({})).await,
        500,
    );
    assert_eq!(despacho(&api).await["folio"], "LB-0202");
    assert_eq!(solicitud(&api, id).await["estado"], "pendiente");
    let conteos: (i64, i64) = sqlx::query_as(
        "SELECT (SELECT count(*) FROM bitacora_eventos),(SELECT count(*) FROM recibos_escritura)",
    )
    .fetch_one(&pool)
    .await
    .unwrap();
    assert_eq!(conteos, (1, 1));
}

#[sqlx::test(migrator = "tracker_api::db::MIGRATOR")]
async fn r26_historial_conserva_la_propuesta_sin_metadatos_del_destino_que_dejo_de_ser_visible(
    pool: PgPool,
) {
    escenario(&pool).await;
    let api = Api::nueva(pool.clone()).await;
    let antes = api.ok(PROPIAS, EDITOR).await;
    let anterior = &antes["solicitudes"][0];
    assert_eq!(anterior["id"], 1);
    assert_eq!(anterior["folio"], "LB-0201");
    for cambio in [
        "UPDATE despachos SET folio='Solo interno', tramo_numero=9876, eliminado_at=now() WHERE id=6;
         UPDATE unidades SET economico='Privado' WHERE id=3",
        "UPDATE despachos SET eliminado_at=NULL WHERE id=6;UPDATE unidades SET activo=false WHERE id=3"
    ]{
        sql(&pool,cambio).await;
        let pagina=api.ok(PROPIAS,EDITOR).await;
        assert_eq!(pagina["total"],antes["total"]);
        let fila=&pagina["solicitudes"][0];
        for k in ["id","motivo","estado","campos_solicitados","valores_actuales","created_at"]{
            assert_eq!(fila[k],anterior[k]);
        }
        for k in ["folio","unidad","tramo_numero"]{
            assert_eq!(fila.get(k),Some(&Value::Null),"{k}");
        }
        assert!(!fila.to_string().contains("Privado"));
        assert!(!fila.to_string().contains("Solo interno"));
    }
}

#[sqlx::test(migrator = "tracker_api::db::MIGRATOR")]
async fn r2_r5_campos_de_monitoreo_prevalecen_sobre_otros_errores_del_editor(pool: PgPool) {
    let api = preparar(&pool).await;
    let d = despacho(&api).await;
    for campo in [
        "salida_patio_real",
        "cita_carga_real",
        "salida_carga_real",
        "descarga_real",
        "vacio_real",
        "regreso_origen_real",
        "real_salida_unidad",
        "gps_estado",
        "gps_timestamp",
        "gps_otro",
        "operador_monitoreo",
        "incidencias",
        "estado_incidencia",
        "estado",
        "notas",
        "reapertura",
        "papelera",
        "eliminado_at",
        "observaciones",
    ] {
        let respuesta = enviar(
            &api,
            EDITOR,
            CREAR,
            &d["version"],
            10,
            json!({
                "motivo":"x","otro":"desconocido","cambios":{"extra":true,(campo):"No permitido"}
            }),
        )
        .await;
        let cuerpo = comprobar(respuesta, 403);
        assert_eq!(cuerpo["error"]["code"], "sin_permiso", "{campo}");
        assert!(!cuerpo.to_string().contains("No permitido"));
    }
    for cuerpo in [
        json!({"cambios":{"gps_estado":null},"motivo":"Completo"}),
        json!({"operador_monitoreo":"GEO-01"}),
        json!({"cambios":{"otro":[{"vacio_real":null}]}}),
    ] {
        comprobar(
            enviar(&api, EDITOR, CREAR, &d["version"], 11, cuerpo).await,
            403,
        );
    }
    let total: i64 = sqlx::query_scalar("SELECT count(*) FROM recibos_escritura")
        .fetch_one(&pool)
        .await
        .unwrap();
    assert_eq!(total, 0);
}

#[sqlx::test(migrator = "tracker_api::db::MIGRATOR")]
async fn r28_no_reescribe_folio_equivalente_al_aplicar_solo_horarios(pool: PgPool) {
    let api = preparar(&pool).await;
    sql(
        &pool,
        "UPDATE viajes SET folio='Á-1' WHERE id=5;
               UPDATE despachos SET folio='a-1' WHERE id IN (12,98);",
    )
    .await;
    for (n, cambios) in [
        json!({"cita_carga":"2026-12-11T09:15:00-06:00"}),
        json!({"salida_patio_programada":"2026-12-11T08:15:00-06:00"}),
    ]
    .into_iter()
    .enumerate()
    {
        let d = despacho(&api).await;
        let solicitud_nueva = comprobar(
            enviar(
                &api,
                EDITOR,
                CREAR,
                &d["version"],
                n as u64 + 1,
                json!({"motivo":"Solo el horario","cambios":cambios}),
            )
            .await,
            201,
        );
        let id = solicitud_nueva["id"].as_i64().unwrap();
        let s = solicitud(&api, id).await;
        let respuesta = comprobar(
            enviar(
                &api,
                ADMIN,
                &format!("{BANDEJA}/{id}/aplicaciones"),
                &s["version"],
                n as u64 + 1,
                json!({}),
            )
            .await,
            200,
        );
        assert_eq!(
            api.ok("/api/v2/viajes/5", ADMIN).await["viaje"]["folio"],
            "Á-1"
        );
        assert_eq!(despacho(&api).await["folio"], "a-1");
        assert!(
            respuesta["efectos"]
                .as_array()
                .unwrap()
                .iter()
                .all(|e| e["entidad"] != "viaje")
        );
    }
}

#[sqlx::test(migrator = "tracker_api::db::MIGRATOR")]
async fn r25_r28_origen_destino_obligatorios_tambien_en_los_demas_tramos_vigentes(pool: PgPool) {
    let api = preparar(&pool).await;
    let propuesta = json!({"motivo":"Ajustar llegada","cambios":{"destino":"Patio 9"}});
    sql(&pool, "UPDATE viaje_tramos SET origen=NULL WHERE id=13").await;
    let d = despacho(&api).await;
    comprobar(
        enviar(&api, EDITOR, CREAR, &d["version"], 1, propuesta.clone()).await,
        400,
    );
    sql(
        &pool,
        "UPDATE viaje_tramos SET origen='Patio',destino='   ' WHERE id=13",
    )
    .await;
    let d = despacho(&api).await;
    comprobar(
        enviar(&api, EDITOR, CREAR, &d["version"], 1, propuesta.clone()).await,
        400,
    );
    sql(
        &pool,
        "UPDATE viaje_tramos SET destino='Patio B' WHERE id=13",
    )
    .await;
    let d = despacho(&api).await;
    let alta = comprobar(
        enviar(&api, EDITOR, CREAR, &d["version"], 1, propuesta).await,
        201,
    );
    let id = alta["id"].as_i64().unwrap();
    let ruta = format!("{BANDEJA}/{id}/aplicaciones");
    for cambio in [
        "UPDATE viaje_tramos SET origen=E'\\t ' WHERE id=13",
        "UPDATE viaje_tramos SET origen='Patio',destino=NULL WHERE id=13",
    ] {
        sql(&pool, cambio).await;
        let s = solicitud(&api, id).await;
        comprobar(
            enviar(&api, ADMIN, &ruta, &s["version"], 2, json!({})).await,
            409,
        );
        assert_eq!(solicitud(&api, id).await["estado"], "pendiente");
        assert_eq!(despacho(&api).await["destino"], "Patio Querétaro");
    }
    sql(
        &pool,
        "UPDATE viaje_tramos SET estado='cancelado' WHERE id=13",
    )
    .await;
    let s = solicitud(&api, id).await;
    comprobar(
        enviar(&api, ADMIN, &ruta, &s["version"], 2, json!({})).await,
        200,
    );
}
