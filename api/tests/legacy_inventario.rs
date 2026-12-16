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
| `GET bitacora:health.php` | GET | lectura | ninguna | admin | no-aplica | ⚠️ sin-sesion | x | 2 |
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

// ── R6: campos de detalle, esquema, citas y fotografía del ejemplo ──────

type Esquema = std::collections::BTreeMap<String, BTreeSet<String>>;

fn problemas_columnas(
    id: &str,
    campo: &str,
    tabla: &str,
    columnas: &[String],
    esquema: &Esquema,
) -> Vec<String> {
    let Some(existentes) = esquema.get(tabla) else {
        return vec![format!(
            "{id}: «{campo}» nombra la tabla «{tabla}», que no existe"
        )];
    };
    columnas
        .iter()
        .filter(|c| !existentes.contains(c.as_str()))
        .map(|c| format!("{id}: «{campo}» nombra la columna «{tabla}.{c}», que no existe"))
        .collect()
}

fn problemas_r6(inventario: &Inventario, esquema: &Esquema) -> Vec<String> {
    let mut problemas = Vec::new();
    for detalle in &inventario.endpoints {
        let id = detalle.id.as_str();
        for campo in inventario::CAMPOS {
            if detalle.campo(campo).trim().is_empty() {
                problemas.push(format!("{id}: «{campo}» vacío"));
            }
        }
        match inventario::lee(detalle.campo("Lee")) {
            Ok(lecturas) => {
                for (tabla, columnas) in lecturas {
                    problemas.extend(problemas_columnas(id, "Lee", &tabla, &columnas, esquema));
                }
            }
            Err(parte) => {
                problemas.push(format!("{id}: «Lee» fuera de la notación en «{parte}»"));
            }
        }
        match inventario::escribe(detalle.campo("Escribe")) {
            Ok(escrituras) => {
                for escritura in escrituras {
                    let columnas = inventario::columnas_de(&escritura);
                    problemas.extend(problemas_columnas(
                        id,
                        "Escribe",
                        &escritura.tabla,
                        &columnas,
                        esquema,
                    ));
                }
            }
            Err(parte) => {
                problemas.push(format!("{id}: «Escribe» fuera de la notación en «{parte}»"));
            }
        }
        for (campo, texto) in &detalle.campos {
            for (archivo, linea) in legacy::citas(texto) {
                if !legacy::cita_valida(&archivo, linea) {
                    problemas.push(format!(
                        "{id}: «{campo}» cita {archivo}:{linea}, que no existe"
                    ));
                }
            }
        }
    }
    problemas
}

#[test]
fn r6_cada_detalle_tiene_sus_campos_su_esquema_y_citas_que_existen() {
    let inventario = inventario::leer();
    sin_problemas("R6", &problemas_r6(&inventario, &legacy::esquema()));
}

