//! R43. La foto de cada acción se comprueba contra el escenario, sin usar v2
//! como oráculo. Luego se contrasta la operación equivalente sobre el mismo
//! escenario importado. Las cuatro lecturas se cubren en monitoreo_paridad.
#![allow(clippy::expect_used, clippy::unwrap_used)]
mod comun;

use axum::{
    body::{Body, to_bytes},
    http::{Method, Request},
};
use comun::{
    inventario,
    lectura::{ADMIN, Api, EDITOR_BAJIO, escenario},
};
use serde_json::{Value, json};
use sqlx::PgPool;
use std::collections::{BTreeMap, BTreeSet};
use tower::ServiceExt;

const ANCLA: &str = "2026-12-11 12:00:00";
const TRAMOS: &str = "viaje_tramos";
const SOL: &str = "solicitudes_edicion_tramo";
const INC: &str = "viaje_incidencias";
const BANDEJA: &str = "/api/v2/solicitudes-edicion";

fn leer(ruta: &str) -> Value {
    let archivo = inventario::raiz().join("api/tests/fixtures").join(ruta);
    serde_json::from_slice(&std::fs::read(archivo).unwrap_or_else(|e| panic!("{ruta}: {e}")))
        .unwrap()
}

fn escrituras() -> Vec<Value> {
    leer("paridad/casos.json")["escrituras"]
        .as_array()
        .unwrap()
        .clone()
}

fn clave(id: &inventario::Id) -> String {
    let accion = id.consulta.first().map_or_else(
        || id.ruta.rsplit('/').next().unwrap().trim_end_matches(".php"),
        |(_, valor)| valor.as_str(),
    );
    format!("{}:{accion}", if id.app == "bitacora" { "B" } else { "P" })
}

fn cargar(id: &inventario::Id, caso: &Value) -> Value {
    leer(&format!(
        "escrituras/{}/{}.json",
        id.carpeta(),
        caso["caso"].as_str().unwrap()
    ))
}

fn foto(nombre: &str) -> Value {
    for e in escrituras() {
        let id = inventario::id(e["id"].as_str().unwrap()).unwrap();
        if clave(&id) == nombre {
            return cargar(&id, &e["casos"][0]);
        }
    }
    panic!("R43: falta {nombre}")
}

fn fila(tabla: &Value, id: i64) -> &Value {
    tabla
        .as_array()
        .unwrap()
        .iter()
        .find(|f| f["id"] == id)
        .unwrap_or_else(|| panic!("falta la fila {id}"))
}

#[test]
fn r43_inventario_completo_y_efectos_exactos_en_escenarios_aislados() {
    let inventario = inventario::leer();
    let mut pendientes: BTreeSet<_> = inventario
        .indice
        .iter()
        .filter(|e| e.feature == "migracion-escritura-monitoreo" && e.tipo == "escritura")
        .map(|e| e.id.as_str())
        .collect();
    assert_eq!(pendientes.len(), 22);
    let mut base = BTreeMap::new();
    let mut acciones = BTreeSet::new();
    for e in escrituras() {
        let nombre = e["id"].as_str().unwrap();
        let entrada = inventario.fila(nombre).unwrap();
        if entrada.feature != "migracion-escritura-monitoreo" {
            continue;
        }
        assert!(
            pendientes.remove(nombre),
            "repetida o fuera de alcance: {nombre}"
        );
        let id = inventario::id(nombre).unwrap();
        let accion = clave(&id);
        assert!(acciones.insert(accion.clone()));
        let casos = e["casos"].as_array().unwrap();
        assert!(!casos.is_empty(), "{nombre}");
        for c in casos {
            let f = cargar(&id, c);
            assert_eq!(f["endpoint"], nombre);
            assert_eq!(f["caso"], c["caso"]);
            let usuario = if accion == "P:crear_solicitud_edicion" {
                "editor-un-cliente"
            } else {
                "admin"
            };
            assert_eq!(c["usuario"], usuario, "{nombre}");
            let consulta: BTreeMap<_, _> = id.consulta.iter().cloned().collect();
            assert_eq!(
                f["solicitud"],
                json!({"metodo":id.metodo,"ruta":format!("/{}",id.ruta),
                "consulta":consulta,"usuario":c["usuario"],"cuerpo":c["cuerpo"]}),
                "{nombre}"
            );
            let mut tablas = c["tablas"].as_array().unwrap().clone();
            tablas.sort_by_key(|v| v.as_str().unwrap().to_owned());
            assert!(!tablas.is_empty());
            for momento in ["antes", "despues"] {
                let mut claves: Vec<_> = f[momento].as_object().unwrap().keys().collect();
                claves.sort();
                assert_eq!(json!(claves), json!(tablas), "{nombre} {momento}");
            }
            for t in f["antes"].as_object().unwrap().keys() {
                let filas = &f["antes"][t];
                assert!(
                    filas
                        .as_array()
                        .unwrap()
                        .iter()
                        .map(|r| r["id"].as_i64().unwrap())
                        .is_sorted_by(|a, b| a < b)
                );
                assert!(
                    base.entry(t.clone()).or_insert_with(|| filas.clone()) == filas,
                    "{nombre}: escenario sin restaurar en {t}"
                );
            }
            comprobar_php(&accion, &f);
        }
    }
    assert!(pendientes.is_empty(), "faltan {pendientes:?}");
}

