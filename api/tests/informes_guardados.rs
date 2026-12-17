//! Informes guardados (migracion-importar-informes, R21–R25): matriz de
//! roles y proyección, guardado con versión, listado y detalle congelado,
//! histórico heredado y retiro lógico.

#![allow(clippy::unwrap_used)]

mod comun;

use axum::http::Method;
use comun::administracion::{Con, comprobar, contar, enviar_crudo, rechazada, sql};
use comun::enlaces::{DE_BAJIO, DEL_NORTE, preparar};
use comun::lectura::{ADMIN, Api, EDITOR_BAJIO, LECTOR_BAJIO, LECTOR_NORTE, MONITORISTA};
use serde_json::{Value, json};
use sqlx::PgPool;
use tower::ServiceExt;

const INFORMES: &str = "/api/v2/informes";
const TITULO_SECRETO: &str = "TituloReservadoDePrueba";
const AUTOR_SECRETO: &str = "AutorReservadoDePrueba";

fn informe(id: i64) -> String {
    format!("{INFORMES}/{id}")
}

/// Una fila interna como la serializa la pieza común (`interno_json`).
fn fila_interna(viaje: i64, numero: i64, folio: &str, economico: &str) -> Value {
    json!({
        "viaje_id": viaje,
        "folio": folio,
        "economico": economico,
        "cliente": "Logística Bajío",
        "cliente_id": 2,
        "tramo_numero": numero,
        "ruta": "León → Celaya",
        "origen": "León",
        "destino": "Celaya",
        "estado": "en_curso",
        "categoria": "EnCurso",
        "salida_patio": 1797000000_i64,
        "salida_patio_real": null,
        "cita_carga": null,
        "cita_carga_real": null,
        "salida_carga": null,
        "salida_carga_real": null,
        "descarga_programada": null,
        "descarga_real": null,
        "requiere_regreso_origen": false,
        "regreso_origen_programado": null,
        "regreso_origen_real": null,
        "validacion_gps": null,
        "validacion_gps_fecha": null,
        "incidencias": 1,
    })
}

fn interno(filas: Vec<Value>) -> String {
    json!({
        "hora_calculo": 1797000000_i64,
        "version_consulta": "versemilla",
        "indicadores": {
            "total_tramos": filas.len(),
            "a_tiempo": 0, "con_retraso": 0, "en_curso": filas.len(),
            "pendientes": 0, "cancelados": 0,
        },
        "total_incidencias": 1,
        "tipos_incidencia": [["Demora", 1]],
        "filas": filas,
    })
    .to_string()
}

fn fila_visible(_viaje: i64, folio: &str, economico: &str) -> Value {
    json!({
        "folio": folio,
        "economico": economico,
        "cliente": null,
        "tramo_numero": 1,
        "ruta": "León → Celaya",
        "origen": "León",
        "destino": "Celaya",
        "estado": "en_curso",
        "categoria": "en_ruta",
        "salida_patio": "2026-12-11T09:00:00-06:00",
        "salida_patio_real": null,
        "cita_carga": null,
        "cita_carga_real": null,
        "salida_carga": null,
        "salida_carga_real": null,
        "descarga_programada": null,
        "descarga_real": null,
        "requiere_regreso_origen": false,
        "regreso_origen_programado": null,
        "regreso_origen_real": null,
        "validacion_gps": null,
        "incidencias": 1,
    })
}

/// Siembra una copia nativa completa (guardado + control + proyección).
#[allow(clippy::too_many_arguments)]
async fn sembrar_nativa(
    pool: &PgPool,
    autor: i64,
    autor_nombre: &str,
    cliente: i64,
    desde: &str,
    hasta: &str,
    version: &str,
    filas: Vec<Value>,
) -> i64 {
    sembrar_nativa_titulo(
        pool,
        autor,
        autor_nombre,
        cliente,
        desde,
        hasta,
        version,
        filas,
        TITULO_SECRETO,
    )
    .await
}

#[allow(clippy::too_many_arguments)]
async fn sembrar_nativa_titulo(
    pool: &PgPool,
    autor: i64,
    autor_nombre: &str,
    cliente: i64,
    desde: &str,
    hasta: &str,
    version: &str,
    filas: Vec<Value>,
    titulo: &str,
) -> i64 {
    let interno = interno(filas.clone());
    let id: i64 = sqlx::query_scalar(
        "INSERT INTO informes_guardados (cliente_id, created_by_usuario_id, titulo, \
            fecha_despacho, total_despachos, a_tiempo, con_retraso, en_ruta, programados, \
            total_incidencias, datos_informe, operador_monitoreo) \
         VALUES ($1, $2, $3, $4::date, $5, 0, 0, $5, 0, 1, $6, $7) RETURNING id",
    )
    .bind(cliente)
    .bind(autor)
    .bind(titulo)
    .bind(desde)
    .bind(filas.len() as i64)
    .bind(&interno)
    .bind(autor_nombre)
    .fetch_one(pool)
    .await
    .unwrap();
    let economicos: Vec<String> = filas
        .iter()
        .filter_map(|f| f["economico"].as_str().map(str::to_string))
        .collect();
    sqlx::query(
        "INSERT INTO informes_control (informe_id, nativo, autor_id, autor_nombre, cliente_id, \
            desde, hasta, filtros, unidad_id, economicos, version, cancelados, calculado_en, \
            creado_en, actualizado_en) \
         VALUES ($1, true, $2, $3, $4, $5::date, $6::date, '{}'::jsonb, 201, $8, $7, 0, now(), now(), now())",
    )
    .bind(id)
    .bind(autor)
    .bind(autor_nombre)
    .bind(cliente)
    .bind(desde)
    .bind(hasta)
    .bind(version)
    .bind(&economicos)
    .execute(pool)
    .await
    .unwrap();
    let visibles: Vec<Value> = filas
        .iter()
        .map(|f| {
            fila_visible(
                f["viaje_id"].as_i64().unwrap(),
                f["folio"].as_str().unwrap(),
                f["economico"].as_str().unwrap(),
            )
        })
        .collect();
    sqlx::query(
        "INSERT INTO informes_proyeccion (informe_id, cliente_id, desde, hasta, version, \
            creado_en, total_tramos, a_tiempo, con_retraso, en_ruta, programados, cancelados, \
            total_incidencias, detalle, unidad_id, economicos) \
         VALUES ($1, $2, $3::date, $4::date, $5, now(), $6, 0, 0, $6, 0, 0, 1, $7::jsonb, 201, $8)",
    )
    .bind(id)
    .bind(cliente)
    .bind(desde)
    .bind(hasta)
    .bind(version)
    .bind(filas.len() as i64)
    .bind(json!({"filas": visibles}).to_string())
    .bind(&economicos)
    .execute(pool)
    .await
    .unwrap();
    id
}

