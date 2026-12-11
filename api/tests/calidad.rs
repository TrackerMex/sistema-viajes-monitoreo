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

// ── R14 ─────────────────────────────────────────────────────────────────

fn workflow() -> String {
    std::fs::read_to_string(raiz().join(".github/workflows/harness.yml"))
        .expect("falta .github/workflows/harness.yml")
}

/// Líneas del job `nombre:` del workflow, hasta la siguiente clave con la
/// misma sangría (otro job) o menos.
fn job(nombre: &str) -> String {
    let texto = workflow();
    let mut lineas = texto.lines().skip_while(|l| *l != format!("  {nombre}:"));
    let cabecera = lineas
        .next()
        .unwrap_or_else(|| panic!("el workflow no tiene el job {nombre}"));
    let cuerpo = lineas.take_while(|l| l.is_empty() || l.starts_with("   "));
    std::iter::once(cabecera)
        .chain(cuerpo)
        .collect::<Vec<_>>()
        .join("\n")
}

#[test]
fn r14_el_ci_corre_en_cada_pr_y_en_cada_push_a_main() {
    let texto = workflow();
    assert!(
        texto.contains("\n  pull_request:"),
        "falta el disparador pull_request"
    );
    assert!(
        texto.contains("\n  push:\n    branches:\n      - main\n"),
        "falta el disparador push a main"
    );
}

#[test]
fn r14_el_job_de_init_sh_levanta_las_dos_bases_y_corre_init_sh() {
    let harness = job("harness");
    let pasos = [
        // legacy/ trae el seed de MariaDB y el PHP que cita la paridad (R4).
        "submodules: true",
        "api/rust-toolchain.toml",
        "pnpm/action-setup",
        "node-version-file: .nvmrc",
        "cargo install cargo-audit",
        "docker compose -f compose.dev.yml up -d --wait db legacy-db",
        "bash ./init.sh",
    ];
    let mut anterior = 0;
    for paso in pasos {
        let posicion = harness
            .find(paso)
            .unwrap_or_else(|| panic!("el job harness no tiene {paso:?}"));
        assert!(posicion >= anterior, "{paso:?} está fuera de orden");
        anterior = posicion;
    }
}

#[test]
fn r14_la_auditoria_semanal_instala_cargo_audit_y_es_estricta() {
    let auditoria = job("audit");
    assert!(auditoria.contains("cargo install cargo-audit"));
    assert!(auditoria.contains("pnpm/action-setup"));
    assert!(auditoria.contains("bash scripts/audit-deps --strict"));
}

#[test]
fn r14_rust_toolchain_fija_la_version_de_stack_md_con_clippy_y_rustfmt() {
    let toolchain = std::fs::read_to_string(raiz().join("api/rust-toolchain.toml"))
        .expect("falta api/rust-toolchain.toml");
    assert!(toolchain.contains("channel = \"1.100.1\""), "{toolchain}");
    assert!(toolchain.contains("\"clippy\"") && toolchain.contains("\"rustfmt\""));
}
