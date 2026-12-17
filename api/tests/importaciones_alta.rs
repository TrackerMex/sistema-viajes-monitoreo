//! Aplicar el lote validado (migracion-importar-informes, R16): una
//! función que recibe la transacción abierta y la `Revision`, y deja los
//! viajes programados, sus despachos y los eventos, todo o nada.

#![allow(clippy::expect_used, clippy::unwrap_used)]

mod comun;

use sqlx::PgPool;
use tracker_api::casos::importaciones::aplicar;
use tracker_api::db::sesion::transaccion_de_usuario;
use tracker_api::domain::fechas::Fecha;
use tracker_api::domain::horarios::Instante;
use tracker_api::domain::importaciones::revision::{
    Revision, UnidadDelViaje, UnidadPorCrear, ViajePorImportar,
};
use tracker_api::domain::programacion::DatosDeTramo;
use tracker_api::domain::roles::{Rol, Usuario};
use tracker_api::error::AppError;

const ADMIN_ID: i64 = 991;
const LECTOR_ID: i64 = 994;
const OP: i64 = 9601;
const OP_OTRO: i64 = 9602;
const UNIDAD_EXISTENTE: i64 = 9611;
const VIAJE_EXISTENTE: i64 = 9621;
const LOTE: i64 = 9631;

async fn instante(pool: &PgPool, texto: &str) -> Instante {
    sqlx::query_scalar("SELECT extract(epoch FROM $1::timestamptz)::bigint")
        .bind(texto)
        .fetch_one(pool)
        .await
        .unwrap()
}

async fn sembrar(pool: &PgPool) {
    sqlx::raw_sql(
        "INSERT INTO clientes (id, nombre, slug, activo) OVERRIDING SYSTEM VALUE VALUES \
           (901,'Cliente Rev A','rev a',true); \
         INSERT INTO usuarios (id, email, password_hash, nombre, role, activo, origen) \
           OVERRIDING SYSTEM VALUE VALUES \
           (991,'admin@rev.local','x','Admin Rev','admin',true,'legacy'),\
           (994,'lec@rev.local','x','Lector Rev','lector',true,'legacy'); \
         INSERT INTO decisiones_rol (usuario_id, rol, rol_legacy_al_decidir, decidido_por) \
           VALUES (991,'admin','admin','rev'); \
         INSERT INTO usuario_clientes (usuario_id, cliente_id) VALUES (994,901); \
         INSERT INTO operadores (id, cliente_id, nombre, activo) OVERRIDING SYSTEM VALUE VALUES \
           (9601,901,'Operador Uno',true),(9602,901,'Operador Dos',true); \
         INSERT INTO unidades (id, cliente_id, economico, operador_id, activo) \
           OVERRIDING SYSTEM VALUE VALUES (9611,901,'REV-2',9601,true); \
         INSERT INTO viajes (id, cliente_id, unidad_id, folio, fecha_inicio, fecha_fin, estado, \
             created_by_usuario_id) OVERRIDING SYSTEM VALUE VALUES \
           (9621,901,9611,'REV-EXT',DATE '2026-12-19',DATE '2026-12-19','planificado',991); \
         INSERT INTO viaje_tramos (id, viaje_id, tramo_numero, origen, destino, estado, \
             salida_patio, salida_patio_real) OVERRIDING SYSTEM VALUE VALUES \
           (9622,9621,1,'Patio León','CEDIS Querétaro','pendiente',\
             '2026-12-19 08:00-06','2026-12-19 08:05-06'); \
         INSERT INTO import_lotes (id, cliente_id, usuario_id, hoja_nombre, total_filas, \
             filas_validas, filas_error, filas_duplicadas, estado, resumen_json) \
           OVERRIDING SYSTEM VALUE VALUES \
           (9631,901,991,'Hoja1',2,2,0,0,'preview','{}'::jsonb); \
         INSERT INTO importacion_lotes (lote_id, actor_id, cliente_id, version, \
             huella_archivo, huella_seleccion, huella_resultado, avisos) \
           OVERRIDING SYSTEM VALUE VALUES \
           (9631,991,901,'vrev1',repeat('a',64),repeat('b',64),repeat('c',64),0); \
         UPDATE capacidad_escritura SET encendida = true;",
    )
    .execute(pool)
    .await
    .unwrap();
}