fn poner(tabla: &mut Value, id: i64, cambios: Value) {
    let actual = tabla
        .as_array_mut()
        .unwrap()
        .iter_mut()
        .find(|f| f["id"] == id)
        .unwrap();
    for (k, v) in cambios.as_object().unwrap() {
        assert!(actual.get(k).is_some(), "columna desconocida {k}");
        actual[k] = v.clone();
    }
}

fn decodificar(v: &Value) -> Value {
    serde_json::from_str(v.as_str().unwrap()).unwrap()
}

// Transformaciones del PHP (design §2), no un subconjunto de las columnas
// que cambiaron. Así también fallan efectos colaterales sobre otra fila.
fn comprobar_php(accion: &str, f: &Value) {
    let c = &f["solicitud"]["cuerpo"];
    let r = &f["respuesta"]["cuerpo"];
    let estado = match accion {
        "P:crear_solicitud_edicion" => 409,
        "P:agregar_incidencia" => 201,
        _ => 200,
    };
    assert_eq!(f["respuesta"]["estado"], estado, "{accion}");
    let exito = if matches!(
        accion,
        "B:actualizar_origen_destino" | "B:actualizar_fecha_programada" | "B:guardar_seguimiento"
    ) {
        "success"
    } else {
        "ok"
    };
    assert_eq!(r[exito], estado != 409, "{accion}");
    let mut d = f["antes"].clone();
    match accion {
        "B:actualizar_tramo" | "P:actualizar_tramo" => {
            assert_eq!(r["tramo"]["id"], 12);
            assert_eq!(r["tramo"]["salida_carga_real"], c["salida_carga_real"]);
            poner(
                &mut d[TRAMOS],
                12,
                json!({"salida_carga_real":c["salida_carga_real"]}),
            );
            if accion.starts_with('B') {
                // B responde con el GEO anterior. P ni lo actualiza ni lo devuelve.
                assert_eq!(r["tramo"]["operador_monitoreo"], "GEO-02");
                poner(
                    &mut d[TRAMOS],
                    12,
                    json!({"operador_monitoreo":c["operador_monitoreo"]}),
                );
            } else {
                assert!(r["tramo"].get("operador_monitoreo").is_none());
            }
        }
        "B:guardar_gps" | "P:guardar_gps" => {
            let t = &r["tramo"];
            assert_eq!(t["id"], 12);
            assert_eq!(decodificar(&t["gps_estado"]), c["gps_estado"]);
            if accion.starts_with('B') {
                assert_eq!(t["gps_timestamp"], ANCLA);
            } else if let Some(hora) = c.get("gps_timestamp") {
                assert_eq!(t["gps_timestamp"], *hora);
            } else {
                // Sin hora explícita P usa date() y no el reloj anclado de MariaDB.
                assert_eq!(t["gps_timestamp"], "<hora-php>");
                assert_eq!(f["normalizado"].as_array().unwrap().len(), 2);
                for regla in f["normalizado"].as_array().unwrap() {
                    assert_eq!(regla["regla"], "hora-php");
                }
                assert_ne!(t["gps_timestamp"], fila(&d[TRAMOS], 12)["gps_timestamp"]);
            }
            poner(
                &mut d[TRAMOS],
                12,
                json!({"gps_estado":t["gps_estado"],"gps_timestamp":t["gps_timestamp"]}),
            );
        }
        "B:completar_tramo" | "P:completar_tramo" => {
            for (k, id, valor) in [
                ("tramo_completado", 12, "completado"),
                ("tramo_activado", 13, "en_curso"),
            ] {
                assert_eq!(r[k]["id"], id);
                assert_eq!(r[k]["estado"], valor);
                poner(&mut d[TRAMOS], id, json!({"estado":valor}));
            }
            if accion.starts_with('P') {
                poner(
                    &mut d["tramos_catalogo"],
                    2,
                    json!({"veces_usada":6,"ultima_vez_usada":ANCLA,"instrucciones":"Entregar en andén 2."}),
                );
            } else {
                assert_eq!(r["viaje_estado"], "en_curso");
            }
        }
        "B:agregar_incidencia" | "P:agregar_incidencia" => {
            let mut nueva = c.clone();
            nueva["id"] = json!(4);
            nueva["viaje_id"] = json!(5);
            nueva["direccion"] = Value::Null;
            for (k, v) in nueva.as_object().unwrap() {
                assert_eq!(r["incidencia"].get(k), Some(v), "{accion} {k}");
            }
            nueva["creado_por"] = if accion.starts_with('B') {
                json!(ADMIN)
            } else {
                Value::Null
            };
            nueva["created_at"] = json!(ANCLA);
            d[INC].as_array_mut().unwrap().push(nueva);
        }
        "B:eliminar_incidencia" | "P:eliminar_incidencia" => {
            assert_eq!(c["incidencia_id"], 3);
            assert_eq!(fila(&d[INC], 3)["tramo_id"], 12);
            if accion.starts_with('B') {
                assert_eq!(r["incidencia_id"], 3);
            } else {
                assert_eq!(r["eliminado"], true);
            }
            d[INC].as_array_mut().unwrap().retain(|i| i["id"] != 3);
        }
        "B:cambiar_estado_viaje" | "P:eliminar_viaje" | "P:eliminar_tramo" => {
            assert_eq!(r["estado"], "cancelado");
            poner(&mut d[TRAMOS], 12, json!({"estado":"cancelado"}));
            if accion == "P:eliminar_tramo" {
                assert_eq!(r["tramo_id"], 12);
            } else {
                assert_eq!(r["viaje_id"], 5);
                poner(&mut d[TRAMOS], 13, json!({"estado":"cancelado"}));
                poner(
                    &mut d["viajes"],
                    5,
                    json!({"estado":"cancelado","updated_at":ANCLA}),
                );
            }
        }
        "B:reabrir_viaje" => {
            assert_eq!(r["estado_previo"], "completado");
            assert_eq!(r["estado"], "en_curso");
            assert_eq!(r["tramo_ids"], json!([20]));
            assert_eq!(r["reapertura_id"], 2);
            poner(
                &mut d["viajes"],
                10,
                json!({"estado":"en_curso","updated_at":ANCLA}),
            );
            poner(&mut d[TRAMOS], 20, json!({"estado":"en_curso"}));
            d["viaje_reaperturas"].as_array_mut().unwrap().push(json!({"id":2,"viaje_id":10,"usuario_id":ADMIN,
                "estado_previo":"completado","motivo":c["motivo"],"tramo_ids":"[20]","created_at":ANCLA}));
        }
        "P:eliminar_despacho" | "P:eliminar_registro" => {
            let grupo = accion == "P:eliminar_registro";
            assert_eq!(r["tramos_cancelados"], if grupo { 2 } else { 1 });
            let mut marca = json!({"eliminado_at":ANCLA,"eliminado_por_usuario_id":ADMIN,"eliminado_motivo":c["motivo"]});
            poner(&mut d["despachos"], 12, marca.clone());
            marca["estado"] = json!("cancelado");
            poner(&mut d[TRAMOS], 12, marca.clone());
            if grupo {
                assert_eq!(r["viajes_cancelados"], 1);
                assert_eq!(r["folio"], c["folio"]);
                poner(&mut d[TRAMOS], 13, marca.clone());
                marca["updated_at"] = json!(ANCLA);
                poner(&mut d["viajes"], 5, marca);
            } else {
                assert_eq!(r["despacho_id"], 12);
                assert_eq!(r["viajes_eliminados"], 0);
            }
        }
        "P:crear_solicitud_edicion" => {
            assert_eq!(fila(&d[SOL], 6)["despacho_id"], c["despacho_id"]);
            assert_eq!(fila(&d[SOL], 6)["estado"], "en_revision");
            assert_eq!(
                r["error"],
                "Este tramo ya tiene una solicitud pendiente (#6)"
            );
        }
        "B:cambiar_estado_solicitud_edicion" | "B:aplicar_solicitud_edicion" => {
            let id = c["solicitud_id"].as_i64().unwrap();
            assert_eq!(r["solicitud_id"], id);
            assert_eq!(fila(&d[SOL], id)["estado"], "pendiente");
            let aplicar = accion == "B:aplicar_solicitud_edicion";
            assert_eq!(
                r["estado"],
                if aplicar { "aplicada" } else { "en_revision" }
            );
            poner(
                &mut d[SOL],
                id,
                json!({"estado":r["estado"],"revisado_por_usuario_id":ADMIN,
                    "reviewed_at":ANCLA,"comentario_admin":c["comentario_admin"]}),
            );
            if aplicar {
                assert_eq!(r["tramos_sincronizados"], 1);
                assert_eq!(fila(&d[TRAMOS], 3)["estado"], "completado");
                let cambios = decodificar(&fila(&d[SOL], id)["campos_solicitados"]);
                poner(
                    &mut d[SOL],
                    id,
                    json!({"applied_at":ANCLA,"valores_aplicados":cambios.to_string()}),
                );
                for t in [TRAMOS, "despachos"] {
                    poner(&mut d[t], 3, cambios.clone());
                }
            }
        }
        // P3/P9: retirar estas dos escrituras directas, no reescribir históricos.
        "B:actualizar_origen_destino" => {
            assert_eq!(r["id"], 4);
            d["despacho_origen_destino"].as_array_mut().unwrap().push(json!({
                "id":4,"folio":c["folio"],"unidad":c["unidad"],"fecha_programada":c["fechaProgramada"],
                "origen":c["origen"],"lugar_carga":c["lugarCarga"],"destino":c["destino"],
                "created_at":ANCLA,"updated_at":ANCLA
            }));
        }
        "B:actualizar_fecha_programada" => {
            assert_eq!(
                fila(&d["seguimiento_despacho"], 3)["fecha_programada"],
                c["fechaProgramadaActual"]
            );
            assert!(
                r["message"]
                    .as_str()
                    .unwrap()
                    .contains(c["fechaProgramadaNueva"].as_str().unwrap())
            );
            poner(
                &mut d["seguimiento_despacho"],
                3,
                json!({"fecha_programada":c["fechaProgramadaNueva"]}),
            );
        }
        "B:guardar_seguimiento" => {
            assert_eq!(r["id"], 3);
            poner(
                &mut d["seguimiento_despacho"],
                3,
                json!({"cliente_id":2,"operador_monitoreo":c["operadorMonitoreoId"],
                "gps_estado":"","gps_timestamp":null,"real_carga":null,"real_salida":null,"cita_carga":null,
                "cita_salida":null,"cita_descarga":null,"estatus":"","observaciones":""}),
            );
        }
        _ => panic!("R43: falta el mapeo de {accion}"),
    }
    let mut efectos = vec![];
    for (t, filas) in d.as_object().unwrap() {
        assert!(f["despues"][t] == *filas, "{accion}: filas finales de {t}");
        if f["antes"][t] != *filas {
            efectos.push(t);
        }
    }
    efectos.sort();
    assert_eq!(f["efectos"], json!(efectos), "{accion}");
}

