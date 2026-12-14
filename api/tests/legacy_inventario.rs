//! Prueba estática del inventario `docs/api-legacy.md` contra el código de
//! `legacy/` (specs/migracion-inventario-legacy, R1–R14).
//!
//! Las que leen el esquema legacy necesitan `legacy-db` de compose.dev.yml
//! arriba, como el resto de `cargo test` (AGENTS.md §9.4).

#![allow(clippy::expect_used, clippy::unwrap_used)]

mod comun;

use std::collections::BTreeSet;

use comun::inventario::{self, Inventario};
use comun::legacy::{self, ArchivoPhp};

/// Falla con la lista de problemas, uno por línea.
fn sin_problemas(requisito: &str, problemas: &[String]) {
    assert!(
        problemas.is_empty(),
        "{requisito}: {} problema(s) en {}:\n  - {}",
        problemas.len(),
        inventario::RUTA,
        problemas.join("\n  - ")
    );
}

// ── R1: los archivos PHP de legacy y la tabla «Archivos» ────────────────

fn problemas_r1(inventario: &Inventario, php: &[ArchivoPhp]) -> Vec<String> {
    let en_legacy: BTreeSet<&str> = php.iter().map(|a| a.ruta.as_str()).collect();
    let en_tabla: BTreeSet<&str> = inventario
        .archivos
        .iter()
        .map(|f| f.archivo.as_str())
        .collect();
    let mut problemas: Vec<String> = en_legacy
        .difference(&en_tabla)
        .map(|archivo| format!("{archivo}: está en legacy/ y no en la tabla «Archivos»"))
        .collect();
    problemas.extend(
        en_tabla
            .difference(&en_legacy)
            .map(|archivo| format!("{archivo}: está en la tabla «Archivos» y ya no existe")),
    );
    let mut vistos = BTreeSet::new();
    for fila in &inventario.archivos {
        if !vistos.insert(fila.archivo.as_str()) {
            problemas.push(format!("{}: fila repetida en «Archivos»", fila.archivo));
        }
    }
    problemas
}

#[test]
fn r1_los_archivos_php_de_legacy_son_los_de_la_tabla_archivos() {
    let inventario = inventario::leer();
    sin_problemas("R1", &problemas_r1(&inventario, &legacy::archivos_php()));
}

#[test]
fn r1_un_archivo_que_falta_y_una_fila_sin_archivo_se_nombran() {
    let php = legacy::archivos_php();
    let mut inventario = inventario::leer();
    let quitado = inventario.archivos.remove(0);
    let mut inventada = quitado.clone();
    inventada.archivo = "bitacora/src/no_existe.php".to_owned();
    inventario.archivos.push(inventada);
    let problemas = problemas_r1(&inventario, &php);
    assert!(
        problemas.iter().any(|p| p.starts_with(&quitado.archivo)),
        "{problemas:?}"
    );
    assert!(
        problemas
            .iter()
            .any(|p| p.starts_with("bitacora/src/no_existe.php")),
        "{problemas:?}"
    );
}

// ── R2: la huella sha256 de cada archivo ────────────────────────────────

fn problemas_r2(inventario: &Inventario, php: &[ArchivoPhp]) -> Vec<String> {
    let mut problemas = Vec::new();
    for archivo in php {
        let Some(fila) = inventario.archivos.iter().find(|f| f.archivo == archivo.ruta) else {
            continue;
        };
        if fila.sha256 != archivo.sha256 {
            problemas.push(format!(
                "{}: su sha256 no es el de la tabla «Archivos»; revisa su parte del inventario \
                 y actualiza la huella",
                archivo.ruta
            ));
        }
    }
    problemas
}

#[test]
fn r2_la_huella_de_cada_archivo_es_la_de_la_tabla() {
    let inventario = inventario::leer();
    sin_problemas("R2", &problemas_r2(&inventario, &legacy::archivos_php()));
}

#[test]
fn r2_un_archivo_que_cambio_se_nombra() {
    let mut php = legacy::archivos_php();
    let inventario = inventario::leer();
    // Simula una action agregada a un archivo que ya existía.
    let cambiado = php
        .iter_mut()
        .find(|a| a.ruta == "bitacora/src/api/viajes.php")
        .unwrap();
    cambiado.texto.push_str("\nif ($action === 'nueva_accion') {}\n");
    cambiado.sha256 = legacy::sha256_hex(cambiado.texto.as_bytes());
    let problemas = problemas_r2(&inventario, &php);
    assert_eq!(problemas.len(), 1, "{problemas:?}");
    assert!(problemas[0].starts_with("bitacora/src/api/viajes.php"));
}
