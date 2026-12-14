//! Pruebas de `scripts/grabar-fixtures` (specs/migracion-inventario-legacy).
//!
//! - En el CI: las guardas del script (R16), con un `docker` falso delante
//!   del `PATH` que anota cómo lo llamaron, y la normalización (R19).
//! - A mano (`#[ignore]`): la grabación de punta a punta contra
//!   `compose.fixtures.yml` (R15, R20, R23, R25). Las corren el implementer al
//!   entregar y el reviewer al revisar:
//!   `cargo test --manifest-path api/Cargo.toml --test legacy_grabacion -- --ignored`.

#![allow(clippy::expect_used, clippy::unwrap_used)]

use std::os::unix::fs::PermissionsExt;
use std::path::PathBuf;
use std::process::{Command, Output};

fn raiz() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("..")
        .canonicalize()
        .unwrap()
}

fn script() -> PathBuf {
    raiz().join("scripts/grabar-fixtures")
}

/// Carpeta temporal propia de una prueba (se borra al soltarse).
struct Temporal(PathBuf);

impl Temporal {
    fn nueva(nombre: &str) -> Self {
        let dir =
            std::env::temp_dir().join(format!("tracker-grabacion-{}-{nombre}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        Self(dir)
    }
}

impl Drop for Temporal {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}

/// Un `docker` falso que anota cada llamada (una línea con sus argumentos)
/// y sale con 0 sin hacer nada.
struct DockerFalso {
    dir: Temporal,
}

impl DockerFalso {
    fn nuevo(nombre: &str) -> Self {
        let dir = Temporal::nueva(nombre);
        let registro = dir.0.join("llamadas.log");
        let programa = dir.0.join("docker");
        std::fs::write(
            &programa,
            format!(
                "#!/usr/bin/env bash\nprintf '%s\\n' \"$*\" >> '{}'\nexit 0\n",
                registro.display()
            ),
        )
        .unwrap();
        std::fs::set_permissions(&programa, std::fs::Permissions::from_mode(0o755)).unwrap();
        Self { dir }
    }

    fn llamadas(&self) -> Vec<String> {
        std::fs::read_to_string(self.dir.0.join("llamadas.log"))
            .map(|t| t.lines().map(str::to_owned).collect())
            .unwrap_or_default()
    }

    fn path(&self) -> String {
        format!(
            "{}:{}",
            self.dir.0.display(),
            std::env::var("PATH").unwrap_or_default()
        )
    }
}

fn correr(argumentos: &[&str], variables: &[(&str, &str)], docker: &DockerFalso) -> Output {
    Command::new("bash")
        .arg(script())
        .args(argumentos)
        .current_dir(raiz())
        .env("PATH", docker.path())
        .envs(variables.iter().copied())
        .output()
        .expect("no se pudo ejecutar bash")
}

fn texto(bytes: &[u8]) -> String {
    String::from_utf8_lossy(bytes).into_owned()
}

// ── R16: el script no admite otro destino ───────────────────────────────

#[test]
fn r16_una_opcion_desconocida_sale_con_1_y_muestra_el_uso_sin_llamar_a_docker() {
    let docker = DockerFalso::nuevo("r16-opciones");
    for argumentos in [
        &["--servidor", "produccion.example.com"][..],
        &["--puerto", "3306"],
        &["--base", "bitacora"],
        &["--usuario", "root"],
        &["--clave", "secreta"],
        &["--host", "10.0.0.1"],
        &["--url", "mysql://otro@produccion.example.com/bitacora"],
        &["-x"],
        &["--solo"],
        &["--verificar", "extra"],
    ] {
        let salida = correr(argumentos, &[], &docker);
        assert_eq!(
            salida.status.code(),
            Some(1),
            "{argumentos:?}: {}",
            texto(&salida.stderr)
        );
        assert!(
            texto(&salida.stderr).contains("Uso:"),
            "{argumentos:?} no mostró el uso: {}",
            texto(&salida.stderr)
        );
        assert!(
            docker.llamadas().is_empty(),
            "{argumentos:?} llamó a docker: {:?}",
            docker.llamadas()
        );
    }
}

#[test]
fn r16_no_usa_variables_de_conexion_y_solo_nombra_compose_fixtures() {
    let docker = DockerFalso::nuevo("r16-variables");
    let salida_dir = Temporal::nueva("r16-salida");
    let otro = "produccion.example.com";
    let variables = [
        (
            "LEGACY_DATABASE_URL",
            "mysql://ajeno:ajena@produccion.example.com:3306/ajena",
        ),
        (
            "LEGACY_ADMIN_DATABASE_URL",
            "mysql://ajeno:ajena@produccion.example.com:3306/ajena",
        ),
        ("DB_HOST", otro),
        ("DB_PORT", "3306"),
        ("DB_NAME", "ajena"),
        ("DB_USER", "ajeno"),
        ("DB_PASS", "ajena"),
        ("COMPOSE_FILE", "compose.dev.yml"),
        ("COMPOSE_PROJECT_NAME", "ajeno"),
    ];
    let casos = salida_dir.0.join("casos.json");
    std::fs::write(
        &casos,
        r#"{
          "usuarios": { "admin": { "correo": "admin@bitacora.local", "login": "bitacora" } },
          "endpoints": [
            { "id": "GET bitacora:health.php", "tipo": "lectura",
              "casos": [{ "caso": "sin-sesion", "usuario": null }] }
          ]
        }"#,
    )
    .unwrap();
    // Con el docker falso nada levanta: el script falla al iniciar sesión,
    // después de levantar y restaurar, y apaga lo que levantó.
    let salida = correr(
        &[
            "--solo",
            "GET bitacora:health.php",
            "--casos",
            casos.to_str().unwrap(),
            "--salida",
            salida_dir.0.to_str().unwrap(),
        ],
        &variables,
        &docker,
    );
    let llamadas = docker.llamadas();
    assert!(
        llamadas.len() >= 2,
        "esperaba levantar y restaurar: {llamadas:?}\n{}",
        texto(&salida.stderr)
    );
    let compose = raiz().join("compose.fixtures.yml");
    let servicios = [
        "legacy-db-fixtures",
        "bitacora-fixtures",
        "planificador-fixtures",
    ];
    for llamada in &llamadas {
        assert!(
            llamada.starts_with(&format!("compose -f {} ", compose.display())),
            "llamada que no es de compose.fixtures.yml: {llamada}"
        );
        for ajeno in [otro, "ajeno", "ajena", "compose.dev.yml"] {
            assert!(
                !llamada.contains(ajeno),
                "la llamada usa «{ajeno}»: {llamada}"
            );
        }
        for palabra in llamada.split_whitespace() {
            if palabra.ends_with("-fixtures") {
                assert!(servicios.contains(&palabra), "servicio ajeno: {llamada}");
            }
        }
    }
    assert!(
        llamadas[0].contains(" up "),
        "lo primero es levantar: {llamadas:?}"
    );
    assert!(
        llamadas
            .iter()
            .any(|l| l.contains(" exec ") && l.contains("legacy-db-fixtures")),
        "restaura con exec en legacy-db-fixtures: {llamadas:?}"
    );
    assert!(
        llamadas.last().unwrap().contains(" down"),
        "lo último es apagar: {llamadas:?}"
    );
    assert_ne!(salida.status.code(), Some(0));
}