// Las dos variantes equivalentes se contrastan con una sola operación v2.
// Cada prueba importa el escenario de nuevo, con reloj anclado y Clerk local.
async fn preparar(pool: &PgPool) -> Api {
    escenario(pool).await;
    sqlx::query("SELECT tracker_cambiar_fase(true,'R43 paridad de escrituras')")
        .execute(pool)
        .await
        .unwrap();
    Api::nueva(pool.clone()).await
}

async fn viaje(api: &Api, id: i64) -> Value {
    api.ok(&format!("/api/v2/viajes/{id}"), ADMIN).await["viaje"].take()
}

async fn enviar(
    api: &Api,
    actor: i64,
    ruta: &str,
    anterior: &Value,
    cuerpo: Value,
    estado: u16,
) -> Value {
    use std::sync::atomic::{AtomicU64, Ordering};
    static CLAVE: AtomicU64 = AtomicU64::new(1);
    let clave = CLAVE.fetch_add(1, Ordering::Relaxed);
    let metodo = match ruta.rsplit('/').next().unwrap() {
        "seguimiento" => Method::PATCH,
        "gps" | "estado" => Method::PUT,
        _ => Method::POST,
    };
    assert!(anterior["version"].is_string(), "{ruta}");
    let req = Request::builder()
        .method(metodo)
        .uri(format!("/api/v2/{ruta}"))
        .header(
            "Authorization",
            format!("Bearer {}", api.token_de(actor, true)),
        )
        .header("Content-Type", "application/json")
        .header(
            "Idempotency-Key",
            format!("00000000-0000-4000-8000-{clave:012x}"),
        )
        .header("If-Match", anterior["version"].to_string())
        .body(Body::from(cuerpo.to_string()))
        .unwrap();
    let (partes, body) = api.app.clone().oneshot(req).await.unwrap().into_parts();
    let r: Value = serde_json::from_slice(&to_bytes(body, 1024 * 1024).await.unwrap()).unwrap();
    assert_eq!(partes.status, estado, "{ruta}: {}", r["error"]["code"]);
    if estado == 409 {
        assert_eq!(r["error"]["code"], "conflicto");
    } else {
        assert!(
            r["version"].is_string() && r["version"] != anterior["version"],
            "{ruta}"
        );
    }
    r
}