fn fecha(texto: &str) -> Fecha {
    Fecha::desde_texto(texto).unwrap()
}

async fn tramo(pool: &PgPool, salida: &str, descarga: &str) -> DatosDeTramo {
    DatosDeTramo {
        ruta: Some("LEO-QRO".to_owned()),
        origen: Some("Patio León".to_owned()),
        lugar_carga: None,
        destino: Some("CEDIS Querétaro".to_owned()),
        instrucciones: Some("Entregar en CEDIS".to_owned()),
        salida_patio: Some(instante(pool, salida).await),
        cita_carga: Some(instante(pool, "2026-12-20 10:00-06").await),
        salida_carga: Some(instante(pool, "2026-12-20 12:00-06").await),
        descarga: Some(instante(pool, descarga).await),
        requiere_regreso: false,
        regreso: None,
    }
}

async fn revision(pool: &PgPool) -> Revision {
    let t1 = tramo(pool, "2026-12-20 08:00-06", "2026-12-20 18:00-06").await;
    let t2 = tramo(pool, "2026-12-21 08:00-06", "2026-12-21 18:00-06").await;
    Revision {
        filas: vec![],
        unidades: vec![UnidadPorCrear {
            economico: "REV-NUEVA".to_owned(),
            placas: Some("ABC123".to_owned()),
            equipos: Some("EQ-9".to_owned()),
            operador_id: OP,
        }],
        viajes: vec![
            ViajePorImportar {
                folio: "REV-NUEVO-1".to_owned(),
                unidad: UnidadDelViaje::PorCrear(0),
                operador_id: OP,
                existente: None,
                fechas: (fecha("2026-12-20"), fecha("2026-12-21")),
                tramos: vec![(1, t1.clone()), (2, t2)],
            },
            ViajePorImportar {
                folio: "REV-EXT".to_owned(),
                unidad: UnidadDelViaje::Existente(UNIDAD_EXISTENTE),
                operador_id: OP,
                existente: Some((
                    VIAJE_EXISTENTE,
                    fecha("2026-12-19"),
                    Some(fecha("2026-12-19")),
                )),
                fechas: (fecha("2026-12-19"), fecha("2026-12-22")),
                tramos: vec![(2, t1.clone())],
            },
        ],
    }
}

fn admin() -> Usuario {
    Usuario {
        id: ADMIN_ID,
        rol: Rol::Admin,
        clientes: vec![],
    }
}

