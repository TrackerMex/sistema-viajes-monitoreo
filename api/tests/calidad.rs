//! R13: `./init.sh` instala, compila, prueba y revisa lint, tipos y formato de
//! `api/` y de `web/`. Estas pruebas comprueban que `init.config.sh` activa
//! cada paso para las dos partes; que todo termine en verde lo comprueba
//! correr `./init.sh` (lo hacen el implementer, el reviewer y el CI, R14).

#![allow(clippy::expect_used, clippy::unwrap_used)]

use std::path::PathBuf;
use std::process::Command;

fn raiz() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("..")
}

/// Valor de una variable de `init.config.sh` tal como la ve `init.sh`.
fn de_init_config(variable: &str) -> String {
    let salida = Command::new("bash")
        .arg("-c")
        .arg(format!(
            "source ./init.config.sh && printf '%s' \"${variable}\""
        ))
        .current_dir(raiz())
        .output()
        .expect("no se pudo ejecutar bash");
    assert!(salida.status.success(), "init.config.sh falló al cargarse");
    String::from_utf8(salida.stdout).unwrap()
}

fn exige(variable: &str, piezas: &[&str]) {
    let valor = de_init_config(variable);
    for pieza in piezas {
        assert!(
            valor.contains(pieza),
            "{variable} = {valor:?} no incluye {pieza:?}"
        );
    }
}

#[test]
fn r13_init_config_instala_con_el_lockfile_congelado() {
    exige("INSTALL_CMD", &["pnpm install --frozen-lockfile"]);
}

#[test]
fn r13_init_config_compila_api_y_web() {
    exige(
        "BUILD_CMD",
        &[
            "cargo build --locked --manifest-path api/Cargo.toml",
            "pnpm --dir web build",
        ],
    );
}

#[test]
fn r13_init_config_prueba_api_y_web() {
    exige(
        "TEST_CMD",
        &[
            "cargo test --locked --manifest-path api/Cargo.toml",
            "pnpm --dir web test",
        ],
    );
}

#[test]
fn r13_init_config_revisa_el_lint_de_api_y_web_sin_avisos() {
    exige(
        "LINT_CMD",
        &[
            "cargo clippy --locked --manifest-path api/Cargo.toml --all-targets -- -D warnings",
            "pnpm --dir web lint",
        ],
    );
    let web = std::fs::read_to_string(raiz().join("web/package.json")).unwrap();
    assert!(
        web.contains("\"lint\": \"oxlint --deny-warnings\""),
        "web/package.json"
    );
}

#[test]
fn r13_init_config_revisa_los_tipos_de_web() {
    // Los tipos de api/ los revisa el compilador en BUILD_CMD.
    exige("TYPECHECK_CMD", &["pnpm --dir web typecheck"]);
    let web = std::fs::read_to_string(raiz().join("web/package.json")).unwrap();
    assert!(
        web.contains("\"typecheck\": \"tsc --noEmit\""),
        "web/package.json"
    );
}

#[test]
fn r13_init_config_revisa_el_formato_de_rust_y_de_web() {
    // scripts/format --check pasa rustfmt por api/ y oxfmt por web/.
    exige("FORMAT_CMD", &["bash scripts/format --check"]);
}

#[test]
fn r13_init_config_audita_las_dependencias() {
    // scripts/audit-deps corre cargo audit (api/Cargo.lock) y pnpm audit.
    exige("AUDIT_CMD", &["bash scripts/audit-deps"]);
}