fn fecha(v: &Value) -> String {
    format!("{}-06:00", v.as_str().unwrap().replace(' ', "T"))
}

#[sqlx::test(migrator = "tracker_api::db::MIGRATOR")]
async fn r43_r10_seguimiento_por_id_conserva_historico_y_devuelve_geo_persistido(pool: PgPool) {
    let api = preparar(&pool).await;
    let b = foto("B:actualizar_tramo");
    let p = foto("P:actualizar_tramo");
    let masiva = foto("B:guardar_seguimiento");
    let c = &b["solicitud"]["cuerpo"];
    assert_eq!(c, &p["solicitud"]["cuerpo"]);
    let antes = viaje(&api, 5).await;
    let historico = "SELECT jsonb_agg(s ORDER BY id)::text FROM seguimiento_despacho s";
    let original: String = sqlx::query_scalar(historico)
        .fetch_one(&pool)
        .await
        .unwrap();
    let r=enviar(&api,ADMIN,"viajes/5/tramos/12/seguimiento",&antes,json!({
        "operador_monitoreo":c["operador_monitoreo"],"salida_carga_real":fecha(&c["salida_carga_real"])
    }),200).await;
    let v = viaje(&api, 5).await;
    let t = fila(&v["tramos"], 12);
    assert_eq!(v["version"], r["version"]);
    assert_eq!(
        t["operador_monitoreo"],
        fila(&b["despues"][TRAMOS], 12)["operador_monitoreo"]
    );
    assert_eq!(
        t["operador_monitoreo"],
        fila(&masiva["despues"]["seguimiento_despacho"], 3)["operador_monitoreo"]
    );
    assert_eq!(
        t["operador_monitoreo"],
        r["efectos"][0]["despues"]["operador_monitoreo"]
    );
    for f in [&b, &p] {
        assert_eq!(
            t["salida_carga_real"],
            fecha(&fila(&f["despues"][TRAMOS], 12)["salida_carga_real"])
        );
    }
    assert_eq!(
        sqlx::query_scalar::<_, String>(historico)
            .fetch_one(&pool)
            .await
            .unwrap(),
        original
    );
    // El programa se corrige en el portal o por solicitud (retiros P3 y P9).
    let doc: Value =
        serde_json::from_str(&tracker_api::routes::openapi::documento_en_json().unwrap()).unwrap();
    for ruta in ["/api/v2/seguimiento", "/api/v2/origen-destino"] {
        assert!(doc["paths"][ruta]["get"].is_object());
        for verbo in ["put", "post", "patch", "delete"] {
            assert!(doc["paths"][ruta].get(verbo).is_none());
        }
    }
}