#[sqlx::test(migrator = "tracker_api::db::MIGRATOR")]
async fn r16_aplicar_crea_unidad_viajes_tramos_despachos_y_eventos(pool: PgPool) {
    sembrar(&pool).await;
    let revision = revision(&pool).await;

    let mut tx = transaccion_de_usuario(&pool, &admin()).await.unwrap();
    let totales = aplicar::aplicar(&mut tx, &admin(), LOTE, &revision)
        .await
        .unwrap();
    tx.commit().await.unwrap();

    assert_eq!(totales.viajes_creados, 1);
    assert_eq!(totales.viajes_afectados, 2);
    assert_eq!(totales.tramos_creados, 3);
    assert_eq!(
        (totales.desde, totales.hasta),
        (fecha("2026-12-19"), fecha("2026-12-22"))
    );
    assert!(totales.lote_importado != LOTE);

    // Unidad auxiliar: del cliente, con la ficha del operador activo.
    let (economico, operador_id, placas): (String, i64, Option<String>) = sqlx::query_as(
        "SELECT economico, operador_id, placas FROM unidades \
          WHERE cliente_id = 901 AND economico = 'REV-NUEVA'",
    )
    .fetch_one(&pool)
    .await
    .unwrap();
    assert_eq!(operador_id, OP);
    assert_eq!(placas.as_deref(), Some("ABC123"));
    let _ = economico;

    // Viaje nuevo: nota fija, autor de sesión, planificado, sus fechas.
    let (folio, notas, autor, estado): (String, Option<String>, i64, String) = sqlx::query_as(
        "SELECT folio, notas, created_by_usuario_id, estado::text FROM viajes \
          WHERE folio = 'REV-NUEVO-1'",
    )
    .fetch_one(&pool)
    .await
    .unwrap();
    assert_eq!(folio, "REV-NUEVO-1");
    assert_eq!(notas.as_deref(), Some("Importado desde Excel"));
    assert_eq!(autor, ADMIN_ID);
    assert_eq!(estado, "planificado");

    // Tramos: pendientes, solo programados (ningún real), con su despacho.
    let (tramos_nuevos, con_real, despachos): (i64, i64, i64) = sqlx::query_as(
        "SELECT (SELECT count(*) FROM viaje_tramos t JOIN viajes v ON v.id = t.viaje_id \
                   WHERE v.folio IN ('REV-NUEVO-1','REV-EXT') AND t.id <> 9622), \
                (SELECT count(*) FROM viaje_tramos t JOIN viajes v ON v.id = t.viaje_id \
                   WHERE v.folio = 'REV-NUEVO-1' AND (t.salida_patio_real IS NOT NULL \
                     OR t.descarga_real IS NOT NULL OR t.gps_estado IS NOT NULL)), \
                (SELECT count(*) FROM despachos d JOIN viajes v ON v.cliente_id = d.cliente_id \
                   AND v.unidad_id = d.unidad_id AND v.folio = d.folio \
                   WHERE v.folio IN ('REV-NUEVO-1','REV-EXT') AND d.source_system = 'importacion')",
    )
    .fetch_one(&pool)
    .await
    .unwrap();
    assert_eq!(tramos_nuevos, 3);
    assert_eq!(con_real, 0, "ningún real ni GPS sale del archivo");
    assert_eq!(despachos, 3, "un despacho por tramo nuevo");
    let sin_planificador: i64 = sqlx::query_scalar(
        "SELECT count(*) FROM despachos d JOIN viajes v ON v.cliente_id = d.cliente_id \
          AND v.unidad_id = d.unidad_id AND v.folio = d.folio \
          WHERE v.folio = 'REV-NUEVO-1' AND d.planificador_creado_at IS NOT NULL",
    )
    .fetch_one(&pool)
    .await
    .unwrap();
    assert_eq!(
        sin_planificador, 0,
        "sin aviso de planificación del cliente"
    );
    // El real ya capturado del tramo existente no cambió.
    let real_previo: String =
        sqlx::query_scalar("SELECT salida_patio_real::text FROM viaje_tramos WHERE id = 9622")
            .fetch_one(&pool)
            .await
            .unwrap();
    assert!(real_previo.contains("2026-12-19"), "{real_previo}");

    // El viaje existente amplió sus fechas sin duplicarse.
    let (inicio, fin): (String, Option<String>) =
        sqlx::query_as("SELECT fecha_inicio::text, fecha_fin::text FROM viajes WHERE id = 9621")
            .fetch_one(&pool)
            .await
            .unwrap();
    assert_eq!(inicio, "2026-12-19");
    assert_eq!(fin.as_deref(), Some("2026-12-22"));

    // Firma de ruta: una sola para los tres tramos (mismo origen/destino),
    // sin sumar usos.
    let (catalogos, usos): (i64, i64) = sqlx::query_as(
        "SELECT count(*)::bigint, coalesce(sum(veces_usada),0)::bigint FROM tramos_catalogo WHERE cliente_id = 901",
    )
    .fetch_one(&pool)
    .await
    .unwrap();
    assert_eq!(catalogos, 1);
    assert_eq!(usos, 0, "registrar la firma no suma usos");

    // Eventos en la misma transacción.
    for (accion, esperados) in [
        ("unidad_creada", 1),
        ("viaje_creado", 1),
        ("tramo_creado", 3),
        ("despacho_creado", 3),
        ("ruta_agregada", 1),
        ("viaje_corregido", 1),
        ("lote_importado", 1),
    ] {
        let n: i64 = sqlx::query_scalar("SELECT count(*) FROM bitacora_eventos WHERE accion = $1")
            .bind(accion)
            .fetch_one(&pool)
            .await
            .unwrap();
        assert_eq!(n, esperados, "evento {accion}");
    }
    // Al ampliar un viaje queda el cambio de sus fechas, y cada tramo nuevo
    // dice lo programado, como los del portal.
    let (antes, despues): (serde_json::Value, serde_json::Value) = sqlx::query_as(
        "SELECT antes, despues FROM bitacora_eventos WHERE accion = 'viaje_corregido'",
    )
    .fetch_one(&pool)
    .await
    .unwrap();
    assert_eq!(antes["fecha_fin"], "2026-12-19");
    assert_eq!(despues["fecha_fin"], "2026-12-22");
    let tramo: serde_json::Value = sqlx::query_scalar(
        "SELECT despues FROM bitacora_eventos \
         WHERE accion = 'tramo_creado' AND folio = 'REV-EXT'",
    )
    .fetch_one(&pool)
    .await
    .unwrap();
    assert_eq!(tramo["origen"], "Patio León");
    assert_eq!(tramo["salida_patio"], "2026-12-20T08:00:00-06:00");
    let lote_evento: i64 = sqlx::query_scalar(
        "SELECT entidad_id FROM bitacora_eventos WHERE accion = 'lote_importado'",
    )
    .fetch_one(&pool)
    .await
    .unwrap();
    assert_eq!(lote_evento, totales.lote_importado);

    // El lote importado quedó cerrado y la vista consumida.
    let (estado_lote, viajes_afectados): (String, i64) = sqlx::query_as(
        "SELECT l.estado, il.viajes_afectados FROM import_lotes l \
           JOIN importacion_lotes il ON il.lote_id = l.id WHERE l.id = $1",
    )
    .bind(totales.lote_importado)
    .fetch_one(&pool)
    .await
    .unwrap();
    assert_eq!(estado_lote, "importado");
    assert_eq!(viajes_afectados, 2);
}