#[test]
fn r6_un_campo_vacio_una_columna_inexistente_y_una_cita_mala_se_nombran() {
    let texto = "\
## Endpoints

### `GET bitacora:health.php`

- **Entrada:** ninguna
- **Lee:** viajes(folio, no_existe), tabla_fantasma
- **Escribe:** viaje_tramos.salida_patio_real[admin], +usuarios(email, rol), x(y
- **Respuesta:**
- **Ejemplo:** algo
- **Efectos laterales:** ninguno
- **Lo llama:** `bitacora/src/index.html:999999999`, `bitacora/health.php:1`
";
    let esquema = legacy::esquema();
    assert!(esquema["viaje_tramos"].contains("salida_patio_real"));
    assert!(esquema["despachos"].contains("planificador_campos_editados"));
    assert!(!esquema["viajes"].contains("uq_despachos_cliente_unidad_folio_fecha_tramo"));
    let problemas = problemas_r6(&inventario::desde_texto(texto), &esquema);
    let esperados = [
        "GET bitacora:health.php: «Respuesta» vacío",
        "GET bitacora:health.php: «Lee» nombra la columna «viajes.no_existe»",
        "GET bitacora:health.php: «Lee» nombra la tabla «tabla_fantasma»",
        "GET bitacora:health.php: «Escribe» fuera de la notación en «x(y»",
        "GET bitacora:health.php: «Lo llama» cita bitacora/src/index.html:999999999",
    ];
    for esperado in esperados {
        assert!(
            problemas.iter().any(|p| p.starts_with(esperado)),
            "falta «{esperado}» en {problemas:#?}"
        );
    }
    assert_eq!(problemas.len(), esperados.len(), "{problemas:#?}");
}

/// Rutas de fotografías (`api/tests/fixtures/paridad/….json`) en un texto.
fn fotografias_citadas(texto: &str) -> Vec<String> {
    let ruta = legacy::re(r"api/tests/fixtures/paridad/[A-Za-z0-9_./-]+\.json");
    ruta.find_iter(texto)
        .map(|m| texto[m.start()..m.end()].to_owned())
        .collect()
}

fn problemas_r6_ejemplo(inventario: &Inventario) -> Vec<String> {
    let mut problemas = Vec::new();
    for fila in &inventario.indice {
        if fila.fotografias.parse::<u32>().is_err() {
            continue;
        }
        let (Some(detalle), Ok(id)) = (inventario.detalle(&fila.id), inventario::id(&fila.id))
        else {
            continue;
        };
        let carpeta = format!("api/tests/fixtures/paridad/{}/", id.carpeta());
        let citadas = fotografias_citadas(detalle.campo("Ejemplo"));
        let existe = citadas.iter().any(|ruta| {
            ruta.starts_with(&carpeta)
                && !ruta[carpeta.len()..].contains('/')
                && inventario::raiz().join(ruta).is_file()
        });
        if !existe {
            problemas.push(format!(
                "{}: «Ejemplo» no nombra una fotografía que exista en {carpeta} ({citadas:?})",
                fila.id
            ));
        }
    }
    problemas
}

#[test]
fn r6_el_ejemplo_de_un_endpoint_con_fotografias_nombra_una_que_existe() {
    sin_problemas("R6", &problemas_r6_ejemplo(&inventario::leer()));
}

// ── R7: toda escritura SQL de legacy está en algún Escribe o DDL ────────

fn problemas_r7(inventario: &Inventario, php: &[ArchivoPhp], esquema: &Esquema) -> Vec<String> {
    let clases: std::collections::BTreeMap<&str, &str> = inventario
        .archivos
        .iter()
        .map(|f| (f.archivo.as_str(), f.clase.as_str()))
        .collect();
    let mut escritas = BTreeSet::new();
    let mut con_ddl = String::new();
    for detalle in &inventario.endpoints {
        if let Ok(escrituras) = inventario::escribe(detalle.campo("Escribe")) {
            escritas.extend(escrituras.into_iter().map(|e| e.tabla));
        }
        con_ddl.push_str(detalle.campo("Efectos laterales"));
        con_ddl.push('\n');
    }
    let ddl =
        legacy::re(r"DDL:\s*(?:ALTER\s+TABLE|CREATE\s+TABLE(?:\s+IF\s+NOT\s+EXISTS)?)\s+`?(\w+)");
    let tablas_ddl: BTreeSet<String> = legacy::capturas(&ddl, &con_ddl)
        .into_iter()
        .filter_map(|(_, g)| g[1].clone())
        .collect();
    let mut problemas = Vec::new();
    for archivo in php {
        let clase = clases.get(archivo.ruta.as_str()).copied().unwrap_or("");
        if clase != "endpoint" && clase != "biblioteca" {
            continue;
        }
        for sentencia in legacy::sentencias_sql(&archivo.texto) {
            let tabla = sentencia.tabla.to_lowercase();
            if !esquema.contains_key(&tabla) {
                continue;
            }
            let es_ddl = sentencia.verbo == "ALTER" || sentencia.verbo == "CREATE";
            let falta = if es_ddl {
                !tablas_ddl.contains(&tabla)
            } else {
                !escritas.contains(&tabla)
            };
            if falta {
                let donde = if es_ddl {
                    "los Efectos laterales (DDL)"
                } else {
                    "ningún Escribe"
                };
                problemas.push(format!(
                    "{}:{}: {} sobre «{tabla}» y la tabla no está en {donde}",
                    archivo.ruta, sentencia.linea, sentencia.verbo
                ));
            }
        }
    }
    problemas.sort();
    problemas.dedup();
    problemas
}

#[test]
fn r7_cada_escritura_sql_de_legacy_esta_en_el_inventario() {
    let inventario = inventario::leer();
    let problemas = problemas_r7(&inventario, &legacy::archivos_php(), &legacy::esquema());
    sin_problemas("R7", &problemas);
}

#[test]
fn r7_una_escritura_o_un_ddl_sin_inventario_se_nombran() {
    let texto = "\
## Archivos

| Archivo | sha256 | Clase | Endpoints o motivo |
| --- | --- | --- | --- |
| `bitacora/x.php` | `0` | `endpoint` | 1 |

## Endpoints

### `GET bitacora:x.php`

- **Escribe:** viajes.estado
- **Efectos laterales:** DDL: ALTER TABLE despachos
";
    let php = vec![ArchivoPhp {
        ruta: "bitacora/x.php".to_owned(),
        app: "bitacora".to_owned(),
        sha256: String::new(),
        texto: "<?php\n$db->query(\"UPDATE viajes SET estado = 1\");\n\
                $db->query(\"DELETE FROM viaje_tramos WHERE id = 1\");\n\
                $db->query(\"ALTER TABLE despachos ADD COLUMN x INT\");\n\
                $db->query(\"CREATE TABLE IF NOT EXISTS import_lotes (id INT)\");\n\
                $db->query(\"INSERT INTO tabla_temporal VALUES (1)\");\n"
            .to_owned(),
    }];
    let problemas = problemas_r7(&inventario::desde_texto(texto), &php, &legacy::esquema());
    assert_eq!(
        problemas,
        vec![
            "bitacora/x.php:3: DELETE sobre «viaje_tramos» y la tabla no está en ningún Escribe"
                .to_owned(),
            "bitacora/x.php:5: CREATE sobre «import_lotes» y la tabla no está en los Efectos \
             laterales (DDL)"
                .to_owned(),
        ]
    );
}

// ── R8: la Feature de cada endpoint existe en feature_list.json ─────────

fn features() -> BTreeSet<String> {
    let texto = std::fs::read_to_string(inventario::raiz().join("feature_list.json")).unwrap();
    let lista: serde_json::Value = serde_json::from_str(&texto).unwrap();
    lista
        .as_array()
        .expect("feature_list.json no es un arreglo")
        .iter()
        .filter_map(|f| f["name"].as_str().map(str::to_owned))
        .collect()
}

fn problemas_r8(inventario: &Inventario, features: &BTreeSet<String>) -> Vec<String> {
    let mut problemas = Vec::new();
    for fila in &inventario.indice {
        if fila.feature == "retiro-propuesto" {
            let notas = inventario
                .detalle(&fila.id)
                .map(|d| d.campo("Notas"))
                .unwrap_or("");
            if !notas.contains("retiro") {
                problemas.push(format!(
                    "{}: es retiro-propuesto y sus Notas no explican el retiro",
                    fila.id
                ));
            }
        } else if !features.contains(&fila.feature) {
            problemas.push(format!(
                "{}: «Feature» = «{}» no es un name de feature_list.json",
                fila.id, fila.feature
            ));
        }
    }
    problemas
}

#[test]
fn r8_la_feature_de_cada_endpoint_existe() {
    sin_problemas("R8", &problemas_r8(&inventario::leer(), &features()));
}

#[test]
fn r8_una_feature_inexistente_y_un_retiro_sin_motivo_se_nombran() {
    let texto = "\
## Índice

| ID | Métodos | Tipo | Sesión | Roles | Filtro por cliente | Marcas | Feature | Fotografías |
| --- | --- | --- | --- | --- | --- | --- | --- | --- |
| `GET bitacora:a.php` | GET | lectura | ninguna | admin | no-aplica | — | inventada | 1 |
| `GET bitacora:b.php` | GET | lectura | ninguna | admin | no-aplica | — | retiro-propuesto | 1 |
| `GET bitacora:c.php` | GET | lectura | ninguna | admin | no-aplica | — | migracion-corte | 1 |

## Endpoints

### `GET bitacora:b.php`

- **Notas:** nada que decir
";
    let problemas = problemas_r8(&inventario::desde_texto(texto), &features());
    assert_eq!(problemas.len(), 2, "{problemas:#?}");
    assert!(problemas[0].starts_with("GET bitacora:a.php: «Feature» = «inventada»"));
    assert!(problemas[1].starts_with("GET bitacora:b.php: es retiro-propuesto"));
}

// ── R9: una fila de «Integraciones» por servicio externo ────────────────

/// Lo que legacy usa para hablar con un servicio externo: (archivo:línea,
/// host o variable).
fn servicios_de_legacy(inventario: &Inventario, php: &[ArchivoPhp]) -> Vec<(String, String)> {
    let clases: std::collections::BTreeMap<&str, &str> = inventario
        .archivos
        .iter()
        .map(|f| (f.archivo.as_str(), f.clase.as_str()))
        .collect();
    let mut servicios = Vec::new();
    for archivo in php {
        let clase = clases.get(archivo.ruta.as_str()).copied().unwrap_or("");
        if clase != "endpoint" && clase != "biblioteca" {
            continue;
        }
        let encontrados = legacy::hosts(&archivo.texto)
            .into_iter()
            .chain(legacy::variables_de_servicio(&archivo.texto));
        for (linea, valor) in encontrados {
            servicios.push((format!("{}:{linea}", archivo.ruta), valor));
        }
    }
    for html in legacy::INDEX_HTML {
        let Some(texto) = legacy::texto(html) else {
            continue;
        };
        for (linea, host) in legacy::hosts_de_webhooks(&texto) {
            servicios.push((format!("{html}:{linea}"), host));
        }
    }
    servicios
}

fn problemas_r9(inventario: &Inventario, servicios: &[(String, String)]) -> Vec<String> {
    let mut problemas = Vec::new();
    let nombrados: BTreeSet<String> = inventario
        .integraciones
        .iter()
        .flat_map(|fila| {
            inventario::partir(&inventario::limpiar(&fila.host_o_variable))
                .into_iter()
                .map(|v| v.split_whitespace().next().unwrap_or("").to_lowercase())
                .collect::<Vec<_>>()
        })
        .collect();
    for (cita, valor) in servicios {
        if !nombrados.contains(&valor.to_lowercase()) {
            problemas.push(format!(
                "{cita}: «{valor}» no tiene fila en «Integraciones»"
            ));
        }
    }
    for fila in &inventario.integraciones {
        let campos = [
            ("Servicio", &fila.servicio),
            ("Para qué", &fila.para_que),
            ("Qué datos salen", &fila.datos),
            ("Endpoints", &fila.endpoints),
        ];
        for (nombre, valor) in campos {
            if valor.trim().is_empty() {
                problemas.push(format!(
                    "Integraciones, línea {}: «{nombre}» vacío",
                    fila.linea
                ));
            }
        }
        let citas = legacy::citas(&fila.desde);
        if citas.is_empty() {
            problemas.push(format!(
                "Integraciones, línea {}: «Desde» no cita archivo:línea",
                fila.linea
            ));
        }
        for (archivo, linea) in citas {
            if !legacy::cita_valida(&archivo, linea) {
                problemas.push(format!(
                    "Integraciones, línea {}: cita {archivo}:{linea}, que no existe",
                    fila.linea
                ));
            }
        }
    }
    problemas.sort();
    problemas.dedup();
    problemas
}

#[test]
fn r9_cada_servicio_externo_de_legacy_tiene_su_fila() {
    let inventario = inventario::leer();
    let servicios = servicios_de_legacy(&inventario, &legacy::archivos_php());
    assert!(
        !servicios.is_empty(),
        "no se detectó ningún servicio externo"
    );
    sin_problemas("R9", &problemas_r9(&inventario, &servicios));
}

#[test]
fn r9_un_servicio_sin_fila_y_una_fila_incompleta_se_nombran() {
    let texto = "\
## Integraciones

| Servicio | Host o variable | Desde (archivo:línea) | Para qué | Qué datos salen | Endpoints |
| --- | --- | --- | --- | --- | --- |
| Sentry | `SENTRY_DSN` | `bitacora/config/sentry.php:1` | errores | trazas | todos |
| Hoja | `docs.google.com` (descarga) | en algún lado |  | filas | uno |
";
    let servicios = vec![
        ("bitacora/a.php:3".to_owned(), "SENTRY_DSN".to_owned()),
        ("bitacora/a.php:4".to_owned(), "docs.google.com".to_owned()),
        (
            "bitacora/a.php:5".to_owned(),
            "hook.us1.make.com".to_owned(),
        ),
    ];
    let problemas = problemas_r9(&inventario::desde_texto(texto), &servicios);
    assert_eq!(
        problemas,
        vec![
            "Integraciones, línea 6: «Desde» no cita archivo:línea".to_owned(),
            "Integraciones, línea 6: «Para qué» vacío".to_owned(),
            "bitacora/a.php:5: «hook.us1.make.com» no tiene fila en «Integraciones»".to_owned(),
        ]
    );
}

// ── R10–R13: marcas ─────────────────────────────────────────────────────

fn marcas_de(fila: &inventario::FilaIndice) -> Vec<inventario::Marca> {
    inventario::marcas(&fila.marcas).unwrap_or_default()
}

/// Falla si la marca está y no debía, o falta y debía.
fn revisar_marca(
    fila: &inventario::FilaIndice,
    marca: &str,
    debe: bool,
    motivo: &str,
) -> Option<String> {
    let tiene = inventario::tiene_marca(fila, marca);
    match (tiene, debe) {
        (false, true) => Some(format!("{}: falta la marca «{marca}» ({motivo})", fila.id)),
        (true, false) => Some(format!("{}: sobra la marca «{marca}»", fila.id)),
        _ => None,
    }
}

/// El valor de `action` de un ID, en la URL o en el cuerpo.
fn accion(id: &inventario::Id) -> Option<String> {
    id.consulta
        .iter()
        .chain(id.cuerpo.iter())
        .find(|(clave, _)| clave == "action")
        .map(|(_, valor)| valor.clone())
}

fn problemas_r10(inventario: &Inventario) -> Vec<String> {
    let mut problemas = Vec::new();
    let ids: Vec<(&inventario::FilaIndice, inventario::Id)> = inventario
        .indice
        .iter()
        .filter_map(|fila| inventario::id(&fila.id).ok().map(|id| (fila, id)))
        .collect();
    let nombra = |fila: &inventario::FilaIndice, otro: &str| {
        marcas_de(fila)
            .iter()
            .any(|m| m.nombre == "duplicada" && m.id.as_deref() == Some(otro))
    };
    for (fila, id) in &ids {
        let Some(valor) = accion(id) else {
            continue;
        };
        for (otra, otro) in &ids {
            if otro.app != id.app
                && accion(otro).as_deref() == Some(valor.as_str())
                && !nombra(fila, &otra.id)
            {
                problemas.push(format!(
                    "{}: falta «duplicada({})»: las dos apps tienen action={valor}",
                    fila.id, otra.id
                ));
            }
        }
    }
    for (fila, _) in &ids {
        for marca in marcas_de(fila)
            .into_iter()
            .filter(|m| m.nombre == "duplicada")
        {
            let otro = marca.id.unwrap_or_default();
            match inventario.fila(&otro) {
                None => problemas.push(format!(
                    "{}: «duplicada({otro})» nombra un ID que no existe",
                    fila.id
                )),
                Some(otra) if !nombra(otra, &fila.id) => problemas.push(format!(
                    "{}: «duplicada({otro})» no la lleva de vuelta",
                    fila.id
                )),
                Some(_) => {}
            }
        }
    }
    problemas
}

fn problemas_r11(inventario: &Inventario) -> Vec<String> {
    inventario
        .indice
        .iter()
        .filter_map(|fila| {
            let roles = inventario::roles(&fila.roles).unwrap_or_default();
            let de_cliente = roles.iter().any(|r| r == "editor" || r == "lector");
            let debe = de_cliente && (fila.filtro == "ninguno" || fila.filtro == "parcial");
            revisar_marca(
                fila,
                "sin-filtro-cliente",
                debe,
                "roles de cliente sin filtro completo",
            )
        })
        .collect()
}

/// ¿Es una escritura de una columna de monitoreo (requirements.md)?
fn es_de_monitoreo(escritura: &inventario::Escritura) -> bool {
    if escritura.tabla == "viaje_incidencias" || escritura.tabla == "seguimiento_incidencias" {
        return true;
    }
    if escritura.tabla != "viaje_tramos" && escritura.tabla != "seguimiento_despacho" {
        return false;
    }
    inventario::columnas_de(escritura).iter().any(|c| {
        c.ends_with("_real")
            || c.starts_with("real_")
            || c.starts_with("gps_")
            || c == "operador_monitoreo"
    })
}

/// ¿Puede un `editor` o un `lector` hacer esta escritura (regla de R12)?
fn la_escribe_un_cliente(fila: &inventario::FilaIndice, escritura: &inventario::Escritura) -> bool {
    let roles = if escritura.solo.is_empty() {
        inventario::roles(&fila.roles).unwrap_or_default()
    } else {
        escritura.solo.clone()
    };
    roles.iter().any(|r| r == "editor" || r == "lector")
}

fn escrituras(
    inventario: &Inventario,
    fila: &inventario::FilaIndice,
) -> Vec<inventario::Escritura> {
    inventario
        .detalle(&fila.id)
        .and_then(|d| inventario::escribe(d.campo("Escribe")).ok())
        .unwrap_or_default()
}

fn problemas_r12(inventario: &Inventario) -> Vec<String> {
    inventario
        .indice
        .iter()
        .filter_map(|fila| {
            let debe = escrituras(inventario, fila)
                .iter()
                .any(|e| es_de_monitoreo(e) && la_escribe_un_cliente(fila, e));
            revisar_marca(
                fila,
                "regla-de-oro",
                debe,
                "un rol de cliente escribe lo de monitoreo",
            )
        })
        .collect()
}

/// ¿El archivo del endpoint, o una biblioteca que incluye directamente,
/// manda `Access-Control-Allow-Origin: *`?
fn manda_cors_abierto(archivo: &str) -> bool {
    let Some(texto) = legacy::texto(archivo) else {
        return false;
    };
    legacy::cors_abierto(&texto)
        || legacy::inclusiones_directas(archivo, &texto)
            .iter()
            .filter_map(|incluido| legacy::texto(incluido))
            .any(|t| legacy::cors_abierto(&t))
}

fn escala_privilegios(escritura: &inventario::Escritura) -> bool {
    match escritura.tabla.as_str() {
        "usuario_clientes" | "usuario_tabs" => true,
        "usuarios" => match &escritura.operacion {
            inventario::Operacion::Actualiza(columna) => columna == "role",
            _ => true,
        },
        _ => false,
    }
}

fn problemas_r13(inventario: &Inventario) -> Vec<String> {
    let mut problemas = Vec::new();
    for fila in &inventario.indice {
        let Ok(id) = inventario::id(&fila.id) else {
            continue;
        };
        let sin_sesion = fila.sesion == "ninguna" || fila.sesion == "opcional";
        problemas.extend(revisar_marca(
            fila,
            "sin-sesion",
            sin_sesion,
            "Sesión ninguna u opcional",
        ));
        problemas.extend(revisar_marca(
            fila,
            "cors-abierto",
            manda_cors_abierto(&id.archivo()),
            "manda Access-Control-Allow-Origin: *",
        ));
        let de_test = id.archivo() == "planificador/src/api/test.php";
        if de_test {
            problemas.extend(revisar_marca(fila, "diagnostico", true, "es de test.php"));
        } else if inventario::tiene_marca(fila, "diagnostico") {
            let notas = inventario
                .detalle(&fila.id)
                .map(|d| d.campo("Notas"))
                .unwrap_or("");
            if !notas.contains("diagnóstico") {
                problemas.push(format!(
                    "{}: marca «diagnostico» sin Notas que expliquen qué configuración expone",
                    fila.id
                ));
            }
        }
        let escala = escrituras(inventario, fila)
            .iter()
            .any(|e| escala_privilegios(e) && la_escribe_un_cliente(fila, e));
        problemas.extend(revisar_marca(
            fila,
            "escala-privilegios",
            escala,
            "un rol de cliente escribe usuarios, roles, clientes o pestañas",
        ));
    }
    problemas
}

#[test]
fn r10_cada_duplicada_nombra_un_id_que_la_lleva_de_vuelta() {
    sin_problemas("R10", &problemas_r10(&inventario::leer()));
}

#[test]
fn r11_sin_filtro_cliente_si_y_solo_si_un_rol_de_cliente_lee_sin_filtro() {
    sin_problemas("R11", &problemas_r11(&inventario::leer()));
}

#[test]
fn r12_regla_de_oro_si_y_solo_si_un_rol_de_cliente_escribe_lo_de_monitoreo() {
    sin_problemas("R12", &problemas_r12(&inventario::leer()));
}

#[test]
fn r13_marcas_de_sesion_cors_diagnostico_y_privilegios() {
    sin_problemas("R13", &problemas_r13(&inventario::leer()));
}

const GPS_BITACORA: &str = "POST bitacora:src/api/viajes.php?action=guardar_gps";
const GPS_PLANIFICADOR: &str = "PUT planificador:src/api/viajes.php?action=guardar_gps";
const USUARIOS: &str = "POST planificador:src/api/planificador.php?action=write#tipo=usuarios";

/// Una fila del índice con Métodos `POST`, Feature `x` y lo demás dado.
fn fila_de_prueba(id: &str, tipo_sesion: &str, roles_filtro: &str, marcas: &str) -> String {
    let fotos = if tipo_sesion.starts_with("lectura") {
        "1"
    } else {
        "—"
    };
    format!("| `{id}` | POST | {tipo_sesion} | {roles_filtro} | {marcas} | x | {fotos} |\n")
}

fn marcas_de_prueba() -> Inventario {
    let mut texto = String::from(
        "## Índice\n\n\
         | ID | Métodos | Tipo | Sesión | Roles | Filtro por cliente | Marcas | Feature | \
         Fotografías |\n\
         | --- | --- | --- | --- | --- | --- | --- | --- | --- |\n",
    );
    let r = "requerida";
    texto += &fila_de_prueba(
        GPS_BITACORA,
        &format!("escritura | {r}"),
        "admin, editor | usuario_clientes",
        "—",
    );
    texto += &fila_de_prueba(
        GPS_PLANIFICADOR,
        &format!("escritura | {r}"),
        "admin | usuario_clientes",
        "⚠️ duplicada(GET bitacora:no.php)",
    );
    texto += &fila_de_prueba(
        "GET bitacora:health.php",
        "lectura | ninguna",
        "admin, editor, lector | parcial",
        "⚠️ diagnostico",
    );
    texto += &fila_de_prueba(
        USUARIOS,
        &format!("escritura | {r}"),
        "admin, lector | usuario_clientes",
        "⚠️ regla-de-oro",
    );
    texto += &format!(
        "\n## Endpoints\n\n### `{GPS_BITACORA}`\n\n\
         - **Escribe:** viaje_tramos.gps_estado, viaje_tramos.salida_patio_real[admin]\n\n\
         ### `{USUARIOS}`\n\n\
         - **Escribe:** +usuarios(email, role), usuario_clientes.cliente_id[admin]\n"
    );
    inventario::desde_texto(&texto)
}

#[test]
fn r10_a_r13_las_marcas_que_faltan_o_sobran_se_nombran() {
    let inventario = marcas_de_prueba();
    let (bitacora, planificador) = (GPS_BITACORA, GPS_PLANIFICADOR);
    let misma = "las dos apps tienen action=guardar_gps";
    assert_eq!(
        problemas_r10(&inventario),
        vec![
            format!("{bitacora}: falta «duplicada({planificador})»: {misma}"),
            format!("{planificador}: falta «duplicada({bitacora})»: {misma}"),
            format!("{planificador}: «duplicada(GET bitacora:no.php)» nombra un ID que no existe"),
        ]
    );
    let r11 = problemas_r11(&inventario);
    assert_eq!(r11.len(), 1, "{r11:#?}");
    assert!(r11[0].starts_with("GET bitacora:health.php: falta la marca «sin-filtro-cliente»"));
    let r12 = problemas_r12(&inventario);
    assert_eq!(r12.len(), 2, "{r12:#?}");
    assert!(r12[0].starts_with(&format!("{bitacora}: falta la marca «regla-de-oro»")));
    assert!(r12[1].starts_with(&format!("{USUARIOS}: sobra la marca «regla-de-oro»")));
    let r13 = problemas_r13(&inventario);
    for esperado in [
        format!("{bitacora}: falta la marca «cors-abierto»"),
        "GET bitacora:health.php: falta la marca «sin-sesion»".to_owned(),
        "GET bitacora:health.php: marca «diagnostico» sin Notas".to_owned(),
        format!("{USUARIOS}: falta la marca «escala-privilegios»"),
    ] {
        assert!(
            r13.iter().any(|p| p.starts_with(&esperado)),
            "falta «{esperado}» en {r13:#?}"
        );
    }
    assert_eq!(r13.len(), 4, "{r13:#?}");
}

// ── R14: nada de secretos en inventario, casos ni fotografías ───────────

/// Los `JWT_SECRET` de desarrollo de los compose del repo.
fn secretos_de_compose() -> Vec<String> {
    let mut secretos = Vec::new();
    let clave = legacy::re(r"(?m)^\s*JWT_SECRET:\s*([^\s#]+)");
    for archivo in [
        "compose.linea-base.yml",
        "compose.fixtures.yml",
        "compose.dev.yml",
    ] {
        let Ok(texto) = std::fs::read_to_string(inventario::raiz().join(archivo)) else {
            continue;
        };
        for (_, grupos) in legacy::capturas(&clave, &texto) {
            let valor = grupos[1].clone().unwrap_or_default();
            let valor = valor.trim_matches(|c| c == '"' || c == '\'').to_owned();
            if !valor.is_empty() && !valor.starts_with('$') {
                secretos.push(valor);
            }
        }
    }
    secretos
}

/// (línea, qué es) de cada valor prohibido por R14, sin el valor.
fn secretos(texto: &str, de_compose: &[String]) -> Vec<(usize, &'static str)> {
    let patrones = [
        (r"\$2[aby]\$|\$argon2", "un hash de contraseña"),
        (
            r"eyJ[A-Za-z0-9_-]+\.[A-Za-z0-9_-]+\.[A-Za-z0-9_-]+",
            "un JWT",
        ),
        (
            r"hook\.[a-z0-9]+\.make\.com/[A-Za-z0-9]",
            "una URL de webhook de Make",
        ),
        (r"AIza[0-9A-Za-z_-]{20,}", "una clave de API de Google"),
    ];
    let patrones: Vec<_> = patrones
        .into_iter()
        .map(|(patron, que)| (legacy::re(patron), que))
        .collect();
    let mut encontrados = Vec::new();
    for (numero, linea) in texto.lines().enumerate() {
        for (patron, que) in &patrones {
            if patron.is_match(linea) {
                encontrados.push((numero + 1, *que));
            }
        }
        if de_compose
            .iter()
            .any(|secreto| linea.contains(secreto.as_str()))
        {
            encontrados.push((numero + 1, "el JWT_SECRET de desarrollo"));
        }
    }
    encontrados
}

/// Archivos que R14 revisa: el inventario, `casos.json` y las fotografías, de
/// lecturas y de escrituras (las de `src/admin/` tocan la tabla `usuarios`).
fn archivos_r14() -> Vec<std::path::PathBuf> {
    let raiz = inventario::raiz();
    let mut archivos = vec![raiz.join(inventario::RUTA)];
    let mut pendientes = vec![
        raiz.join("api/tests/fixtures/paridad"),
        raiz.join("api/tests/fixtures/escrituras"),
    ];
    while let Some(carpeta) = pendientes.pop() {
        let Ok(entradas) = std::fs::read_dir(&carpeta) else {
            continue;
        };
        for entrada in entradas.flatten() {
            let ruta = entrada.path();
            if ruta.is_dir() {
                pendientes.push(ruta);
            } else if ruta.extension().is_some_and(|e| e == "json") {
                archivos.push(ruta);
            }
        }
    }
    archivos.sort();
    archivos
}

#[test]
fn r14_ni_el_inventario_ni_casos_ni_fotografias_tienen_secretos() {
    let de_compose = secretos_de_compose();
    assert!(
        !de_compose.is_empty(),
        "no se encontró el JWT_SECRET de desarrollo"
    );
    let mut problemas = Vec::new();
    for archivo in archivos_r14() {
        let texto = std::fs::read_to_string(&archivo).unwrap();
        let relativo = archivo
            .strip_prefix(inventario::raiz())
            .unwrap_or(&archivo)
            .to_owned();
        for (linea, que) in secretos(&texto, &de_compose) {
            problemas.push(format!("{}:{linea}: contiene {que}", relativo.display()));
        }
    }
    sin_problemas("R14", &problemas);
}

#[test]
fn r14_cada_tipo_de_secreto_se_detecta_sin_repetir_el_valor() {
    // Armados por partes: el código no lleva ninguno de estos valores entero.
    let hash = ["$2y$10$", "abcdefghijklmnopqrstuv"].concat();
    let argon = ["$argon2", "id$v=19$m=65536"].concat();
    let jwt = ["eyJhbGciOiJIUzI1NiJ9", "eyJzdWIiOjF9", "Zmlydm1h"].join(".");
    let make = ["https://hook.us2.", "make.com/", "abc123def456"].concat();
    let google = ["AI", "za", "SyA-1234567890abcdefghijklmnopqrstu"].concat();
    let de_compose = vec!["clave-de-prueba-de-compose".to_owned()];
    let texto = format!(
        "nada\n{hash}\n{argon}\nBearer {jwt}\n{make}\n{google}\nJWT_SECRET={}\n\
         hook.us2.make.com sin ruta\n",
        de_compose[0]
    );
    let encontrados = secretos(&texto, &de_compose);
    assert_eq!(
        encontrados,
        vec![
            (2, "un hash de contraseña"),
            (3, "un hash de contraseña"),
            (4, "un JWT"),
            (5, "una URL de webhook de Make"),
            (6, "una clave de API de Google"),
            (7, "el JWT_SECRET de desarrollo"),
        ]
    );
    let mensajes = format!("{encontrados:?}");
    for valor in [&hash, &jwt, &make, &google, &de_compose[0]] {
        assert!(!mensajes.contains(valor.as_str()));
    }
}