#[sqlx::test(migrator = "tracker_api::db::MIGRATOR")]
async fn r43_r12_gps_del_servidor_mismos_seis_estados(pool: PgPool) {
    let api = preparar(&pool).await;
    let b = foto("B:guardar_gps");
    let p = foto("P:guardar_gps");
    let mut gps = json!({});
    for g in b["solicitud"]["cuerpo"]["gps_estado"].as_array().unwrap() {
        gps[g["key"].as_str().unwrap()] = g["status"].clone();
    }
    let inicio: String = sqlx::query_scalar("SELECT clock_timestamp()::text")
        .fetch_one(&pool)
        .await
        .unwrap();
    let r = enviar(
        &api,
        ADMIN,
        "viajes/5/tramos/12/gps",
        &viaje(&api, 5).await,
        json!({"gps_estado":gps}),
        200,
    )
    .await;
    let v = viaje(&api, 5).await;
    let t = fila(&v["tramos"], 12);
    for f in [&b, &p] {
        assert_eq!(
            decodificar(&t["gps_estado"]),
            decodificar(&fila(&f["despues"][TRAMOS], 12)["gps_estado"])
        );
    }
    assert_eq!(
        r["efectos"][0]["despues"]["gps_timestamp"],
        t["gps_timestamp"]
    );
    let sellado: bool = sqlx::query_scalar(
        "SELECT gps_timestamp BETWEEN $1::text::timestamptz AND clock_timestamp()
         FROM viaje_tramos WHERE id=12",
    )
    .bind(inicio)
    .fetch_one(&pool)
    .await
    .unwrap();
    assert!(sellado);
}