#[sqlx::test(migrator = "tracker_api::db::MIGRATOR")]
async fn r16_aplicar_choque_a_media_transaccion_revierte_todo(pool: PgPool) {
    sembrar(&pool).await;
    let revision = revision(&pool).await;
    let mut tx = transaccion_de_usuario(&pool, &admin()).await.unwrap();
    // Otra alta siembra ya la unidad auxiliar antes de aplicar (en otra
    // conexión): el alta del lote choca a media transacción (única por
    // cliente y económico) y no debe quedar nada de lo demás.
    sqlx::query(
        "INSERT INTO unidades (cliente_id, economico, operador_id) \
         VALUES (901, 'REV-NUEVA', 9601)",
    )
    .execute(&pool)
    .await
    .unwrap();
    let resultado = aplicar::aplicar(&mut tx, &admin(), LOTE, &revision).await;
    assert!(resultado.is_err(), "el choque debe cancelar la aplicación");
    drop(tx);
    let unidades: i64 =
        sqlx::query_scalar("SELECT count(*) FROM unidades WHERE economico = 'REV-NUEVA'")
            .fetch_one(&pool)
            .await
            .unwrap();
    assert_eq!(
        unidades, 1,
        "solo queda la unidad de la otra alta: la del lote se revirtió"
    );
}

