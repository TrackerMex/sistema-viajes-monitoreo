//! La estructura de producción en el repo, sin datos
//! (specs/migracion-esquema-produccion, R1, R2 y R3).
//!
//! R1 corre `scripts/estructura-produccion` sobre un volcado inventado con la
//! forma de phpMyAdmin (`fixtures/produccion/volcado_sintetico.sql`): sus
//! valores llevan el texto `MARCADOR-SINTETICO`, que no debe salir por ningún
//! lado.

#![allow(clippy::expect_used, clippy::unwrap_used)]

use std::path::{Path, PathBuf};
use std::process::{Command, Output};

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