#[sqlx::test(migrator = "tracker_api::db::MIGRATOR")]
async fn r43_r13_r14_cierre_con_avance_de_b_y_uso_de_p(pool: PgPool) {
    let api = preparar(&pool).await;
    let r = enviar(
        &api,
        ADMIN,
        "viajes/5/tramos/12/estado",
        &viaje(&api, 5).await,
        json!({"estado":"completado"}),
        200,
    )
    .await;
    let v = viaje(&api, 5).await;
    let b = foto("B:completar_tramo");
    let p = foto("P:completar_tramo");
    assert_eq!(v["estado"], b["respuesta"]["cuerpo"]["viaje_estado"]);
    for f in [&b, &p] {
        assert_eq!(
            r["siguiente_tramo_id"],
            f["respuesta"]["cuerpo"]["tramo_activado"]["id"]
        );
        for id in [12, 13] {
            assert_eq!(
                fila(&v["tramos"], id)["estado"],
                fila(&f["despues"][TRAMOS], id)["estado"]
            );
        }
    }
    let usos: i64 = sqlx::query_scalar("SELECT veces_usada FROM tramos_catalogo WHERE id=2")
        .fetch_one(&pool)
        .await
        .unwrap();
    assert_eq!(
        fila(&p["despues"]["tramos_catalogo"], 2)["veces_usada"],
        usos
    );
}

#[sqlx::test(migrator = "tracker_api::db::MIGRATOR")]
async fn r43_r18_alta_abierta_con_autor_aunque_p_lo_omite(pool: PgPool) {
    let api = preparar(&pool).await;
    let b = foto("B:agregar_incidencia");
    let p = foto("P:agregar_incidencia");
    let mut c = b["solicitud"]["cuerpo"].clone();
    assert_eq!(c, p["solicitud"]["cuerpo"]);
    c.as_object_mut().unwrap().remove("tramo_id");
    c["fecha"] = json!(fecha(&c["fecha"]));
    let r = enviar(
        &api,
        ADMIN,
        "viajes/5/tramos/12/incidencias",
        &viaje(&api, 5).await,
        c,
        201,
    )
    .await;
    let v = viaje(&api, 5).await;
    let id = r["id"].as_i64().unwrap();
    let alta = fila(&fila(&v["tramos"], 12)["incidencias"], id);
    assert_eq!(alta["estado"], "abierta");
    for f in [&b, &p] {
        let php = fila(&f["despues"][INC], 4);
        for k in ["tipo", "severidad", "notas"] {
            assert_eq!(alta[k], php[k]);
        }
        assert_eq!(alta["fecha"], fecha(&php["fecha"]));
    }
    let autor: i64 = sqlx::query_scalar(
        "SELECT creado_por FROM viaje_incidencias WHERE id=$1 AND viaje_id=5 AND tramo_id=12",
    )
    .bind(id)
    .fetch_one(&pool)
    .await
    .unwrap();
    assert_eq!(fila(&b["despues"][INC], 4)["creado_por"], autor);
}

#[sqlx::test(migrator = "tracker_api::db::MIGRATOR")]
async fn r43_r20_anulacion_en_lugar_de_borrado_fisico(pool: PgPool) {
    let api = preparar(&pool).await;
    let v = viaje(&api, 5).await;
    let original = fila(&fila(&v["tramos"], 12)["incidencias"], 3);
    let r = enviar(
        &api,
        ADMIN,
        "incidencias/viaje/3/anulaciones",
        original,
        json!({"motivo":"Duplicada"}),
        201,
    )
    .await;
    assert_eq!(r["efectos"][0]["despues"]["anulada"], true);
    let v = viaje(&api, 5).await;
    assert_eq!(fila(&v["tramos"], 12)["incidencias"], json!([]));
    let tipo: String = sqlx::query_scalar(
        "SELECT tipo FROM viaje_incidencias WHERE id=3 AND tramo_id=12 AND viaje_id=5",
    )
    .fetch_one(&pool)
    .await
    .unwrap();
    for accion in ["B:eliminar_incidencia", "P:eliminar_incidencia"] {
        let f = foto(accion);
        assert_eq!(fila(&f["antes"][INC], 3)["tipo"], tipo);
        assert!(
            !f["despues"][INC]
                .as_array()
                .unwrap()
                .iter()
                .any(|i| i["id"] == 3)
        );
    }
}