#[sqlx::test(migrator = "tracker_api::db::MIGRATOR")]
async fn r16_aplicar_segunda_vez_sobre_el_mismo_lote_declina(pool: PgPool) {
    sembrar(&pool).await;
    let revision = revision(&pool).await;
    let mut tx = transaccion_de_usuario(&pool, &admin()).await.unwrap();
    aplicar::aplicar(&mut tx, &admin(), LOTE, &revision)
        .await
        .unwrap();
    tx.commit().await.unwrap();

    let mut tx2 = transaccion_de_usuario(&pool, &admin()).await.unwrap();
    let resultado = aplicar::aplicar(&mut tx2, &admin(), LOTE, &revision).await;
    assert!(resultado.is_err(), "la vista ya se consumió");
    drop(tx2);
    let viajes: i64 = sqlx::query_scalar("SELECT count(*) FROM viajes WHERE folio = 'REV-NUEVO-1'")
        .fetch_one(&pool)
        .await
        .unwrap();
    assert_eq!(viajes, 1, "sin duplicar al segundo intento");
}

#[sqlx::test(migrator = "tracker_api::db::MIGRATOR")]
async fn r16_aplicar_con_rol_perdido_es_403(pool: PgPool) {
    sembrar(&pool).await;
    let revision = revision(&pool).await;
    // El token dice admin, pero en la base este usuario es cliente_lector.
    let fantasma = Usuario {
        id: LECTOR_ID,
        rol: Rol::Admin,
        clientes: vec![],
    };
    let mut tx = transaccion_de_usuario(&pool, &fantasma).await.unwrap();
    let error = aplicar::aplicar(&mut tx, &fantasma, LOTE, &revision)
        .await
        .unwrap_err();
    assert!(
        matches!(error, AppError::SinPermiso),
        "esperaba SinPermiso y llegó {error:?}"
    );
    drop(tx);
    let unidades: i64 =
        sqlx::query_scalar("SELECT count(*) FROM unidades WHERE economico = 'REV-NUEVA'")
            .fetch_one(&pool)
            .await
            .unwrap();
    assert_eq!(unidades, 0);
}

#[sqlx::test(migrator = "tracker_api::db::MIGRATOR")]
async fn r16_aplicar_con_fase_apagada_es_503(pool: PgPool) {
    sembrar(&pool).await;
    sqlx::query("UPDATE capacidad_escritura SET encendida = false")
        .execute(&pool)
        .await
        .unwrap();
    let revision = revision(&pool).await;
    let mut tx = transaccion_de_usuario(&pool, &admin()).await.unwrap();
    let error = aplicar::aplicar(&mut tx, &admin(), LOTE, &revision)
        .await
        .unwrap_err();
    assert!(
        matches!(error, AppError::SoloLectura),
        "esperaba SoloLectura (503) y llegó {error:?}"
    );
    drop(tx);
}

#[sqlx::test(migrator = "tracker_api::db::MIGRATOR")]
async fn r16_aplicar_unidad_existente_con_otro_operador_no_aplica(pool: PgPool) {
    sembrar(&pool).await;
    let mut revision = revision(&pool).await;
    // La unidad existente trae al operador 9601, pero el viaje pide al 9602:
    // la ficha no coincide y aplicar no debe crear nada.
    revision.viajes[1].operador_id = OP_OTRO;
    let mut tx = transaccion_de_usuario(&pool, &admin()).await.unwrap();
    let resultado = aplicar::aplicar(&mut tx, &admin(), LOTE, &revision).await;
    assert!(resultado.is_err());
    drop(tx);
    let viajes: i64 = sqlx::query_scalar("SELECT count(*) FROM viajes WHERE folio = 'REV-NUEVO-1'")
        .fetch_one(&pool)
        .await
        .unwrap();
    assert_eq!(viajes, 0, "ni el viaje nuevo quedó aplicado");
}