/// Siembra un heredado (solo fila en `informes_guardados`, como el PHP).
async fn sembrar_heredado(pool: &PgPool, cliente: Option<i64>, datos: &str) -> i64 {
    sqlx::query_scalar(
        "INSERT INTO informes_guardados (cliente_id, titulo, fecha_despacho, total_despachos, \
            a_tiempo, con_retraso, en_ruta, programados, total_incidencias, datos_informe, \
            operador_monitoreo) \
         VALUES ($1, $2, '2026-12-11', 7, 3, 1, 2, 1, 4, $3, 'OperadorViejo') RETURNING id",
    )
    .bind(cliente)
    .bind(TITULO_SECRETO)
    .bind(datos)
    .fetch_one(pool)
    .await
    .unwrap()
}

async fn tramo_de(pool: &PgPool, viaje: i64) -> i64 {
    sqlx::query_scalar(
        "SELECT tramo_numero FROM viaje_tramos WHERE viaje_id = $1 ORDER BY tramo_numero LIMIT 1",
    )
    .bind(viaje)
    .fetch_one(pool)
    .await
    .unwrap()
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

async fn fase(pool: &PgPool, encendida: bool) {
    sqlx::query("SELECT tracker_cambiar_fase($1, 'prueba de informes guardados')")
        .bind(encendida)
        .execute(pool)
        .await
        .unwrap();
}

// ── R21 ─────────────────────────────────────────────────────────────────

#[sqlx::test(migrator = "tracker_api::db::MIGRATOR")]
async fn r21_matriz_de_roles_y_proyeccion_cliente(pool: PgPool) {
    let api = preparar(&pool).await;
    let numero = tramo_de(&pool, DE_BAJIO).await;
    let propia = sembrar_nativa(
        &pool,
        MONITORISTA,
        AUTOR_SECRETO,
        2,
        "2026-12-01",
        "2026-12-31",
        "vpropia",
        vec![fila_interna(DE_BAJIO, numero, "LB-0202", "LB-201")],
    )
    .await;
    let ajena = sembrar_nativa(
        &pool,
        ADMIN,
        AUTOR_SECRETO,
        2,
        "2026-12-01",
        "2026-12-31",
        "vajena",
        vec![fila_interna(DE_BAJIO, numero, "LB-0202", "LB-201")],
    )
    .await;
    let datos_pares = json!([{
        "v": {"id": DE_BAJIO, "folio": "LB-0202", "economico": "LB-201"},
        "t": {"tramo_numero": numero, "origen": "León", "destino": "Celaya", "estado": "en_curso", "incidencias": [{}, {}]},
    }])
    .to_string();
    let heredado = sembrar_heredado(&pool, Some(2), &datos_pares).await;

    // Monitorista: solo su copia nativa, sin el heredado ni la de admin.
    let del_monitorista = api.ok(INFORMES, MONITORISTA).await;
    let ids: Vec<i64> = del_monitorista["informes"]
        .as_array()
        .unwrap()
        .iter()
        .map(|i| i["id"].as_i64().unwrap())
        .collect();
    assert_eq!(ids, [propia]);
    let resumen = &del_monitorista["informes"][0];
    assert_eq!(resumen["titulo"], TITULO_SECRETO);
    assert_eq!(resumen["origen"], "nativo");
    assert_eq!(resumen["puede_reemplazar"], true);
    assert_eq!(resumen["puede_retirar"], true);
    let detalle_ajeno = api.get(&informe(ajena), MONITORISTA).await;
    rechazada(&detalle_ajeno, 404, "no_encontrado");
    let detalle_heredado = api.get(&informe(heredado), MONITORISTA).await;
    rechazada(&detalle_heredado, 404, "no_encontrado");

    // Admin: todo, distinguido por origen; el heredado no se reemplaza.
    let del_admin = api.ok(INFORMES, ADMIN).await;
    // El escenario importado trae copias suyas: se acota al título sembrado.
    let por_id: std::collections::HashMap<i64, &Value> = del_admin["informes"]
        .as_array()
        .unwrap()
        .iter()
        .filter(|i| i["titulo"] == TITULO_SECRETO)
        .map(|i| (i["id"].as_i64().unwrap(), i))
        .collect();
    assert_eq!(por_id.len(), 3);
    assert_eq!(por_id[&heredado]["origen"], "heredado");
    assert_eq!(por_id[&heredado]["puede_reemplazar"], false);
    assert_eq!(por_id[&heredado]["puede_retirar"], true);
    // La de admin sí es suya: puede reemplazarla (no la del monitorista).
    assert_eq!(por_id[&ajena]["puede_reemplazar"], true);
    assert_eq!(por_id[&propia]["puede_reemplazar"], false);

    // Cliente lector: solo la proyección de su cliente, sin título libre
    // ni autor, y sin el heredado aunque el cliente coincida.
    let del_lector = api.ok(INFORMES, LECTOR_BAJIO).await;
    let informes = del_lector["informes"].as_array().unwrap();
    assert_eq!(informes.len(), 2);
    for resumen in informes {
        assert_eq!(resumen["titulo"], "Informe ejecutivo");
        assert_eq!(resumen["autor_nombre"], Value::Null);
        assert_eq!(resumen["origen"], Value::Null);
        assert_eq!(resumen["puede_reemplazar"], false);
        assert_eq!(resumen["puede_retirar"], false);
    }
    let detalle = api.ok(&informe(propia), LECTOR_BAJIO).await;
    assert_eq!(detalle["titulo"], "Informe ejecutivo");
    assert_eq!(detalle["autor_nombre"], Value::Null);
    let texto = detalle.to_string();
    assert!(!texto.contains(TITULO_SECRETO), "{texto}");
    assert!(!texto.contains(AUTOR_SECRETO), "{texto}");
    assert!(!texto.contains("telefono"), "{texto}");
    assert!(!texto.contains("operador_monitoreo"), "{texto}");
    // El heredado no llega al cliente ni pidiendo su detalle.
    let heredado_cliente = api.get(&informe(heredado), LECTOR_BAJIO).await;
    rechazada(&heredado_cliente, 404, "no_encontrado");
    // Sin acceso a otros clientes.
    let detalle_norte = api.get(&informe(propia), LECTOR_NORTE).await;
    rechazada(&detalle_norte, 404, "no_encontrado");

    // Guardar o eliminar como cliente: 403 sin tocar nada.
    let guardar = enviar_crudo(
        &api,
        LECTOR_BAJIO,
        Method::POST,
        INFORMES,
        Con::Clave(77),
        json!({"titulo": "X", "cliente_id": 2, "desde": "2026-12-01", "hasta": "2026-12-31", "version_consulta": "v"}).to_string(),
    )
    .await;
    rechazada(&guardar, 403, "sin_permiso");
    let eliminar = enviar_crudo(
        &api,
        EDITOR_BAJIO,
        Method::DELETE,
        &informe(propia),
        Con::Clave(78),
        String::new(),
    )
    .await;
    rechazada(&eliminar, 403, "sin_permiso");
    assert_eq!(
        contar(
            &pool,
            "SELECT count(*) FROM informes_guardados WHERE titulo = 'TituloReservadoDePrueba'",
        )
        .await,
        3
    );
}

#[sqlx::test(migrator = "tracker_api::db::MIGRATOR")]
async fn r21_sql_directo_como_tracker_app_no_escribe_la_proyeccion(pool: PgPool) {
    let _api = preparar(&pool).await;
    let mut conexion = pool.begin().await.unwrap();
    sqlx::query("SET LOCAL ROLE tracker_app")
        .execute(&mut *conexion)
        .await
        .unwrap();
    sqlx::query("SELECT set_config('tracker.usuario_id', '2', true)")
        .execute(&mut *conexion)
        .await
        .unwrap();
    let error = sqlx::query(
        "INSERT INTO informes_proyeccion (informe_id, cliente_id, desde, hasta, version, \
            creado_en, total_tramos, a_tiempo, con_retraso, en_ruta, programados, cancelados, \
            total_incidencias, detalle) \
         VALUES (999, 2, '2026-12-01', '2026-12-31', 'v', now(), 1, 0, 0, 1, 0, 0, 0, \
            '{\"filas\":[{\"telefono\":\"1\"}]}'::jsonb)",
    )
    .execute(&mut *conexion)
    .await
    .unwrap_err();
    let codigo = error.as_database_error().and_then(|d| d.code().clone());
    // Sin GRANT de escritura para tracker_app (42501) o, si lo hubiera, la
    // restricción de claves prohibidas (23514): nunca se cuela el teléfono.
    assert!(
        matches!(codigo.as_deref(), Some("42501" | "23514")),
        "codigo inesperado: {codigo:?} ({error})"
    );
    conexion.rollback().await.unwrap();
}

// ── R23 ─────────────────────────────────────────────────────────────────

#[sqlx::test(migrator = "tracker_api::db::MIGRATOR")]
async fn r23_listado_y_detalle_congelado(pool: PgPool) {
    let api = preparar(&pool).await;
    let numero = tramo_de(&pool, DE_BAJIO).await;
    let mut ids = Vec::new();
    for (dia, version) in [
        ("2026-12-03", "v1"),
        ("2026-12-10", "v2"),
        ("2026-12-20", "v3"),
    ] {
        // Periodo distinto por copia: si no, la unicidad vigente salta.
        let id = sembrar_nativa(
            &pool,
            MONITORISTA,
            AUTOR_SECRETO,
            2,
            dia,
            dia,
            version,
            vec![fila_interna(DE_BAJIO, numero, "LB-0202", "LB-201")],
        )
        .await;
        sqlx::query(
            "UPDATE informes_guardados SET fecha_creacion = $2::timestamptz, \
                        fecha_despacho = $2::date WHERE id = $1",
        )
        .bind(id)
        .bind(format!("{dia}T10:00:00-06:00"))
        .execute(&pool)
        .await
        .unwrap();
        sqlx::query(
            "UPDATE informes_control SET creado_en = $2::timestamptz WHERE informe_id = $1",
        )
        .bind(id)
        .bind(format!("{dia}T10:00:00-06:00"))
        .execute(&pool)
        .await
        .unwrap();
        sqlx::query(
            "UPDATE informes_proyeccion SET creado_en = $2::timestamptz WHERE informe_id = $1",
        )
        .bind(id)
        .bind(format!("{dia}T10:00:00-06:00"))
        .execute(&pool)
        .await
        .unwrap();
        ids.push(id);
    }

    // Filtrar antes de paginar: total correcto y orden descendente.
    let pagina1 = api
        .ok(
            &format!("{INFORMES}?clientes=2&pagina=1&limite=2"),
            MONITORISTA,
        )
        .await;
    assert_eq!(pagina1["total"], 3);
    assert_eq!(pagina1["pagina"], 1);
    assert_eq!(pagina1["limite"], 2);
    let filas1 = pagina1["informes"].as_array().unwrap();
    assert_eq!(filas1.len(), 2);
    assert_eq!(filas1[0]["id"], ids[2]);
    assert_eq!(filas1[1]["id"], ids[1]);
    // La lista no trae el JSON de detalle.
    assert_eq!(
        campos(&filas1[0]),
        [
            "autor_nombre",
            "cliente",
            "cliente_id",
            "creado_en",
            "desde",
            "detalle_disponible",
            "hasta",
            "id",
            "origen",
            "puede_reemplazar",
            "puede_retirar",
            "titulo",
            "totales",
            "version",
        ]
    );
    let pagina2 = api
        .ok(
            &format!("{INFORMES}?clientes=2&pagina=2&limite=2"),
            MONITORISTA,
        )
        .await;
    assert_eq!(pagina2["informes"][0]["id"], ids[0]);
    // Periodo que no se cruza: cero.
    let fuera = api
        .ok(
            &format!("{INFORMES}?desde=2027-01-01&hasta=2027-01-31"),
            MONITORISTA,
        )
        .await;
    assert_eq!(fuera["total"], 0);
    // Texto: por autor (solo monitoreo) y por económico del detalle.
    let por_autor = api
        .ok(&format!("{INFORMES}?q=reservado"), MONITORISTA)
        .await;
    assert_eq!(por_autor["total"], 3);
    let por_economico = api.ok(&format!("{INFORMES}?q=LB-201"), MONITORISTA).await;
    assert_eq!(por_economico["total"], 3);
    let por_unidad = api
        .ok(&format!("{INFORMES}?unidad=99999"), MONITORISTA)
        .await;
    assert_eq!(por_unidad["total"], 0);
    let con_incidencias = api
        .ok(&format!("{INFORMES}?con_incidencias=true"), MONITORISTA)
        .await;
    assert_eq!(con_incidencias["total"], 3);
    let sin_incidencias = api
        .ok(&format!("{INFORMES}?con_incidencias=false"), MONITORISTA)
        .await;
    assert_eq!(sin_incidencias["total"], 3);

    // El detalle conserva lo guardado aunque el viaje cambie después.
    let antes = api.ok(&informe(ids[0]), MONITORISTA).await;
    assert_eq!(antes["detalle"]["filas"][0]["folio"], "LB-0202");
    sql(&pool, "UPDATE viajes SET folio = 'CAMBIADO' WHERE id = 5").await;
    let despues = api.ok(&informe(ids[0]), MONITORISTA).await;
    assert_eq!(despues["detalle"]["filas"][0]["folio"], "LB-0202");
    assert_eq!(despues["detalle"]["total"], 1);
    assert_eq!(despues["tipos_incidencia"][0]["tipo"], "Demora");
    assert_eq!(despues["tipos_incidencia"][0]["cantidad"], 1);
}

// ── R24 ─────────────────────────────────────────────────────────────────

#[sqlx::test(migrator = "tracker_api::db::MIGRATOR")]
async fn r24_historico_con_pertenencia_incierta(pool: PgPool) {
    let api = preparar(&pool).await;
    let numero = tramo_de(&pool, DE_BAJIO).await;
    let numero_norte = tramo_de(&pool, DEL_NORTE).await;

    // Par valido: el resumen conserva los contadores originales guardados.
    let pares = json!([{
        "v": {"id": DE_BAJIO, "folio": "LB-0202", "economico": "LB-201"},
        "t": {"tramo_numero": numero, "origen": "León", "destino": "Celaya",
              "estado": "en_curso", "incidencias": [{}, {}]},
    }])
    .to_string();
    let valido = sembrar_heredado(&pool, Some(2), &pares).await;
    let detalle = api.ok(&informe(valido), ADMIN).await;
    assert_eq!(detalle["origen"], "heredado");
    assert_eq!(detalle["totales"]["total_tramos"], 7);
    assert_eq!(detalle["totales"]["a_tiempo"], 3);
    assert_eq!(detalle["detalle_disponible"], true);
    assert_eq!(detalle["detalle"]["filas"][0]["folio"], "LB-0202");
    assert_eq!(detalle["detalle"]["filas"][0]["economico"], "LB-201");
    assert_eq!(detalle["detalle"]["filas"][0]["ruta"], "León → Celaya");
    assert_eq!(detalle["detalle"]["filas"][0]["incidencias"], 2);
    assert_eq!(detalle["calculado_en"], Value::Null);

    // Fila plana valida.
    let planas = json!([{
        "viajeId": DE_BAJIO, "tramoNumero": numero, "folio": "LB-0202",
        "unidad": "LB-201", "estatus": "En ruta", "incidencias": 2,
    }])
    .to_string();
    let plano = sembrar_heredado(&pool, Some(2), &planas).await;
    let detalle_plano = api.ok(&informe(plano), ADMIN).await;
    assert_eq!(detalle_plano["detalle_disponible"], true);
    assert_eq!(detalle_plano["detalle"]["filas"][0]["estado"], "En ruta");

    // Pertenencia ajena: el viaje es del otro cliente.
    let ajeno = json!([{
        "v": {"id": DEL_NORTE, "folio": "TN-1"},
        "t": {"tramo_numero": numero_norte, "estado": "en_curso"},
    }])
    .to_string();
    let incierto = sembrar_heredado(&pool, Some(2), &ajeno).await;
    let resumen = api.ok(&informe(incierto), ADMIN).await;
    assert_eq!(resumen["detalle_disponible"], false);
    assert_eq!(resumen["detalle"], Value::Null);
    assert_eq!(resumen["totales"]["total_tramos"], 7);
    let texto = resumen.to_string();
    assert!(!texto.contains("TN-1"), "{texto}");

    // Cliente nulo y estructura invalida: solo el resumen administrativo.
    let sin_cliente = sembrar_heredado(&pool, None, &pares).await;
    let resumen2 = api.ok(&informe(sin_cliente), ADMIN).await;
    assert_eq!(resumen2["detalle_disponible"], false);
    assert_eq!(resumen2["detalle"], Value::Null);
    let roto = sembrar_heredado(&pool, Some(2), "no es json").await;
    let resumen3 = api.ok(&informe(roto), ADMIN).await;
    assert_eq!(resumen3["detalle_disponible"], false);
    assert_eq!(resumen3["detalle"], Value::Null);
}

// ── R25 ─────────────────────────────────────────────────────────────────

#[sqlx::test(migrator = "tracker_api::db::MIGRATOR")]
async fn r25_retiro_con_version(pool: PgPool) {
    let api = preparar(&pool).await;
    let numero = tramo_de(&pool, DE_BAJIO).await;
    let propia = sembrar_nativa(
        &pool,
        MONITORISTA,
        AUTOR_SECRETO,
        2,
        "2026-12-01",
        "2026-12-31",
        "vpropia",
        vec![fila_interna(DE_BAJIO, numero, "LB-0202", "LB-201")],
    )
    .await;
    let viajes_antes = contar(&pool, "SELECT count(*) FROM viajes").await;

    // Sin If-Match: 400 de versión requerida.
    let sin_version = enviar_crudo(
        &api,
        MONITORISTA,
        Method::DELETE,
        &informe(propia),
        Con::Clave(90),
        String::new(),
    )
    .await;
    assert_eq!(sin_version.estado, 400, "{}", sin_version.texto);

    // Version vieja: 409 y la copia sigue viva (con la clave y el If-Match
    // que fija retirar_con mas abajo; aqui solo se aserta el 400 sin clave).
    let vieja = enviar_crudo(
        &api,
        MONITORISTA,
        Method::DELETE,
        &informe(propia),
        Con::Version("\"otra\""),
        String::new(),
    )
    .await;
    // Con::Version no lleva clave; el extractor la exige primero.
    assert_eq!(vieja.estado, 400, "{}", vieja.texto);

    async fn retirar_con(
        api: &Api,
        usuario: i64,
        id: i64,
        clave: u32,
        version: &str,
    ) -> comun::lectura::Respuesta {
        let peticion = axum::http::Request::builder()
            .method(Method::DELETE)
            .uri(informe(id))
            .header(
                axum::http::header::AUTHORIZATION,
                format!("Bearer {}", api.token_de(usuario, true)),
            )
            .header(
                "Idempotency-Key",
                format!("f90dc550-2379-48db-8b8c-{clave:012}"),
            )
            .header("If-Match", format!("\"{version}\""));
        let (partes, contenido) = api
            .app
            .clone()
            .oneshot(peticion.body(axum::body::Body::empty()).unwrap())
            .await
            .unwrap()
            .into_parts();
        let contenido = axum::body::to_bytes(contenido, usize::MAX).await.unwrap();
        comun::lectura::Respuesta {
            estado: partes.status,
            cabeceras: partes.headers,
            texto: String::from_utf8(contenido.to_vec()).unwrap(),
        }
    }

    let respuesta_vieja = retirar_con(&api, MONITORISTA, propia, 92, "otra").await;
    rechazada(&respuesta_vieja, 409, "conflicto");
    assert_eq!(api.ok(&informe(propia), MONITORISTA).await["id"], propia);

    let retirada = retirar_con(&api, MONITORISTA, propia, 93, "vpropia").await;
    let cuerpo = comprobar(&retirada, 200);
    assert_eq!(cuerpo["id"], propia);
    assert!(cuerpo["retirado_en"].as_str().unwrap().contains("-06:00"));

    // Ya no sale en lista ni detalle; una peticion nueva sobre el retirado
    // devuelve 404 y el evento quedo una sola vez.
    assert_eq!(api.ok(INFORMES, MONITORISTA).await["total"], 0);
    let detalle = api.get(&informe(propia), MONITORISTA).await;
    rechazada(&detalle, 404, "no_encontrado");
    let otra_vez = retirar_con(&api, MONITORISTA, propia, 94, "vpropia").await;
    rechazada(&otra_vez, 404, "no_encontrado");
    assert_eq!(
        contar(
            &pool,
            "SELECT count(*) FROM bitacora_eventos \
              WHERE entidad = 'informe' AND accion = 'informe_retirado'",
        )
        .await,
        1
    );
    assert_eq!(
        contar(&pool, "SELECT count(*) FROM viajes").await,
        viajes_antes
    );

    // Admin retira un heredado con la version de su resumen.
    let pares = json!([{
        "v": {"id": DE_BAJIO, "folio": "LB-0202"},
        "t": {"tramo_numero": numero, "estado": "en_curso"},
    }])
    .to_string();
    let heredado = sembrar_heredado(&pool, Some(2), &pares).await;
    let resumen = api.ok(&informe(heredado), ADMIN).await;
    let version_heredada = resumen["version"].as_str().unwrap().to_string();
    let retirado_heredado = retirar_con(&api, ADMIN, heredado, 95, &version_heredada).await;
    comprobar(&retirado_heredado, 200);
    let lista_admin = api.ok(INFORMES, ADMIN).await;
    assert!(
        !lista_admin["informes"]
            .as_array()
            .unwrap()
            .iter()
            .any(|i| i["id"] == heredado)
    );
}

// ── R22 ─────────────────────────────────────────────────────────────────

/// Un viaje del periodo con un tramo en curso que sale el 16.
async fn sembrar_periodo(pool: &PgPool) {
    sql(
        pool,
        "INSERT INTO unidades (id, cliente_id, economico) VALUES (201, 2, 'U-201') \
         ON CONFLICT (id) DO NOTHING; \
         INSERT INTO viajes (id, cliente_id, unidad_id, folio, fecha_inicio, fecha_fin, estado, \
            created_by_usuario_id, created_at, updated_at) VALUES \
          (1101, 2, 201, 'PER-G', DATE '2026-12-16', DATE '2026-12-16', 'en_curso', 1, now(), now()); \
         INSERT INTO viaje_tramos (id, viaje_id, tramo_numero, estado, ruta, origen, lugar_carga, \
            destino, salida_patio, cita_carga, salida_carga, descarga_programada, requiere_regreso_origen, \
            created_at, updated_at) VALUES \
          (2101, 1101, 1, 'en_curso', 'LEO-CEL', 'Patio León', 'Planta Silao', 'Bodega Celaya', \
           '2026-12-16 08:00-06', '2026-12-16 09:00-06', NULL, '2026-12-16 20:00-06', false, now(), now())",
    )
    .await;
}

async fn vista_ejecutivo(api: &Api, usuario: i64) -> Value {
    api.ok(
        "/api/v2/viajes?vista_informe=ejecutivo&desde=2026-12-16&hasta=2026-12-16&clientes=2",
        usuario,
    )
    .await["informe"]
        .clone()
}

fn cuerpo_guardar(titulo: &str, version: &str) -> Value {
    json!({
        "titulo": titulo,
        "cliente_id": 2,
        "desde": "2026-12-16",
        "hasta": "2026-12-16",
        "version_consulta": version,
    })
}

async fn post_guardar(
    api: &Api,
    usuario: i64,
    clave: u32,
    cuerpo: Value,
) -> comun::lectura::Respuesta {
    enviar_crudo(
        api,
        usuario,
        Method::POST,
        INFORMES,
        Con::Clave(clave),
        cuerpo.to_string(),
    )
    .await
}

fn clave_uuid(n: u32) -> String {
    format!("f90dc550-2379-48db-8b8c-{n:012}")
}

async fn reemplazar_peticion(
    api: &Api,
    usuario: i64,
    id: i64,
    clave: u32,
    version_esperada: &str,
    cuerpo: Value,
) -> comun::lectura::Respuesta {
    let peticion = axum::http::Request::builder()
        .method(Method::PUT)
        .uri(informe(id))
        .header(
            axum::http::header::AUTHORIZATION,
            format!("Bearer {}", api.token_de(usuario, true)),
        )
        .header(axum::http::header::CONTENT_TYPE, "application/json")
        .header("Idempotency-Key", clave_uuid(clave))
        .header("If-Match", format!("\"{version_esperada}\""));
    let (partes, contenido) = api
        .app
        .clone()
        .oneshot(
            peticion
                .body(axum::body::Body::from(cuerpo.to_string()))
                .unwrap(),
        )
        .await
        .unwrap()
        .into_parts();
    let contenido = axum::body::to_bytes(contenido, usize::MAX).await.unwrap();
    comun::lectura::Respuesta {
        estado: partes.status,
        cabeceras: partes.headers,
        texto: String::from_utf8(contenido.to_vec()).unwrap(),
    }
}

#[sqlx::test(migrator = "tracker_api::db::MIGRATOR")]
async fn r22_guardar_recalcula_y_compara_version(pool: PgPool) {
    let api = preparar(&pool).await;
    sembrar_periodo(&pool).await;
    let version = (vista_ejecutivo(&api, MONITORISTA).await)["version_consulta"]
        .as_str()
        .unwrap()
        .to_string();

    // Título vacío y cuerpo que impone filas: 400, sin copia.
    let sin_titulo = post_guardar(&api, MONITORISTA, 201, cuerpo_guardar("  ", &version)).await;
    rechazada(&sin_titulo, 400, "datos_invalidos");
    let impone = post_guardar(
        &api,
        MONITORISTA,
        202,
        json!({
            "titulo": "X", "cliente_id": 2, "desde": "2026-12-16", "hasta": "2026-12-16",
            "version_consulta": version, "filas": [], "autor_nombre": "Yo",
        }),
    )
    .await;
    rechazada(&impone, 400, "datos_invalidos");

    let guardada = post_guardar(
        &api,
        MONITORISTA,
        203,
        cuerpo_guardar("Mi informe", &version),
    )
    .await;
    let resumen = comprobar(&guardada, 201);
    assert_eq!(resumen["titulo"], "Mi informe");
    assert_eq!(resumen["version"], version);
    assert_eq!(resumen["totales"]["total_tramos"], 1);
    assert_eq!(resumen["puede_reemplazar"], true);
    let id = resumen["id"].as_i64().unwrap();

    // Reintento con la misma clave y el mismo cuerpo: la misma copia.
    let repetida = post_guardar(
        &api,
        MONITORISTA,
        203,
        cuerpo_guardar("Mi informe", &version),
    )
    .await;
    assert_eq!(comprobar(&repetida, 201)["id"], id);
    assert_eq!(
        contar(&pool, "SELECT count(*) FROM informes_control WHERE nativo").await,
        1
    );

    // La misma identidad con otra clave choca con la copia vigente: 409.
    let duplicada =
        post_guardar(&api, MONITORISTA, 204, cuerpo_guardar("Otra vez", &version)).await;
    rechazada(&duplicada, 409, "conflicto");

    // Si el cálculo varió desde la consulta, guardar con la version vieja
    // da 409 y no sobrescribe: el tramo sale del periodo.
    sql(
        &pool,
        "UPDATE viaje_tramos SET salida_patio = '2026-12-17 08:00-06', destino = 'Otro destino' WHERE id = 2101",
    )
    .await;
    let version_nueva = (vista_ejecutivo(&api, MONITORISTA).await)["version_consulta"]
        .as_str()
        .unwrap()
        .to_string();
    assert_ne!(version_nueva, version);
    let tardada = post_guardar(
        &api,
        MONITORISTA,
        205,
        cuerpo_guardar("Mi informe", &version),
    )
    .await;
    rechazada(&tardada, 409, "conflicto");
    let detalle = api.ok(&informe(id), MONITORISTA).await;
    assert_eq!(detalle["version"], version);
    assert_eq!(detalle["detalle"]["filas"][0]["destino"], "Bodega Celaya");
}

#[sqlx::test(migrator = "tracker_api::db::MIGRATOR")]
async fn r22_reemplazar_con_version_y_recibo(pool: PgPool) {
    let api = preparar(&pool).await;
    sembrar_periodo(&pool).await;
    let version1 = (vista_ejecutivo(&api, MONITORISTA).await)["version_consulta"]
        .as_str()
        .unwrap()
        .to_string();
    let guardada = post_guardar(&api, MONITORISTA, 301, cuerpo_guardar("Primera", &version1)).await;
    let resumen = comprobar(&guardada, 201);
    let id = resumen["id"].as_i64().unwrap();
    let creado_en = resumen["creado_en"].as_str().unwrap().to_string();

    // Cambia un dato proyectado: la version de consulta ya no es la misma.
    sql(
        &pool,
        "UPDATE viaje_tramos SET destino = 'Bodega Norte' WHERE id = 2101",
    )
    .await;
    let version2 = (vista_ejecutivo(&api, MONITORISTA).await)["version_consulta"]
        .as_str()
        .unwrap()
        .to_string();
    assert_ne!(version2, version1);

    // If-Match viejo y version_consulta vieja: 409 sin tocar la copia.
    let vieja = reemplazar_peticion(
        &api,
        MONITORISTA,
        id,
        302,
        &version1,
        cuerpo_guardar("Segunda", &version1),
    )
    .await;
    rechazada(&vieja, 409, "conflicto");

    // Con la version de la consulta nueva y el If-Match de la copia: 200.
    let nueva = reemplazar_peticion(
        &api,
        MONITORISTA,
        id,
        303,
        &version1,
        cuerpo_guardar("Segunda", &version2),
    )
    .await;
    let resumen2 = comprobar(&nueva, 200);
    assert_eq!(resumen2["id"], id);
    assert_eq!(resumen2["version"], version2);
    assert_eq!(resumen2["creado_en"], creado_en);
    assert_eq!(resumen2["titulo"], "Segunda");

    // La misma peticion (misma clave) devuelve lo mismo sin reescribir.
    let repetida = reemplazar_peticion(
        &api,
        MONITORISTA,
        id,
        303,
        &version1,
        cuerpo_guardar("Segunda", &version2),
    )
    .await;
    assert_eq!(comprobar(&repetida, 200)["version"], version2);
    assert_eq!(
        contar(
            &pool,
            "SELECT count(*) FROM bitacora_eventos \
              WHERE entidad = 'informe' AND accion = 'informe_reemplazado'",
        )
        .await,
        1
    );

    // Otro autor no reemplaza la copia: para el no existe.
    let ajena = reemplazar_peticion(
        &api,
        ADMIN,
        id,
        304,
        &version2,
        cuerpo_guardar("Ajena", &version2),
    )
    .await;
    rechazada(&ajena, 404, "no_encontrado");

    // Y el detalle ya refleja el destino nuevo, congelado en la copia.
    let detalle = api.ok(&informe(id), MONITORISTA).await;
    assert_eq!(detalle["detalle"]["filas"][0]["destino"], "Bodega Norte");
}

#[sqlx::test(migrator = "tracker_api::db::MIGRATOR")]
async fn r22_tope_no_sobreescribe_la_copia_previa(pool: PgPool) {
    let api = preparar(&pool).await;
    sembrar_periodo(&pool).await;
    let version1 = (vista_ejecutivo(&api, MONITORISTA).await)["version_consulta"]
        .as_str()
        .unwrap()
        .to_string();
    let guardada = post_guardar(&api, MONITORISTA, 401, cuerpo_guardar("Base", &version1)).await;
    let id = comprobar(&guardada, 201)["id"].as_i64().unwrap();

    // La seleccion pasa el tope de 10 000 tramos.
    sql(
        &pool,
        "INSERT INTO viaje_tramos (id, viaje_id, tramo_numero, estado, ruta, origen, lugar_carga, \
            destino, salida_patio, requiere_regreso_origen, created_at, updated_at) \
         SELECT 3000 + g, 1101, g + 1, 'en_curso', 'LEO-CEL', 'Patio León', 'Planta Silao', \
            'Bodega Celaya', '2026-12-16 08:00-06', false, now(), now() \
           FROM generate_series(1, 10001) AS g",
    )
    .await;
    let version2 = (vista_ejecutivo(&api, MONITORISTA).await)["version_consulta"]
        .as_str()
        .unwrap()
        .to_string();
    let sobre_tope = post_guardar(&api, MONITORISTA, 402, cuerpo_guardar("Base", &version2)).await;
    rechazada(&sobre_tope, 413, "limite_excedido");

    // La copia previa sigue intacta.
    let detalle = api.ok(&informe(id), MONITORISTA).await;
    assert_eq!(detalle["version"], version1);
    assert_eq!(detalle["totales"]["total_tramos"], 1);
}

#[sqlx::test(migrator = "tracker_api::db::MIGRATOR")]
async fn r22_seleccion_vacia_y_fase_apagada_antes_del_400(pool: PgPool) {
    let api = preparar(&pool).await;
    sembrar_periodo(&pool).await;

    // Seleccion vacia (periodo sin tramos): 400, ninguna copia.
    let vacia = api
        .ok(
            "/api/v2/viajes?vista_informe=ejecutivo&desde=2030-01-01&hasta=2030-01-02&clientes=2",
            MONITORISTA,
        )
        .await;
    let version_vacia = vacia["informe"]["version_consulta"]
        .as_str()
        .unwrap()
        .to_string();
    let guardar_vacia = enviar_crudo(
        &api,
        MONITORISTA,
        Method::POST,
        INFORMES,
        Con::Clave(501),
        json!({
            "titulo": "Vacío", "cliente_id": 2,
            "desde": "2030-01-01", "hasta": "2030-01-02",
            "version_consulta": version_vacia,
        })
        .to_string(),
    )
    .await;
    rechazada(&guardar_vacia, 400, "datos_invalidos");
    assert_eq!(
        contar(&pool, "SELECT count(*) FROM informes_control WHERE nativo").await,
        0
    );

    // Con la capacidad apagada manda el 503 aunque el titulo sea invalido.
    fase(&pool, false).await;
    let apagada = post_guardar(&api, MONITORISTA, 502, cuerpo_guardar("", "cualquiera")).await;
    rechazada(&apagada, 503, "solo_lectura");
    assert_eq!(
        contar(&pool, "SELECT count(*) FROM informes_control WHERE nativo").await,
        0
    );
}

#[sqlx::test(migrator = "tracker_api::db::MIGRATOR")]
async fn r22_rol_perdido_a_media_peticion_es_403_no_500(pool: PgPool) {
    let _api = preparar(&pool).await;
    use tracker_api::{
        casos::informes::guardados::{InformeNuevoEntrada, guardar},
        domain::roles::{Rol, Usuario},
        error::AppError,
    };
    let cambiado = Usuario {
        id: MONITORISTA,
        rol: Rol::ClienteLector,
        clientes: vec![2],
    };
    let entrada = InformeNuevoEntrada {
        titulo: "X".to_string(),
        cliente_id: 2,
        desde: "2026-12-16".to_string(),
        hasta: "2026-12-16".to_string(),
        unidad: None,
        estado: None,
        version_consulta: "v".to_string(),
    };
    let error = guardar(
        &pool,
        &cambiado,
        clave_uuid(601),
        &entrada,
        &json!({"titulo": "X"}),
        1797000000,
    )
    .await
    .unwrap_err();
    assert!(matches!(error, AppError::SinPermiso), "{error:?}");
}

// ── Vuelta 2h ───────────────────────────────────────────────────────────

fn fecha_mas_dias(dias: i64) -> String {
    // 2026-01-01 + n días, sin calendario de apoyo.
    let mut anio: i64 = 2026;
    let mut mes: u32 = 1;
    let mut dia: u32 = 1;
    for _ in 0..dias {
        dia += 1;
        let dias_mes = match mes {
            1 | 3 | 5 | 7 | 8 | 10 | 12 => 31,
            4 | 6 | 9 | 11 => 30,
            2 => {
                if (anio % 4 == 0 && anio % 100 != 0) || anio % 400 == 0 {
                    29
                } else {
                    28
                }
            }
            _ => 30,
        };
        if dia > dias_mes {
            dia = 1;
            mes += 1;
            if mes > 12 {
                mes = 1;
                anio += 1;
            }
        }
    }
    format!("{anio:04}-{mes:02}-{dia:02}")
}

#[sqlx::test(migrator = "tracker_api::db::MIGRATOR")]
async fn r23_pagina_no_lee_detalles_ajenos(pool: PgPool) {
    let api = preparar(&pool).await;
    let numero = tramo_de(&pool, DE_BAJIO).await;
    let mut ids = Vec::new();
    for i in 0..200_i64 {
        let dia = fecha_mas_dias(i);
        let id = sembrar_nativa(
            &pool,
            MONITORISTA,
            AUTOR_SECRETO,
            2,
            &dia,
            &dia,
            &format!("v{i}"),
            vec![fila_interna(DE_BAJIO, numero, "LB-0202", "LB-201")],
        )
        .await;
        ids.push(id);
    }
    // La copia más antigua (fuera de la primera página) trae un detalle
    // que no se puede leer: la página 1 ni siquiera debe tocarlo.
    sqlx::query("UPDATE informes_guardados SET datos_informe = '{\"filas\":[' WHERE id = $1")
        .bind(ids[0])
        .execute(&pool)
        .await
        .unwrap();

    let pagina1 = api
        .ok(&format!("{INFORMES}?pagina=1&limite=50"), MONITORISTA)
        .await;
    assert_eq!(pagina1["total"], 200);
    let filas = pagina1["informes"].as_array().unwrap();
    assert_eq!(filas.len(), 50);
    assert_eq!(filas[0]["id"], ids[199]);
    assert_eq!(filas[49]["id"], ids[150]);

    // Y la página sí la resuelve el índice de creación, como tracker_app.
    let mut conexion = pool.begin().await.unwrap();
    sqlx::query("SET LOCAL ROLE tracker_app")
        .execute(&mut *conexion)
        .await
        .unwrap();
    sqlx::query("SELECT set_config('tracker.usuario_id', '2', true)")
        .execute(&mut *conexion)
        .await
        .unwrap();
    sqlx::query("SET LOCAL enable_seqscan = off")
        .execute(&mut *conexion)
        .await
        .unwrap();
    let filas_plan: Vec<String> = sqlx::query_scalar(
        "EXPLAIN SELECT id FROM informes_guardados \
          ORDER BY fecha_creacion DESC, id DESC LIMIT 50",
    )
    .fetch_all(&mut *conexion)
    .await
    .unwrap();
    let plan = filas_plan.join("\n");
    assert!(plan.contains("idx_informes_guardados_creacion"), "{plan}");
    conexion.rollback().await.unwrap();
}

#[sqlx::test(migrator = "tracker_api::db::MIGRATOR")]
async fn r23_q_acentos_y_comodines_literales(pool: PgPool) {
    let api = preparar(&pool).await;
    let numero = tramo_de(&pool, DE_BAJIO).await;
    let leon = sembrar_nativa_titulo(
        &pool,
        MONITORISTA,
        AUTOR_SECRETO,
        2,
        "2026-12-01",
        "2026-12-31",
        "vleon",
        vec![fila_interna(DE_BAJIO, numero, "LB-0202", "LB-201")],
        "Informe LEÓN",
    )
    .await;
    let cuando = sembrar_nativa_titulo(
        &pool,
        MONITORISTA,
        AUTOR_SECRETO,
        2,
        "2026-12-02",
        "2026-12-31",
        "vna",
        vec![fila_interna(DE_BAJIO, numero, "LB-0202", "LB-201")],
        "Ñandú 100%_real",
    )
    .await;

    let buscar = |q: &str| format!("{INFORMES}?q={q}");
    // «leon» encuentra «LEÓN» y «LEÓN» en mayúsculas también.
    for consulta in ["leon", "LE%C3%93N"] {
        let lista = api.ok(&buscar(consulta), MONITORISTA).await;
        assert_eq!(lista["total"], 1, "q={consulta}: {lista}");
        assert_eq!(lista["informes"][0]["id"], leon);
    }
    // «ñandu» y «NANDU» encuentran «Ñandú 100%_real».
    for consulta in ["%C3%B1andu", "NANDU"] {
        let lista = api.ok(&buscar(consulta), MONITORISTA).await;
        assert_eq!(lista["total"], 1, "q={consulta}: {lista}");
        assert_eq!(lista["informes"][0]["id"], cuando);
    }
    // % y _ son literales, no comodines: solo la copia que los trae.
    for consulta in ["%25", "_"] {
        let lista = api.ok(&buscar(consulta), MONITORISTA).await;
        assert_eq!(lista["total"], 1, "q={consulta}: {lista}");
        assert_eq!(lista["informes"][0]["id"], cuando);
    }

    // En un heredado la búsqueda compare el detalle ya leído: «leon» en
    // minúsculas encuentra «LEÓN» también ahí (normalización del caso).
    let pares = json!([{
        "v": {"id": DE_BAJIO, "folio": "LB-0202", "economico": "LB-201"},
        "t": {"tramo_numero": numero, "estado": "en_curso"},
    }])
    .to_string();
    let heredado_leon = sembrar_heredado(&pool, Some(2), &pares).await;
    sqlx::query("UPDATE informes_guardados SET titulo = 'Informe LEÓN' WHERE id = $1")
        .bind(heredado_leon)
        .execute(&pool)
        .await
        .unwrap();
    let lista_admin = api.ok(&buscar("leon"), ADMIN).await;
    assert!(
        lista_admin["informes"]
            .as_array()
            .unwrap()
            .iter()
            .any(|i| i["id"] == heredado_leon),
        "{lista_admin}"
    );
}

#[sqlx::test(migrator = "tracker_api::db::MIGRATOR")]
async fn r24_error_de_base_en_pertenencia_se_propaga(pool: PgPool) {
    let api = preparar(&pool).await;
    let numero = tramo_de(&pool, DE_BAJIO).await;
    let pares = json!([{
        "v": {"id": DE_BAJIO, "folio": "LB-0202"},
        "t": {"tramo_numero": numero, "estado": "en_curso"},
    }])
    .to_string();
    let heredado = sembrar_heredado(&pool, Some(2), &pares).await;
    assert_eq!(
        api.ok(&informe(heredado), ADMIN).await["detalle_disponible"],
        true
    );

    // Sin permiso de lectura sobre los tramos, la comprobación de
    // pertenencia falla en la base: eso es un 500, no «sin detalle».
    sqlx::query("REVOKE SELECT ON viaje_tramos FROM tracker_app")
        .execute(&pool)
        .await
        .unwrap();
    let respuesta = api.get(&informe(heredado), ADMIN).await;
    rechazada(&respuesta, 500, "error_interno");
    sqlx::query("GRANT SELECT ON viaje_tramos TO tracker_app")
        .execute(&pool)
        .await
        .unwrap();
    assert_eq!(
        api.ok(&informe(heredado), ADMIN).await["detalle_disponible"],
        true
    );
}

#[sqlx::test(migrator = "tracker_api::db::MIGRATOR")]
async fn r21_tipos_de_incidencia_en_la_proyeccion_sin_texto_libre(pool: PgPool) {
    let api = preparar(&pool).await;
    sembrar_periodo(&pool).await;
    sql(
        &pool,
        "INSERT INTO viaje_incidencias (id, viaje_id, tramo_id, tipo, severidad, fecha, creado_por) \
         VALUES (9101, 1101, 2101, 'Se ponchó una llanta en la carretera', 'media', now(), 2); \
         INSERT INTO estados_incidencia (origen, incidencia_id, estado, anulada, importada) \
         VALUES ('viaje', 9101, 'abierta', false, false)",
    )
    .await;

    let version = (vista_ejecutivo(&api, MONITORISTA).await)["version_consulta"]
        .as_str()
        .unwrap()
        .to_string();
    let guardada = post_guardar(
        &api,
        MONITORISTA,
        701,
        cuerpo_guardar("Con incidencia", &version),
    )
    .await;
    let id = comprobar(&guardada, 201)["id"].as_i64().unwrap();

    let detalle = api.ok(&informe(id), LECTOR_BAJIO).await;
    assert_eq!(detalle["totales"]["total_incidencias"], 1);
    let tipos = detalle["tipos_incidencia"].as_array().unwrap();
    assert_eq!(tipos.len(), 1, "{detalle}");
    assert_eq!(tipos[0]["tipo"], "Otro");
    assert_eq!(tipos[0]["cantidad"], tipos[0]["cantidad"].as_i64().unwrap());
    let suma_tipos: i64 = tipos.iter().map(|t| t["cantidad"].as_i64().unwrap()).sum();
    assert_eq!(
        suma_tipos,
        detalle["totales"]["total_incidencias"].as_i64().unwrap()
    );
    let texto = detalle.to_string();
    assert!(!texto.contains("Se ponchó"), "{texto}");
}

#[sqlx::test(migrator = "tracker_api::db::MIGRATOR")]
async fn r21_copia_del_cliente_sin_viaje_id(pool: PgPool) {
    let api = preparar(&pool).await;
    sembrar_periodo(&pool).await;
    let version = (vista_ejecutivo(&api, MONITORISTA).await)["version_consulta"]
        .as_str()
        .unwrap()
        .to_string();
    let guardada = post_guardar(&api, MONITORISTA, 901, cuerpo_guardar("Sin ids", &version)).await;
    let id = comprobar(&guardada, 201)["id"].as_i64().unwrap();

    // Ni guardado ni devuelto: la proyección no lleva viaje_id.
    let detalle_texto: String =
        sqlx::query_scalar("SELECT detalle::text FROM informes_proyeccion WHERE informe_id = $1")
            .bind(id)
            .fetch_one(&pool)
            .await
            .unwrap();
    assert!(!detalle_texto.contains("viaje_id"), "{detalle_texto}");
    let detalle = api.ok(&informe(id), LECTOR_BAJIO).await;
    let filas = detalle["detalle"]["filas"].as_array().unwrap();
    assert!(!filas.is_empty());
    for fila in filas {
        assert_eq!(fila["viaje_id"], Value::Null, "{fila}");
    }
    // Monitoreo sí conserva su detalle interno completo.
    let interno = api.ok(&informe(id), MONITORISTA).await;
    assert_eq!(interno["detalle"]["filas"][0]["viaje_id"], 1101);
}

#[sqlx::test(migrator = "tracker_api::db::MIGRATOR")]
async fn r22_copia_repetida_409_da_referencia_a_la_existente(pool: PgPool) {
    let api = preparar(&pool).await;
    sembrar_periodo(&pool).await;
    let version = (vista_ejecutivo(&api, MONITORISTA).await)["version_consulta"]
        .as_str()
        .unwrap()
        .to_string();
    let guardada = post_guardar(
        &api,
        MONITORISTA,
        911,
        cuerpo_guardar("Referenciada", &version),
    )
    .await;
    let resumen = comprobar(&guardada, 201);
    let id = resumen["id"].as_i64().unwrap();
    let version_copia = resumen["version"].as_str().unwrap().to_string();

    let repetida = post_guardar(
        &api,
        MONITORISTA,
        912,
        cuerpo_guardar("Referenciada otra vez", &version),
    )
    .await;
    rechazada(&repetida, 409, "conflicto");
    let cuerpo = repetida.json();
    assert_eq!(cuerpo["error"]["informe_id"], id, "{cuerpo}");
    assert_eq!(cuerpo["error"]["version"], version_copia, "{cuerpo}");
}

#[sqlx::test(migrator = "tracker_api::db::MIGRATOR")]
async fn r22_estado_invalido_es_400_no_500(pool: PgPool) {
    let api = preparar(&pool).await;
    sembrar_periodo(&pool).await;
    let version = (vista_ejecutivo(&api, MONITORISTA).await)["version_consulta"]
        .as_str()
        .unwrap()
        .to_string();
    let mut cuerpo = cuerpo_guardar("Con estado", &version);
    cuerpo["estado"] = json!("inventado");
    let respuesta = enviar_crudo(
        &api,
        MONITORISTA,
        Method::POST,
        INFORMES,
        Con::Clave(921),
        cuerpo.to_string(),
    )
    .await;
    rechazada(&respuesta, 400, "datos_invalidos");
    assert_eq!(
        contar(&pool, "SELECT count(*) FROM informes_control WHERE nativo").await,
        0
    );
}