async fn cancelar(pool: PgPool, tramo: bool) {
    let api = preparar(&pool).await;
    let ruta = if tramo {
        "viajes/5/tramos/12/estado"
    } else {
        "viajes/5/estado"
    };
    let r = enviar(
        &api,
        ADMIN,
        ruta,
        &viaje(&api, 5).await,
        json!({"estado":"cancelado"}),
        200,
    )
    .await;
    let v = viaje(&api, 5).await;
    assert_eq!(v["version"], r["version"]);
    let acciones: &[&str] = if tramo {
        &["P:eliminar_tramo"]
    } else {
        &["P:eliminar_viaje", "B:cambiar_estado_viaje"]
    };
    for a in acciones {
        let f = foto(a);
        for id in [12, 13] {
            assert_eq!(
                fila(&v["tramos"], id)["estado"],
                fila(&f["despues"][TRAMOS], id)["estado"]
            );
        }
        // P no recalcula el padre al cancelar el 12. R14 deja solo el 13 pendiente.
        if tramo {
            assert_eq!(v["estado"], "planificado");
        } else {
            assert_eq!(v["estado"], fila(&f["despues"]["viajes"], 5)["estado"]);
        }
    }
}

#[sqlx::test(migrator = "tracker_api::db::MIGRATOR")]
async fn r43_r13_eliminar_tramo_es_cancelar(pool: PgPool) {
    cancelar(pool, true).await;
}

#[sqlx::test(migrator = "tracker_api::db::MIGRATOR")]
async fn r43_r15_eliminar_viaje_es_cancelar(pool: PgPool) {
    cancelar(pool, false).await;
}

#[sqlx::test(migrator = "tracker_api::db::MIGRATOR")]
async fn r43_r16_r29_reapertura_con_seleccion_y_motivo(pool: PgPool) {
    let api = preparar(&pool).await;
    let f = foto("B:reabrir_viaje");
    let c = &f["solicitud"]["cuerpo"];
    let datos = json!({"tramos":c["tramo_ids"],"motivo":c["motivo"]});
    let antes = viaje(&api, 10).await;
    // R29 exige un operador activo para reocupar la unidad 2 del viaje 10.
    enviar(
        &api,
        ADMIN,
        "viajes/10/reaperturas",
        &antes,
        datos.clone(),
        409,
    )
    .await;
    assert_eq!(viaje(&api, 10).await, antes);
    sqlx::raw_sql(
        "INSERT INTO operadores (id,cliente_id,nombre,activo) VALUES(91,1,'Operador de prueba',true);
         UPDATE unidades SET operador_id=91,operador='Operador de prueba' WHERE id=2;",
    ).execute(&pool).await.unwrap();
    let r = enviar(
        &api,
        ADMIN,
        "viajes/10/reaperturas",
        &viaje(&api, 10).await,
        datos,
        201,
    )
    .await;
    let v = viaje(&api, 10).await;
    assert_eq!(v["estado"], f["respuesta"]["cuerpo"]["estado"]);
    assert_eq!(
        fila(&v["tramos"], 20)["estado"],
        fila(&f["despues"][TRAMOS], 20)["estado"]
    );
    let historial: (i64, String, String, String) = sqlx::query_as(
        "SELECT usuario_id,estado_previo,motivo,tramo_ids
         FROM viaje_reaperturas WHERE viaje_id=10 AND id=$1",
    )
    .bind(r["id"].as_i64().unwrap())
    .fetch_one(&pool)
    .await
    .unwrap();
    let php = fila(&f["despues"]["viaje_reaperturas"], 2);
    assert_eq!(php["usuario_id"], historial.0);
    assert_eq!(php["estado_previo"], historial.1);
    assert_eq!(php["motivo"], historial.2);
    assert_eq!(
        decodificar(&php["tramo_ids"]),
        serde_json::from_str::<Value>(&historial.3).unwrap()
    );
}

