//! migracion-lectura-viajes, enmienda E3: los roles cliente no reciben
//! `operador_monitoreo`, las notas de las incidencias ni las `observaciones`
//! del seguimiento, y no pueden filtrar por monitorista. Sí reciben
//! `viajes.notas` e `instrucciones`.
//!
//! Necesita las bases de compose.dev.yml arriba (AGENTS.md §9.4).

#![allow(clippy::expect_used, clippy::unwrap_used)]

mod comun;

use axum::http::StatusCode;
use comun::lectura::{ADMIN, Api, EDITOR_BAJIO, LECTOR_BAJIO, MONITORISTA, escenario};
use serde_json::Value;
use sqlx::PgPool;

/// Los objetos de `valor` (a cualquier profundidad) que tienen `llave`.
fn con_la_llave<'a>(valor: &'a Value, llave: &str, encontrados: &mut Vec<&'a Value>) {
    match valor {
        Value::Object(objeto) => {
            if objeto.contains_key(llave) {
                encontrados.push(valor);
            }
            for hijo in objeto.values() {
                con_la_llave(hijo, llave, encontrados);
            }
        }
        Value::Array(lista) => {
            for hijo in lista {
                con_la_llave(hijo, llave, encontrados);
            }
        }
        _ => {}
    }
}

fn cuantos_con(valor: &Value, llave: &str) -> usize {
    let mut encontrados = Vec::new();
    con_la_llave(valor, llave, &mut encontrados);
    encontrados.len()
}

#[sqlx::test(migrator = "tracker_api::db::MIGRATOR")]
async fn r5_r12_r13_r17_e3_los_roles_cliente_no_reciben_campos_internos(pool: PgPool) {
    escenario(&pool).await;
    let api = Api::nueva(pool).await;
    let rutas = [
        "/api/v2/viajes?limite=500",
        "/api/v2/viajes/5",
        "/api/v2/seguimiento",
    ];
    for cliente in [LECTOR_BAJIO, EDITOR_BAJIO] {
        for ruta in rutas {
            let cuerpo = api.ok(ruta, cliente).await;
            let mut listas = Vec::new();
            con_la_llave(&cuerpo, "incidencias", &mut listas);
            let mut cantidad = 0;
            for objeto in listas {
                for incidencia in objeto["incidencias"].as_array().unwrap() {
                    let campos = incidencia.as_object().unwrap();
                    assert_eq!(campos.len(), 4, "{ruta}: {incidencia}");
                    for campo in ["tipo", "severidad", "fecha", "estado"] {
                        assert!(campos.contains_key(campo), "{ruta}: {incidencia}");
                    }
                    cantidad += 1;
                }
            }
            assert!(cantidad > 0, "{ruta} sin incidencias para {cliente}");
            let texto = cuerpo.to_string();
            assert_eq!(
                cuantos_con(&cuerpo, "operador_monitoreo"),
                0,
                "{ruta}: {texto}"
            );
            assert_eq!(cuantos_con(&cuerpo, "observaciones"), 0, "{ruta}: {texto}");
            assert!(!texto.contains("GEO-0"), "{ruta} como {cliente}: {texto}");
            // La nota de la incidencia del tramo 12 («Cambio de llanta»).
            assert!(!texto.contains("Cambio de llanta"), "{ruta}: {texto}");
        }
        // Las incidencias de los tramos sí salen, sin `notas`.
        let detalle = api.ok("/api/v2/viajes/5", cliente).await;
        let incidencia = &detalle["viaje"]["tramos"][0]["incidencias"][0];
        assert_eq!(incidencia["tipo"], "Falla mecánica");
        assert!(incidencia.get("notas").is_none(), "{incidencia}");
        // Lo que captura el cliente sí sale.
        assert_eq!(detalle["viaje"]["notas"], "Traslado León - Querétaro");
        assert_eq!(
            detalle["viaje"]["tramos"][0]["instrucciones"],
            "Entregar en andén 2."
        );
    }

    // Monitoreo los recibe, también nulos.
    for monitoreo in [ADMIN, MONITORISTA] {
        let detalle = api.ok("/api/v2/viajes/5", monitoreo).await;
        let tramos = detalle["viaje"]["tramos"].as_array().unwrap();
        assert_eq!(tramos[0]["operador_monitoreo"], "GEO-02");
        assert_eq!(tramos[1].get("operador_monitoreo"), Some(&Value::Null));
        assert_eq!(tramos[0]["incidencias"][0]["notas"], "Cambio de llanta");
        for campo in ["direccion", "id", "tramo_id", "created_at"] {
            assert!(tramos[0]["incidencias"][0].get(campo).is_some());
        }
        let seguimiento = api.ok("/api/v2/seguimiento", monitoreo).await;
        assert!(cuantos_con(&seguimiento, "direccion") > 0);
        for fila in seguimiento["seguimientos"].as_array().unwrap() {
            assert!(fila.get("operador_monitoreo").is_some(), "{fila}");
            assert!(fila.get("observaciones").is_some(), "{fila}");
        }
    }
}

#[sqlx::test(migrator = "tracker_api::db::MIGRATOR")]
async fn r7_e3_el_filtro_monitorista_es_403_para_los_roles_cliente(pool: PgPool) {
    escenario(&pool).await;
    let api = Api::nueva(pool).await;
    for cliente in [LECTOR_BAJIO, EDITOR_BAJIO] {
        let respuesta = api.get("/api/v2/viajes?monitorista=GEO-02", cliente).await;
        assert_eq!(
            respuesta.estado,
            StatusCode::FORBIDDEN,
            "{}",
            respuesta.texto
        );
        assert_eq!(respuesta.error().0, "sin_permiso");
        // Un valor fuera de formato sigue siendo 400.
        let respuesta = api.get("/api/v2/viajes?monitorista=", cliente).await;
        assert_eq!(respuesta.estado, StatusCode::BAD_REQUEST);
    }
    let cuerpo = api.ok("/api/v2/viajes?monitorista=GEO-02", ADMIN).await;
    assert_eq!(cuerpo["total"], 2);
}
