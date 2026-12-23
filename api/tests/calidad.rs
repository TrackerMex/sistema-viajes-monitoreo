//! R13: `./init.sh` instala, compila, prueba y revisa lint, tipos y formato de
//! `api/` y de `web/`. Estas pruebas comprueban que `init.config.sh` activa
//! cada paso para las dos partes; que todo termine en verde lo comprueba
//! correr `./init.sh` (lo hacen el implementer, el reviewer y el CI, R14).

#![allow(clippy::expect_used, clippy::unwrap_used)]

use std::os::unix::fs::PermissionsExt;
use std::path::PathBuf;
use std::process::{Command, Output};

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

// ── Auditoría con auditores falsos ──────────────────────────────────────
// La auditoría real necesita red. Estas pruebas ponen delante del PATH un
// `cargo`, un `pnpm`, un `composer` y un `pipx` falsos que anotan cómo los
// llamaron y salen con el código que se les pida, más un `curl` falso que
// «descarga» un archivo local, y ejecutan el comando de verdad.

/// Directorio temporal con los auditores falsos y su registro de llamadas.
struct AuditoresFalsos {
    dir: PathBuf,
}

impl AuditoresFalsos {
    fn nuevos(nombre: &str) -> Self {
        let dir =
            std::env::temp_dir().join(format!("tracker-auditores-{}-{nombre}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(dir.join("runner_temp")).unwrap();
        for programa in ["cargo", "pnpm", "composer", "pipx"] {
            let variable = programa.to_uppercase();
            // `… --version` responde VERSION_<PROGRAMA> (p. ej. «cargo-deny
            // 0.22.3»). Si falla, imprime un ID de aviso, como los auditores
            // reales, para que scripts/audit-deps lo trate como vulnerabilidad.
            let guion = format!(
                "#!/usr/bin/env bash\n\
                 echo \"{programa} $*\" >> \"$REGISTRO\"\n\
                 case \"$*\" in *--version) echo \"${{VERSION_{variable}:-{programa} falso}}\"; exit 0 ;; esac\n\
                 if [ \"${{FALLA_{variable}:-0}}\" != 0 ]; then echo GHSA-aaaa-bbbb-cccc; fi\n\
                 exit \"${{FALLA_{variable}:-0}}\"\n"
            );
            escribir_ejecutable(&dir.join(programa), &guion);
        }
        // curl no baja nada: copia DESCARGA_FALSA en el archivo de `-o`.
        escribir_ejecutable(
            &dir.join("curl"),
            "#!/usr/bin/env bash\n\
             echo \"curl $*\" >> \"$REGISTRO\"\n\
             while [ $# -gt 0 ]; do\n\
             if [ \"$1\" = -o ]; then cp \"$DESCARGA_FALSA\" \"$2\"; fi\n\
             shift\n\
             done\n",
        );
        Self { dir }
    }

    /// Ejecuta `guion` con bash desde la raíz, con los falsos en el PATH.
    fn ejecutar(&self, guion: &str, variables: &[(&str, &str)]) -> Output {
        self.bash(&["-c"], guion, variables)
    }
    fn bash(&self, opciones: &[&str], guion: &str, variables: &[(&str, &str)]) -> Output {
        let path = format!(
            "{}:{}",
            self.dir.display(),
            std::env::var("PATH").unwrap_or_default()
        );
        let mut comando = Command::new("bash");
        comando
            .args(opciones)
            .arg(guion)
            .current_dir(raiz())
            .env_remove("AUDIT_LEVEL")
            .envs([("PATH", path), ("REGISTRO", self.registro())])
            .envs(variables.iter().copied());
        comando.output().expect("no se pudo ejecutar bash")
    }
    fn registro(&self) -> String {
        self.dir.join("registro").display().to_string()
    }

    fn llamadas(&self) -> String {
        std::fs::read_to_string(self.registro()).unwrap_or_default()
    }
}

impl Drop for AuditoresFalsos {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.dir);
    }
}

fn escribir_ejecutable(ruta: &std::path::Path, guion: &str) {
    std::fs::write(ruta, guion).unwrap();
    std::fs::set_permissions(ruta, std::fs::Permissions::from_mode(0o755)).unwrap();
}

/// Lo que hace init.sh con AUDIT_CMD (init.sh, «Auditoría de dependencias»).
const AUDITORIA_DE_INIT_SH: &str = "source ./init.config.sh && (eval \"$AUDIT_CMD\")";

