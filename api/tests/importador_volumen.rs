//! `scripts/volumen-sintetico` (R25): filas exactas según los parámetros, sin
//! huérfanas, tramos unidos a su despacho como en `obtener_viajes.php`,
//! determinista e importable.
//!
//! Ejecuta el script, que usa `docker compose -f compose.dev.yml exec` sobre
//! `legacy-db`: necesita las bases de compose.dev.yml arriba y `docker`.

#![allow(clippy::expect_used, clippy::unwrap_used)]

mod comun;

use std::collections::BTreeMap;
use std::process::Command;

use comun::importador::correr_bien;
use comun::maria::{self, BaseMaria};
use sqlx::PgPool;
use tracker_api::importador::Modo;

/// Las tablas que llena el generador.
const TABLAS: [&str; 9] = [
    "clientes",
    "unidades",
    "usuarios",
    "usuario_clientes",
    "viajes",
    "viaje_tramos",
    "despachos",
    "seguimiento_despacho",
    "viaje_incidencias",
];

/// D días, V viajes por día, P el día pico, T tramos, C clientes, U unidades
/// por cliente, N usuarios.
const PARAMETROS: [(&str, &str); 8] = [
    ("--dias", "6"),
    ("--viajes-dia", "7"),
    ("--viajes-pico", "13"),
    ("--tramos", "3"),
    ("--clientes", "4"),
    ("--unidades", "3"),
    ("--usuarios", "5"),
    ("--ancla", "2026-11-20"),
];

fn generar(base: &BaseMaria) {
    let script = concat!(env!("CARGO_MANIFEST_DIR"), "/../scripts/volumen-sintetico");
    let mut argumentos = vec!["--base", base.nombre.as_str()];
    for (opcion, valor) in PARAMETROS {
        argumentos.extend([opcion, valor]);
    }
    let salida = Command::new("bash")
        .arg(script)
        .args(&argumentos)
        .output()
        .expect("no se pudo ejecutar scripts/volumen-sintetico");
    assert!(
        salida.status.success(),
        "volumen-sintetico falló:\n{}\n{}",
        String::from_utf8_lossy(&salida.stdout),
        String::from_utf8_lossy(&salida.stderr)
    );
}

async fn conteos(base: &BaseMaria) -> BTreeMap<&'static str, i64> {
    let mut conteos = BTreeMap::new();
    for tabla in TABLAS {
        conteos.insert(
            tabla,
            base.numero(&format!("SELECT COUNT(*) FROM `{tabla}`"))
                .await,
        );
    }
    conteos
}

async fn sumas(base: &BaseMaria) -> BTreeMap<String, Option<i64>> {
    base.checksums()
        .await
        .into_iter()
        .filter(|(tabla, _)| TABLAS.contains(&tabla.as_str()))
        .collect()
}

#[sqlx::test(migrator = "tracker_api::db::MIGRATOR")]
async fn r25_el_volumen_tiene_las_filas_pedidas_es_determinista_e_importable(pool: PgPool) {
    let base = BaseMaria::nueva(maria::CON_SEED).await;
    let seed = conteos(&base).await;

    generar(&base);
    let generadas: BTreeMap<&str, i64> = conteos(&base)
        .await
        .into_iter()
        .map(|(tabla, n)| (tabla, n - seed[tabla]))
        .collect();

    // viajes = (D − 1)·V + P = 5·7 + 13 = 48.
    let viajes = 48;
    let esperadas = BTreeMap::from([
        ("clientes", 4),
        ("unidades", 12),
        ("usuarios", 5),
        ("usuario_clientes", 5),
        ("viajes", viajes),
        ("viaje_tramos", viajes * 3),
        ("despachos", viajes * 3),
        ("seguimiento_despacho", viajes),
        ("viaje_incidencias", viajes / 10),
    ]);
    assert_eq!(generadas, esperadas);

    // El día pico es el ancla, con P viajes.
    let pico = base
        .numero("SELECT COUNT(*) FROM viajes WHERE id > 100000 AND fecha_inicio = '2026-11-20'")
        .await;
    assert_eq!(pico, 13);
    let otro_dia = base
        .numero("SELECT COUNT(*) FROM viajes WHERE id > 100000 AND fecha_inicio = '2026-11-16'")
        .await;
    assert_eq!(otro_dia, 7);

    // Cada tramo encuentra su despacho con la unión de obtener_viajes.php.
    let sin_despacho = base
        .numero(
            "SELECT COUNT(*) FROM viaje_tramos vt \
               JOIN viajes v ON v.id = vt.viaje_id \
               LEFT JOIN despachos d \
                 ON d.cliente_id = v.cliente_id AND d.unidad_id = v.unidad_id \
                AND d.folio = v.folio AND d.tramo_numero = vt.tramo_numero \
                AND d.fecha_programada = DATE(COALESCE(vt.salida_patio, v.fecha_inicio)) \
              WHERE vt.id > 100000 AND d.id IS NULL",
        )
        .await;
    assert_eq!(sin_despacho, 0);

    // Sin huérfanas: cada FK del esquema encuentra a su padre.
    let mut admin = base.admin().await;
    let foraneas: Vec<(String, String, String, String)> = sqlx::query_as(
        "SELECT CAST(table_name AS CHAR), CAST(column_name AS CHAR), \
                CAST(referenced_table_name AS CHAR), CAST(referenced_column_name AS CHAR) \
           FROM information_schema.key_column_usage \
          WHERE table_schema = DATABASE() AND referenced_table_name IS NOT NULL",
    )
    .fetch_all(&mut admin)
    .await
    .unwrap();
    assert!(foraneas.len() > 20);
    for (tabla, columna, padre, referida) in foraneas {
        let huerfanas = base
            .numero(&format!(
                "SELECT COUNT(*) FROM `{tabla}` h WHERE h.`{columna}` IS NOT NULL \
                 AND NOT EXISTS (SELECT 1 FROM `{padre}` p WHERE p.`{referida}` = h.`{columna}`)"
            ))
            .await;
        assert_eq!(huerfanas, 0, "{tabla}.{columna} → {padre}.{referida}");
    }

    // Con los mismos parámetros, las mismas filas.
    let primera = sumas(&base).await;
    generar(&base);
    assert_eq!(sumas(&base).await, primera);
    assert_eq!(conteos(&base).await, {
        let mut total = seed.clone();
        for (tabla, n) in &esperadas {
            *total.get_mut(tabla).unwrap() += n;
        }
        total
    });

    // Y el importador lo copia completo.
    let reporte = correr_bien(Modo::Completo, &pool, &base).await;
    let tramos = reporte
        .tablas
        .iter()
        .find(|t| t.tabla == "viaje_tramos")
        .unwrap();
    assert_eq!(
        tramos.filas_postgres,
        Some(seed["viaje_tramos"] + viajes * 3)
    );
}