async fn papelera(pool: PgPool, grupo: bool) {
    let api = preparar(&pool).await;
    let (accion, ruta) = if grupo {
        ("P:eliminar_registro", "viajes/5/papelera")
    } else {
        ("P:eliminar_despacho", "viajes/5/tramos/12/papelera")
    };
    let f = foto(accion);
    let marca = &f["solicitud"]["cuerpo"]["motivo"];
    let r = enviar(
        &api,
        ADMIN,
        ruta,
        &viaje(&api, 5).await,
        json!({"motivo":marca}),
        200,
    )
    .await;
    let lista = api.ok("/api/v2/papelera", ADMIN).await;
    let baja = lista["elementos"]
        .as_array()
        .unwrap()
        .iter()
        .find(|e| e["operacion"] == r["operacion"])
        .unwrap();
    for (campo, t) in [("tramos", TRAMOS), ("despachos", "despachos")] {
        let ids: Vec<_> = f["despues"][t]
            .as_array()
            .unwrap()
            .iter()
            .filter(|x| {
                x["eliminado_motivo"] == *marca
                    && fila(&f["antes"][t], x["id"].as_i64().unwrap())["eliminado_at"].is_null()
            })
            .map(|x| &x["id"])
            .collect();
        assert_eq!(baja[campo], json!(ids));
    }
    assert_eq!(baja["eliminado_motivo"], *marca);
    // PHP cancelaba al borrar. R22 preserva los estados para restaurar.
    let filas: Vec<(i64, String, bool)> = sqlx::query_as(
        "SELECT id,estado::text,eliminado_at IS NOT NULL
         FROM viaje_tramos WHERE viaje_id=5 ORDER BY id",
    )
    .fetch_all(&pool)
    .await
    .unwrap();
    assert_eq!(filas.len(), 2);
    for (id, estado, eliminado) in filas {
        assert_eq!(fila(&f["antes"][TRAMOS], id)["estado"], estado);
        assert_eq!(eliminado, grupo || id == 12);
    }
    assert_eq!(
        api.get("/api/v2/viajes/5", ADMIN).await.estado,
        if grupo { 404 } else { 200 }
    );
}

#[sqlx::test(migrator = "tracker_api::db::MIGRATOR")]
async fn r43_r22_despacho_por_tramo(pool: PgPool) {
    papelera(pool, false).await;
}

#[sqlx::test(migrator = "tracker_api::db::MIGRATOR")]
async fn r43_r22_registro_por_viaje_sin_borrar_por_folio(pool: PgPool) {
    papelera(pool, true).await;
}

#[sqlx::test(migrator = "tracker_api::db::MIGRATOR")]
async fn r43_r25_r27_r28_solicitud_duplicada_revision_y_aplicacion_sobre_cerrado(pool: PgPool) {
    let api = preparar(&pool).await;
    let inicial = api.ok(BANDEJA, ADMIN).await;
    let alta = foto("P:crear_solicitud_edicion");
    let c = &alta["solicitud"]["cuerpo"];
    let despachos = api.ok("/api/v2/despachos", EDITOR_BAJIO).await;
    let despacho = fila(&despachos["despachos"], 14);
    assert_eq!(despacho["puede_solicitar_edicion"], false);
    enviar(
        &api,
        EDITOR_BAJIO,
        "despachos/14/solicitudes-edicion",
        despacho,
        json!({"cambios":c["cambios"],"motivo":c["motivo"]}),
        409,
    )
    .await;
    // El PHP aplicó instrucciones sobre un tramo completado. R28 lo rechaza
    // sin cambiar ni el despacho, ni el tramo, ni la solicitud 3.
    let aplicar = foto("B:aplicar_solicitud_edicion");
    let solicitud = fila(&inicial["solicitudes"], 3);
    enviar(
        &api,
        ADMIN,
        "solicitudes-edicion/3/aplicaciones",
        solicitud,
        json!({"comentario":aplicar["solicitud"]["cuerpo"]["comentario_admin"]}),
        409,
    )
    .await;
    assert_eq!(api.ok(BANDEJA, ADMIN).await, inicial);
    let instrucciones: (Option<String>, Option<String>) = sqlx::query_as(
        "SELECT d.instrucciones,t.instrucciones
         FROM despachos d JOIN viaje_tramos t ON t.id=3 WHERE d.id=3",
    )
    .fetch_one(&pool)
    .await
    .unwrap();
    assert_eq!(
        json!(instrucciones.0),
        fila(&aplicar["antes"]["despachos"], 3)["instrucciones"]
    );
    assert_eq!(
        json!(instrucciones.1),
        fila(&aplicar["antes"][TRAMOS], 3)["instrucciones"]
    );
    let revision = foto("B:cambiar_estado_solicitud_edicion");
    let c = &revision["solicitud"]["cuerpo"];
    let r = enviar(
        &api,
        ADMIN,
        "solicitudes-edicion/1/estado",
        fila(&inicial["solicitudes"], 1),
        json!({"estado":c["estado"],"comentario":c["comentario_admin"]}),
        200,
    )
    .await;
    let bandeja = api.ok(BANDEJA, ADMIN).await;
    let actual = fila(&bandeja["solicitudes"], 1);
    assert_eq!(actual["estado"], r["estado"]);
    for k in ["estado", "comentario_admin"] {
        assert_eq!(actual[k], fila(&revision["despues"][SOL], 1)[k]);
    }
}
