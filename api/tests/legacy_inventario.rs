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
        let Some(fila) = inventario
            .archivos
            .iter()
            .find(|f| f.archivo == archivo.ruta)
        else {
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
    cambiado
        .texto
        .push_str("\nif ($action === 'nueva_accion') {}\n");
    cambiado.sha256 = legacy::sha256_hex(cambiado.texto.as_bytes());
    let problemas = problemas_r2(&inventario, &php);
    assert_eq!(problemas.len(), 1, "{problemas:?}");
    assert!(problemas[0].starts_with("bitacora/src/api/viajes.php"));
}

// ── R3: la clase de cada archivo ────────────────────────────────────────

const CLASES: &[&str] = &["endpoint", "biblioteca", "sin-uso", "consola"];

/// Archivos de legacy (`app/…php`) que nombra un texto.
fn archivos_nombrados(texto: &str) -> Vec<String> {
    let patron = legacy::re(r"(?:bitacora|planificador)/[A-Za-z0-9_./-]+\.php");
    patron
        .find_iter(texto)
        .map(|m| texto[m.start()..m.end()].to_owned())
        .collect()
}

/// Archivo (relativo a legacy/) de cada fila del índice con un ID válido.
fn archivos_del_indice(inventario: &Inventario) -> Vec<(String, String)> {
    inventario
        .indice
        .iter()
        .filter_map(|fila| {
            inventario::id(&fila.id)
                .ok()
                .map(|id| (id.archivo(), fila.id.clone()))
        })
        .collect()
}

fn problemas_r3(inventario: &Inventario, php: &[ArchivoPhp]) -> Vec<String> {
    let mut problemas = Vec::new();
    let del_indice = archivos_del_indice(inventario);
    for fila in &inventario.archivos {
        let archivo = fila.archivo.as_str();
        let filas: Vec<&String> = del_indice
            .iter()
            .filter(|(a, _)| a == archivo)
            .map(|(_, id)| id)
            .collect();
        let nombre = archivo.rsplit('/').next().unwrap_or(archivo);
        let app = archivo.split('/').next().unwrap_or("");
        let incluidores: Vec<&ArchivoPhp> = php
            .iter()
            .filter(|a| a.ruta != archivo && a.app == app && legacy::incluye(&a.texto, nombre))
            .collect();
        match fila.clase.as_str() {
            "endpoint" => {
                if filas.is_empty() {
                    problemas.push(format!(
                        "{archivo}: es `endpoint` y no tiene filas en el índice"
                    ));
                } else if fila.motivo != filas.len().to_string() {
                    problemas.push(format!(
                        "{archivo}: la tabla dice {} endpoints y el índice tiene {}",
                        fila.motivo,
                        filas.len()
                    ));
                }
            }
            "biblioteca" | "sin-uso" | "consola" if !filas.is_empty() => {
                problemas.push(format!(
                    "{archivo}: es `{}` y tiene filas en el índice: {filas:?}",
                    fila.clase
                ));
            }
            _ => {}
        }
        match fila.clase.as_str() {
            "biblioteca" => {
                let nombrados = archivos_nombrados(&fila.motivo);
                if !nombrados
                    .iter()
                    .any(|n| incluidores.iter().any(|i| &i.ruta == n))
                {
                    problemas.push(format!(
                        "{archivo}: es `biblioteca` y no nombra un archivo que la incluya \
                         (la incluyen: {:?})",
                        incluidores.iter().map(|i| &i.ruta).collect::<Vec<_>>()
                    ));
                }
            }
            "sin-uso" if !incluidores.is_empty() => {
                problemas.push(format!(
                    "{archivo}: es `sin-uso` y la incluye {:?}",
                    incluidores.iter().map(|i| &i.ruta).collect::<Vec<_>>()
                ));
            }
            "consola" => {
                let texto = php
                    .iter()
                    .find(|a| a.ruta == archivo)
                    .map(|a| a.texto.as_str())
                    .unwrap_or("");
                let por_sapi = fila.motivo.contains("PHP_SAPI")
                    && (texto.contains("PHP_SAPI") || texto.contains("php_sapi_name"));
                let htaccess = legacy::re(r"(?:bitacora|planificador)/[A-Za-z0-9_./-]*\.htaccess");
                let por_htaccess = htaccess.find_iter(&fila.motivo).any(|m| {
                    let ruta = &fila.motivo[m.start()..m.end()];
                    let carpeta = ruta.trim_end_matches(".htaccess");
                    let bloquea = legacy::texto(ruta).is_some_and(|t| {
                        t.contains("Require all denied") || t.contains("Deny from all")
                    });
                    bloquea && archivo.starts_with(carpeta)
                });
                if !por_sapi && !por_htaccess {
                    problemas.push(format!(
                        "{archivo}: es `consola` y no nombra su motivo (la comprobación de \
                         `PHP_SAPI` o el `.htaccess` que lo bloquea)"
                    ));
                }
            }
            "endpoint" | "sin-uso" => {}
            otra => problemas.push(format!(
                "{archivo}: clase desconocida `{otra}` ({CLASES:?})"
            )),
        }
    }
    for (archivo, id) in &del_indice {
        if !inventario.archivos.iter().any(|f| &f.archivo == archivo) {
            problemas.push(format!("{id}: su archivo {archivo} no está en «Archivos»"));
        }
    }
    problemas
}

