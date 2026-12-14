//! La estructura de producción en el repo, sin datos
//! (specs/migracion-esquema-produccion, R1, R2 y R3).
//!
//! R1 corre `scripts/estructura-produccion` sobre un volcado inventado con la
//! forma de phpMyAdmin (`fixtures/produccion/volcado_sintetico.sql`): sus
//! valores llevan el texto `MARCADOR-SINTETICO`, que no debe salir por ningún
//! lado.

#![allow(clippy::expect_used, clippy::unwrap_used)]

mod comun;

use std::path::{Path, PathBuf};
use std::process::{Command, Output};

use comun::maria::{self, BaseMaria};

/// El texto que llevan todos los valores del volcado sintético.
const MARCADOR: &str = "MARCADOR";

fn raiz() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("..")
}

fn fixture(nombre: &str) -> PathBuf {
    raiz().join("api/tests/fixtures/produccion").join(nombre)
}

/// Una carpeta vacía y propia de la prueba, dentro de `target/`.
fn carpeta(nombre: &str) -> PathBuf {
    let carpeta = Path::new(env!("CARGO_TARGET_TMPDIR"))
        .join(format!("estructura-{nombre}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&carpeta);
    std::fs::create_dir_all(&carpeta).unwrap();
    carpeta
}

/// `bash scripts/estructura-produccion <argumentos>`.
fn script(argumentos: &[&Path]) -> Output {
    Command::new("bash")
        .arg(raiz().join("scripts/estructura-produccion"))
        .args(argumentos)
        .output()
        .expect("no se pudo ejecutar bash")
}

fn script_a(volcado: &Path, salida: &Path) -> Output {
    script(&[volcado, Path::new("--salida"), salida])
}

fn texto(salida: &Output) -> String {
    format!(
        "{}{}",
        String::from_utf8_lossy(&salida.stdout),
        String::from_utf8_lossy(&salida.stderr)
    )
}

/// El volcado sintético con un cambio, en un archivo nuevo.
fn variante(carpeta: &Path, de: &str, a: &str) -> PathBuf {
    let original = std::fs::read_to_string(fixture("volcado_sintetico.sql")).unwrap();
    assert!(
        original.contains(de),
        "el volcado sintético no tiene «{de}»"
    );
    let ruta = carpeta.join("volcado.sql");
    std::fs::write(&ruta, original.replacen(de, a, 1)).unwrap();
    ruta
}

fn es_fecha(texto: &str) -> bool {
    let b = texto.as_bytes();
    b.len() == 10
        && b.iter().enumerate().all(|(i, c)| match i {
            4 | 7 => *c == b'-',
            _ => c.is_ascii_digit(),
        })
}

// ── R1 ──────────────────────────────────────────────────────────────────

#[test]
fn r1_solo_saca_create_table_y_alter_table_sin_valores_en_ninguna_salida() {
    let carpeta = carpeta("r1-bien");
    let salida = carpeta.join("estructura.sql");
    let corrida = script_a(&fixture("volcado_sintetico.sql"), &salida);
    assert_eq!(corrida.status.code(), Some(0), "{}", texto(&corrida));

    let generada = std::fs::read_to_string(&salida).unwrap();
    let (cabecera, cuerpo): (Vec<&str>, Vec<&str>) =
        generada.lines().partition(|l| l.starts_with("--"));
    let esperado = std::fs::read_to_string(fixture("estructura_sintetica.sql")).unwrap();
    assert_eq!(
        cuerpo.join("\n").trim(),
        esperado.trim(),
        "fuera de los comentarios, la salida debe ser exactamente las sentencias CREATE TABLE y \
         ALTER TABLE del volcado, sin contadores AUTO_INCREMENT=<n>"
    );

    // El comentario inicial: fecha de generación y versión del servidor.
    assert!(generada.starts_with("--"), "{generada}");
    assert!(
        cabecera.iter().any(|l| l
            .strip_prefix("-- Generado: ")
            .is_some_and(|resto| es_fecha(resto.trim()))),
        "falta la fecha de generación: {cabecera:?}"
    );
    assert!(
        cabecera
            .iter()
            .any(|l| l.trim() == "-- Servidor de origen: MariaDB 12.3.4"),
        "falta la versión del servidor: {cabecera:?}"
    );
    // Ningún comentario del volcado (servidor, base, fecha) pasa a la salida.
    for del_volcado in [
        "phpMyAdmin",
        "Servidor:",
        "Base de datos",
        "base_sintetica",
        "Volcado",
    ] {
        assert!(!generada.contains(del_volcado), "salió «{del_volcado}»");
    }

    // Nada de filas, rutinas, disparadores, DEFINER ni SET.
    for prohibido in [
        MARCADOR,
        "INSERT",
        "DEFINER",
        "PROCEDURE",
        "TRIGGER",
        "SQL_MODE",
        "time_zone",
        "START TRANSACTION",
        "example.com",
    ] {
        assert!(
            !generada.contains(prohibido),
            "la salida trae «{prohibido}»"
        );
    }
    // La consola solo da conteos: ni valores ni nombres del volcado.
    let consola = texto(&corrida);
    for prohibido in [
        MARCADOR,
        "example.com",
        "usuario_inventado",
        "cli_sint",
        "`",
    ] {
        assert!(
            !consola.contains(prohibido),
            "la consola trae «{prohibido}»: {consola}"
        );
    }
    assert!(consola.contains("2 sentencias INSERT"), "{consola}");
    // La consola solo da conteos: 3 tablas, 3 CREATE TABLE y 6 ALTER TABLE.
    assert!(consola.contains("3 tablas"), "{consola}");
    assert!(consola.contains("3 CREATE TABLE"), "{consola}");
    assert!(consola.contains("6 ALTER TABLE"), "{consola}");
}

#[test]
fn r1_un_volcado_que_no_existe_termina_con_error_sin_crear_la_salida() {
    let carpeta = carpeta("r1-no-existe");
    let salida = carpeta.join("estructura.sql");
    let corrida = script_a(&carpeta.join("no-existe.sql"), &salida);
    assert_ne!(corrida.status.code(), Some(0), "{}", texto(&corrida));
    assert!(!salida.exists(), "creó la salida");
    assert!(texto(&corrida).contains("no existe"), "{}", texto(&corrida));
}

/// Una salida que ya existe y no debe cambiar cuando el script falla.
fn salida_previa(carpeta: &Path) -> PathBuf {
    let salida = carpeta.join("estructura.sql");
    std::fs::write(&salida, "-- la estructura anterior\n").unwrap();
    salida
}

#[test]
fn r1_un_volcado_sin_create_table_termina_con_error_sin_tocar_la_salida() {
    let carpeta = carpeta("r1-sin-create");
    let salida = salida_previa(&carpeta);
    let volcado = carpeta.join("solo-datos.sql");
    std::fs::write(
        &volcado,
        "-- Volcado de datos para la tabla `cli_sint`\n\
         INSERT INTO `cli_sint` (`id`, `nombre`) VALUES\n\
         (1, 'MARCADOR-SINTETICO');\n",
    )
    .unwrap();

    let corrida = script_a(&volcado, &salida);
    assert_ne!(corrida.status.code(), Some(0), "{}", texto(&corrida));
    assert_eq!(
        std::fs::read_to_string(&salida).unwrap(),
        "-- la estructura anterior\n"
    );
    assert!(!texto(&corrida).contains(MARCADOR), "{}", texto(&corrida));
}

#[test]
fn r1_una_salida_que_no_pasaria_r2_termina_con_error_sin_tocar_la_salida() {
    let casos = [
        // Un contador con espacios no lo quita el script, y R2 lo rechaza.
        (
            "con-contador",
            ") ENGINE=InnoDB AUTO_INCREMENT=5 ",
            ") ENGINE=InnoDB AUTO_INCREMENT = 5 ",
        ),
        // Un CREATE TABLE sin su `;` se tragaría las filas que siguen.
        (
            "sin-punto-y-coma",
            "COLLATE=utf8mb4_unicode_ci;\n\n--\n-- Volcado de datos para la tabla `cli_sint`",
            "COLLATE=utf8mb4_unicode_ci\n\n--\n-- Volcado de datos para la tabla `cli_sint`",
        ),
        // Un DEFINER en una sentencia que el script sí copia.
        (
            "con-definer",
            "  `b` varchar(20) NOT NULL\n",
            "  `b` varchar(20) NOT NULL COMMENT 'DEFINER'\n",
        ),
    ];
    for (nombre, de, a) in casos {
        let carpeta = carpeta(&format!("r1-{nombre}"));
        let salida = salida_previa(&carpeta);
        let volcado = variante(&carpeta, de, a);

        let corrida = script_a(&volcado, &salida);
        assert_ne!(
            corrida.status.code(),
            Some(0),
            "{nombre}: {}",
            texto(&corrida)
        );
        assert_eq!(
            std::fs::read_to_string(&salida).unwrap(),
            "-- la estructura anterior\n",
            "{nombre}: cambió la salida"
        );
        assert!(
            !texto(&corrida).contains(MARCADOR),
            "{nombre}: {}",
            texto(&corrida)
        );
        let sobrantes: Vec<_> = std::fs::read_dir(&carpeta)
            .unwrap()
            .map(|e| e.unwrap().file_name().to_string_lossy().into_owned())
            .filter(|n| n != "estructura.sql" && n != "volcado.sql")
            .collect();
        assert!(sobrantes.is_empty(), "{nombre}: dejó {sobrantes:?}");
    }
}

#[test]
fn r1_una_opcion_desconocida_termina_con_error_y_muestra_el_uso() {
    let corrida = script(&[Path::new("--otra")]);
    assert_ne!(corrida.status.code(), Some(0));
    assert!(texto(&corrida).contains("Uso:"), "{}", texto(&corrida));
}

// ── R2 ──────────────────────────────────────────────────────────────────

/// Las sentencias de un archivo SQL, sin los comentarios de línea: cada una
/// termina en una línea que acaba con `;`.
fn sentencias(sql: &str) -> Vec<String> {
    let mut sentencias = Vec::new();
    let mut actual = String::new();
    for linea in sql.lines().filter(|l| !l.trim_start().starts_with("--")) {
        if actual.is_empty() && linea.trim().is_empty() {
            continue;
        }
        actual.push_str(linea);
        actual.push('\n');
        if linea.trim_end().ends_with(';') {
            sentencias.push(std::mem::take(&mut actual));
        }
    }
    assert!(
        actual.trim().is_empty(),
        "el archivo termina a mitad de una sentencia"
    );
    sentencias
}

/// `AUTO_INCREMENT` seguido de `=` y un número, con espacios o sin ellos.
fn tiene_contador(texto: &str) -> bool {
    let mayusculas = texto.to_uppercase();
    mayusculas
        .match_indices("AUTO_INCREMENT")
        .any(|(i, palabra)| {
            let resto = mayusculas[i + palabra.len()..].trim_start();
            resto
                .strip_prefix('=')
                .is_some_and(|r| r.trim_start().starts_with(|c: char| c.is_ascii_digit()))
        })
}

/// Una corrida de 7 dígitos o más, como un teléfono, fuera de los
/// identificadores entre comillas invertidas (`backup_cierre_caida_20260930_…`
/// lleva una fecha en el nombre).
fn tiene_telefono(texto: &str) -> bool {
    let mut seguidos = 0;
    let mut en_identificador = false;
    texto.chars().any(|c| {
        if c == '`' {
            en_identificador = !en_identificador;
        }
        let cuenta = c.is_ascii_digit() && !en_identificador;
        seguidos = if cuenta { seguidos + 1 } else { 0 };
        seguidos >= 7
    })
}

#[test]
fn r2_la_estructura_solo_tiene_create_table_y_alter_table_sin_definer_ni_contadores() {
    let todas = sentencias(maria::PRODUCCION);
    assert!(
        todas.iter().any(|s| s.starts_with("CREATE TABLE ")),
        "la estructura no tiene ningún CREATE TABLE"
    );
    for (numero, sentencia) in todas.iter().enumerate() {
        let n = numero + 1;
        assert!(
            sentencia.starts_with("CREATE TABLE ") || sentencia.starts_with("ALTER TABLE "),
            "la sentencia {n} no es CREATE TABLE ni ALTER TABLE"
        );
        assert!(
            !sentencia.to_uppercase().contains("DEFINER"),
            "la sentencia {n} lleva DEFINER"
        );
        assert!(
            !tiene_contador(sentencia),
            "la sentencia {n} lleva AUTO_INCREMENT=<n>"
        );
    }
    // Lo que delataría un dato del volcado: filas, correos, hashes de
    // contraseña o teléfonos.
    let texto = maria::PRODUCCION;
    assert!(
        !texto
            .lines()
            .any(|l| l.to_uppercase().starts_with("INSERT")),
        "la estructura tiene una línea INSERT"
    );
    for (prohibido, nombre) in [("@", "una arroba"), ("$2y$", "un hash bcrypt")] {
        assert!(!texto.contains(prohibido), "la estructura tiene {nombre}");
    }
    assert!(
        !tiene_telefono(texto),
        "la estructura tiene 7 dígitos seguidos"
    );
}

#[tokio::test]
async fn r2_la_estructura_carga_en_mariadb_12_3_4_y_deja_sus_tablas_sin_filas() {
    let base = BaseMaria::nueva(&[maria::PRODUCCION]).await;
    let mut conn = base.admin().await;
    let version: String = sqlx::query_scalar("SELECT VERSION()")
        .fetch_one(&mut conn)
        .await
        .unwrap();
    assert!(version.starts_with("12.3.4"), "MariaDB {version}");

    let tablas: Vec<String> = sqlx::query_scalar(
        "SELECT CAST(table_name AS CHAR) FROM information_schema.tables \
         WHERE table_schema = DATABASE() AND table_type = 'BASE TABLE' ORDER BY 1",
    )
    .fetch_all(&mut conn)
    .await
    .unwrap();
    let creates = sentencias(maria::PRODUCCION)
        .iter()
        .filter(|s| s.starts_with("CREATE TABLE "))
        .count();
    assert!(!tablas.is_empty(), "no quedó ninguna tabla");
    assert_eq!(tablas.len(), creates, "una tabla por CREATE TABLE");
    for tabla in &tablas {
        let filas = base
            .numero(&format!("SELECT COUNT(*) FROM `{tabla}`"))
            .await;
        assert_eq!(filas, 0, "{tabla} tiene filas");
    }
}

// ── R3 ──────────────────────────────────────────────────────────────────

/// Archivos versionados fuera de `legacy/`.
fn versionados() -> Vec<String> {
    let salida = Command::new("git")
        .arg("-C")
        .arg(raiz())
        .args(["ls-files", "-z"])
        .output()
        .expect("no se pudo ejecutar git ls-files");
    assert!(salida.status.success(), "git ls-files falló");
    String::from_utf8_lossy(&salida.stdout)
        .split('\0')
        .filter(|ruta| !ruta.is_empty() && !ruta.starts_with("legacy/"))
        .map(str::to_owned)
        .collect()
}

/// La única excepción de R3: el volcado inventado de la prueba de R1.
const VOLCADO_SINTETICO: &str = "api/tests/fixtures/produccion/volcado_sintetico.sql";

/// Los fixtures de esta feature, que solo usan correos de `example.com` o de
/// `.local`.
const FIXTURES: &[&str] = &[
    VOLCADO_SINTETICO,
    "api/tests/fixtures/produccion/estructura_sintetica.sql",
    "api/tests/fixtures/importador/produccion_sintetica.sql",
];

#[test]
fn r3_ningun_archivo_versionado_trae_los_datos_de_un_volcado() {
    let mut con_datos = Vec::new();
    for ruta in versionados() {
        let Ok(bytes) = std::fs::read(raiz().join(&ruta)) else {
            continue;
        };
        let texto = String::from_utf8_lossy(&bytes);
        let marca = texto.contains("Volcado de datos para la tabla")
            || texto.contains("Dumping data for table");
        let filas = texto.lines().any(|l| l.starts_with("INSERT INTO"));
        if marca && filas && ruta != VOLCADO_SINTETICO {
            con_datos.push(ruta);
        }
    }
    assert!(
        con_datos.is_empty(),
        "archivos versionados con datos de un volcado:\n{}",
        con_datos.join("\n")
    );
}

/// Los correos de un texto: lo que rodea a cada `@` sin comillas invertidas
/// (`usuario`@`host` es un DEFINER, no un correo).
fn correos(texto: &str) -> Vec<String> {
    let es_de_correo = |c: char| c.is_ascii_alphanumeric() || "._%+-".contains(c);
    let mut correos = Vec::new();
    for (i, _) in texto.match_indices('@') {
        let antes: String = texto[..i]
            .chars()
            .rev()
            .take_while(|c| es_de_correo(*c))
            .collect::<Vec<_>>()
            .into_iter()
            .rev()
            .collect();
        let despues: String = texto[i + 1..]
            .chars()
            .take_while(|c| es_de_correo(*c))
            .collect();
        if !antes.is_empty() && despues.contains('.') {
            correos.push(format!("{antes}@{despues}"));
        }
    }
    correos
}

fn correo_permitido(correo: &str) -> bool {
    let dominio = correo.rsplit('@').next().unwrap_or_default().to_lowercase();
    dominio == "example.com" || dominio.ends_with(".example.com") || dominio.ends_with(".local")
}

#[test]
fn r3_los_fixtures_de_esta_feature_solo_usan_correos_de_example_com_o_local() {
    assert!(correo_permitido("ana@example.com") && correo_permitido("ana@bitacora.local"));
    assert!(!correo_permitido("ana@gmail.com") && !correo_permitido("ana@example.com.mx"));

    let mut ajenos = Vec::new();
    let mut vistos = 0;
    for ruta in FIXTURES {
        let texto = std::fs::read_to_string(raiz().join(ruta))
            .unwrap_or_else(|_| panic!("falta el fixture {ruta}"));
        for (numero, linea) in texto.lines().enumerate() {
            let encontrados = correos(linea);
            vistos += encontrados.len();
            // Solo archivo y línea: el fallo no debe mostrar el correo (R3).
            if encontrados.iter().any(|c| !correo_permitido(c)) {
                ajenos.push(format!("{ruta}:{}", numero + 1));
            }
        }
    }
    assert!(vistos >= 2, "no encontró los correos del volcado sintético");
    assert!(
        ajenos.is_empty(),
        "correos fuera de example.com y .local en:\n{}",
        ajenos.join("\n")
    );
}