#[test]
fn r13_la_auditoria_de_init_sh_corre_cargo_audit_y_pnpm_audit_y_no_legacy() {
    let falsos = AuditoresFalsos::nuevos("r13-ok");
    let salida = falsos.ejecutar(AUDITORIA_DE_INIT_SH, &[]);

    assert!(salida.status.success(), "{salida:?}");
    let llamadas = falsos.llamadas();
    assert!(
        llamadas.contains("cargo audit --file api/Cargo.lock"),
        "{llamadas}"
    );
    assert!(
        llamadas.contains("pnpm audit --audit-level high"),
        "{llamadas}"
    );
    // legacy/ no bloquea los PR: se audita solo en el job semanal (R14).
    assert!(!llamadas.contains("composer"), "{llamadas}");
}

#[test]
fn r13_la_auditoria_de_init_sh_respeta_audit_level() {
    let falsos = AuditoresFalsos::nuevos("r13-nivel");
    let salida = falsos.ejecutar(AUDITORIA_DE_INIT_SH, &[("AUDIT_LEVEL", "critical")]);

    assert!(salida.status.success(), "{salida:?}");
    assert!(
        falsos
            .llamadas()
            .contains("pnpm audit --audit-level critical")
    );
}

#[test]
fn r13_la_auditoria_de_init_sh_falla_si_cargo_audit_encuentra_algo() {
    let falsos = AuditoresFalsos::nuevos("r13-cargo");
    let salida = falsos.ejecutar(AUDITORIA_DE_INIT_SH, &[("FALLA_CARGO", "1")]);
    assert!(!salida.status.success(), "un aviso de api/ debe bloquear");
}

#[test]
fn r13_la_auditoria_de_init_sh_falla_si_pnpm_audit_encuentra_algo() {
    let falsos = AuditoresFalsos::nuevos("r13-pnpm");
    let salida = falsos.ejecutar(AUDITORIA_DE_INIT_SH, &[("FALLA_PNPM", "1")]);
    assert!(!salida.status.success(), "un aviso de web/ debe bloquear");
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
fn r14_el_job_de_init_sh_levanta_la_base_y_corre_init_sh() {
    let harness = job("harness");
    let pasos = [
        "api/rust-toolchain.toml",
        "pnpm/action-setup",
        "node-version-file: .nvmrc",
        "cargo install cargo-audit",
        "docker compose -f compose.dev.yml up -d --wait db",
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
    // En cada PR la auditoría es la de AUDIT_CMD (api/ y web/).
    assert!(
        !harness.contains("audit-deps"),
        "el job de PR usa AUDIT_CMD"
    );
}

/// Guion del `run: |` del paso `nombre` dentro del texto de un job.
fn run_del_paso(job: &str, nombre: &str) -> String {
    let mut lineas = job
        .lines()
        .skip_while(|l| l.trim() != format!("- name: {nombre}"))
        .skip(1)
        .skip_while(|l| l.trim() != "run: |");
    let cabecera = lineas
        .next()
        .unwrap_or_else(|| panic!("el paso {nombre:?} no tiene un run: |"));
    let sangria = cabecera.len() - cabecera.trim_start().len() + 2;
    lineas
        .take_while(|l| l.trim().is_empty() || l.len() - l.trim_start().len() >= sangria)
        .map(|l| l.get(sangria..).unwrap_or(""))
        .collect::<Vec<_>>()
        .join("\n")
}

#[test]
fn r14_la_auditoria_semanal_bloquea_por_api_y_web_con_la_auditoria_de_init_sh() {
    let auditoria = job("audit");
    assert!(auditoria.contains("cargo install cargo-audit"));
    assert!(auditoria.contains("pnpm/action-setup"));
    let api_y_web = run_del_paso(&auditoria, "Audit api/ y web/ (bloquea)");
    assert_eq!(api_y_web.trim(), AUDITORIA_DE_INIT_SH);
}

#[test]
fn r14_todo_script_que_invoca_el_workflow_existe() {
    let texto = workflow();
    let invocados: std::collections::BTreeSet<&str> = texto
        .lines()
        .filter(|l| !l.trim_start().starts_with('#'))
        .flat_map(|l| l.split("scripts/").skip(1))
        .map(|resto| {
            let fin = resto
                .find(|c: char| !(c.is_ascii_alphanumeric() || "-_./".contains(c)))
                .unwrap_or(resto.len());
            &resto[..fin]
        })
        .collect();
    assert!(!invocados.is_empty(), "el workflow ya no invoca scripts/");
    let faltan: Vec<_> = invocados
        .into_iter()
        .filter(|nombre| !raiz().join("scripts").join(nombre).is_file())
        .collect();
    assert!(
        faltan.is_empty(),
        "harness.yml invoca scripts que no existen: {faltan:?}"
    );
}