#[test]
fn r3_la_clase_de_cada_archivo_es_coherente() {
    let inventario = inventario::leer();
    sin_problemas("R3", &problemas_r3(&inventario, &legacy::archivos_php()));
}

#[test]
fn r3_una_clase_incoherente_se_nombra() {
    let php = legacy::archivos_php();
    let mut inventario = inventario::leer();
    for fila in &mut inventario.archivos {
        match fila.archivo.as_str() {
            // Un endpoint sin filas, una biblioteca que nombra a quien no la
            // incluye, un sin-uso que sí se incluye y una consola sin motivo.
            "bitacora/health.php" => fila.archivo = "bitacora/health_sin_filas.php".to_owned(),
            "bitacora/src/auth/jwt.php" => fila.motivo = "incluida por bitacora/health.php".into(),
            "bitacora/src/db/db.php" => fila.clase = "sin-uso".to_owned(),
            "bitacora/src/usuarios/crear_usuario_cliente.php" => fila.motivo = "porque sí".into(),
            _ => {}
        }
    }
    inventario.archivos.push(inventario::FilaArchivo {
        archivo: "bitacora/health.php".to_owned(),
        sha256: String::new(),
        clase: "biblioteca".to_owned(),
        motivo: String::new(),
        linea: 0,
    });
    inventario.indice.push(inventario::FilaIndice {
        id: "GET bitacora:health.php".to_owned(),
        metodos: String::new(),
        tipo: String::new(),
        sesion: String::new(),
        roles: String::new(),
        filtro: String::new(),
        marcas: String::new(),
        feature: String::new(),
        fotografias: String::new(),
        linea: 0,
    });
    let problemas = problemas_r3(&inventario, &php);
    for esperado in [
        "bitacora/src/auth/jwt.php: es `biblioteca` y no nombra",
        "bitacora/src/db/db.php: es `sin-uso` y la incluye",
        "bitacora/src/usuarios/crear_usuario_cliente.php: es `consola` y no nombra",
        "bitacora/health.php: es `biblioteca` y tiene filas",
    ] {
        assert!(
            problemas.iter().any(|p| p.starts_with(esperado)),
            "falta «{esperado}» en {problemas:#?}"
        );
    }
}

// ── R4: literales comparados con $action, $accion o $tipo ───────────────

fn problemas_r4(inventario: &Inventario, php: &[ArchivoPhp]) -> Vec<String> {
    let mut problemas = Vec::new();
    let endpoints: BTreeSet<&str> = inventario
        .archivos
        .iter()
        .filter(|f| f.clase == "endpoint")
        .map(|f| f.archivo.as_str())
        .collect();
    for archivo in php.iter().filter(|a| endpoints.contains(a.ruta.as_str())) {
        let selectores: BTreeSet<String> = inventario
            .indice
            .iter()
            .filter_map(|fila| inventario::id(&fila.id).ok())
            .filter(|id| id.archivo() == archivo.ruta)
            .flat_map(|id| id.selectores())
            .collect();
        for literal in legacy::literales_selector(&archivo.texto) {
            let cita = format!("{}:{}", archivo.ruta, literal.linea);
            let justificado = inventario.literales.iter().any(|fila| {
                fila.cita == cita && fila.literal == literal.literal && !fila.motivo.is_empty()
            });
            if !selectores.contains(&literal.literal) && !justificado {
                problemas.push(format!(
                    "{cita}: el literal «{}» no está en ningún selector del índice ni en \
                     «Literales que no son selectores»",
                    literal.literal
                ));
            }
        }
    }
    problemas
}

#[test]
fn r4_cada_literal_de_un_selector_esta_en_el_indice_o_justificado() {
    let inventario = inventario::leer();
    sin_problemas("R4", &problemas_r4(&inventario, &legacy::archivos_php()));
}

#[test]
fn r4_los_literales_se_detectan_en_comparaciones_arreglos_y_case() {
    let texto = "<?php\nif ($action === 'uno') {}\nif ($tipo != \"dos\") {}\n\
                 if (in_array($accion, [\n  'tres',\n  \"cuatro\"\n])) {}\n\
                 switch ($action) {\n  case 'cinco':\n}\n";
    let literales: Vec<(usize, String)> = legacy::literales_selector(texto)
        .into_iter()
        .map(|l| (l.linea, l.literal))
        .collect();
    assert_eq!(
        literales,
        vec![
            (2, "uno".to_owned()),
            (3, "dos".to_owned()),
            (5, "tres".to_owned()),
            (6, "cuatro".to_owned()),
            (9, "cinco".to_owned()),
        ]
    );
}

// ── R5: filas del índice completas, en su vocabulario y con detalle ─────

fn problemas_fotografias(fila: &inventario::FilaIndice) -> Option<String> {
    let valor = fila.fotografias.as_str();
    let bien = if fila.tipo == "escritura" {
        valor == "—"
    } else {
        inventario::SIN_FOTOGRAFIAS.contains(&valor) || valor.parse::<u32>().is_ok_and(|n| n >= 1)
    };
    (!bien).then(|| {
        format!(
            "{}: «Fotografías» = «{valor}» fuera del vocabulario",
            fila.id
        )
    })
}

fn problemas_r5(inventario: &Inventario) -> Vec<String> {
    let mut problemas = Vec::new();
    let mut vistos = BTreeSet::new();
    for fila in &inventario.indice {
        if !vistos.insert(fila.id.as_str()) {
            problemas.push(format!("{}: ID repetido en el índice", fila.id));
        }
        if let Err(error) = inventario::id(&fila.id) {
            problemas.push(format!("{}: {error}", fila.id));
        }
        let campos = [
            ("Métodos", &fila.metodos),
            ("Tipo", &fila.tipo),
            ("Sesión", &fila.sesion),
            ("Roles", &fila.roles),
            ("Filtro por cliente", &fila.filtro),
            ("Marcas", &fila.marcas),
            ("Feature", &fila.feature),
            ("Fotografías", &fila.fotografias),
        ];
        for (nombre, valor) in campos {
            if valor.trim().is_empty() {
                problemas.push(format!("{}: «{nombre}» vacío", fila.id));
            }
        }
        let vocabularios = [
            ("Tipo", &fila.tipo, inventario::TIPOS),
            ("Sesión", &fila.sesion, inventario::SESIONES),
            ("Filtro por cliente", &fila.filtro, inventario::FILTROS),
        ];
        for (nombre, valor, permitidos) in vocabularios {
            if !valor.is_empty() && !permitidos.contains(&valor.as_str()) {
                problemas.push(format!(
                    "{}: «{nombre}» = «{valor}» fuera del vocabulario",
                    fila.id
                ));
            }
        }
        if let Err(rol) = inventario::roles(&fila.roles) {
            problemas.push(format!(
                "{}: «Roles» con «{rol}» fuera del vocabulario",
                fila.id
            ));
        }
        if let Err(resto) = inventario::marcas(&fila.marcas) {
            problemas.push(format!(
                "{}: «Marcas» con «{resto}» fuera del vocabulario",
                fila.id
            ));
        }
        problemas.extend(problemas_fotografias(fila));
        if inventario.detalle(&fila.id).is_none() {
            problemas.push(format!("{}: no tiene sección de detalle", fila.id));
        }
    }
    for detalle in &inventario.endpoints {
        if inventario.fila(&detalle.id).is_none() {
            problemas.push(format!(
                "{} (línea {}): sección de detalle sin fila en el índice",
                detalle.id, detalle.linea
            ));
        }
    }
    problemas
}

#[test]
fn r5_cada_fila_del_indice_esta_completa_y_tiene_detalle() {
    sin_problemas("R5", &problemas_r5(&inventario::leer()));
}

#[test]
fn r5_un_id_malo_un_valor_fuera_de_vocabulario_y_un_detalle_huerfano_se_nombran() {
    let texto = "\
## Índice

| ID | Métodos | Tipo | Sesión | Roles | Filtro por cliente | Marcas | Feature | Fotografías |
| --- | --- | --- | --- | --- | --- | --- | --- | --- |
| `GET bitacora:health.php` | GET | lectura | ninguna | admin, editor, lector | no-aplica | ⚠️ sin-sesion | migracion-limpieza | 2 |
| `GET bitacora:health.php` | GET | lectura | ninguna | admin | no-aplica | — | x | 1 |
| `PATCH bitacora:x.php` | PATCH | escritura | siempre | admin, cliente | todos | ⚠️ rara |  | 3 |

## Endpoints

### `GET bitacora:health.php`

### `GET bitacora:otro.php`
";
    let problemas = problemas_r5(&inventario::desde_texto(texto));
    let esperados = [
        "GET bitacora:health.php: ID repetido",
        "PATCH bitacora:x.php: ID fuera del formato",
        "PATCH bitacora:x.php: «Feature» vacío",
        "PATCH bitacora:x.php: «Sesión» = «siempre»",
        "PATCH bitacora:x.php: «Filtro por cliente» = «todos»",
        "PATCH bitacora:x.php: «Roles» con «cliente»",
        "PATCH bitacora:x.php: «Marcas» con «rara»",
        "PATCH bitacora:x.php: «Fotografías» = «3»",
        "PATCH bitacora:x.php: no tiene sección de detalle",
        "GET bitacora:otro.php (línea",
    ];
    for esperado in esperados {
        assert!(
            problemas.iter().any(|p| p.starts_with(esperado)),
            "falta «{esperado}» en {problemas:#?}"
        );
    }
    assert_eq!(problemas.len(), esperados.len(), "{problemas:#?}");
}
