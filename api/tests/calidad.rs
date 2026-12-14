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

    /// Ejecuta el `run:` de un paso del workflow como GitHub Actions con
    /// `shell: bash` (los `defaults` del workflow): `bash --noprofile --norc
    /// -eo pipefail`, con las variables del `env:` del workflow y un
    /// RUNNER_TEMP propio. `variables` manda sobre ellas.
    fn ejecutar_paso(&self, guion: &str, variables: &[(&str, &str)]) -> Output {
        assert!(
            workflow().contains("\ndefaults:\n  run:\n    shell: bash\n"),
            "el workflow debe fijar `shell: bash` para que cada paso pare en el primer error"
        );
        let runner_temp = self.dir.join("runner_temp").display().to_string();
        let mut entorno = env_del_workflow();
        entorno.push(("RUNNER_TEMP".to_string(), runner_temp));
        entorno.extend(
            variables
                .iter()
                .map(|(k, v)| (k.to_string(), v.to_string())),
        );
        let entorno: Vec<(&str, &str)> = entorno
            .iter()
            .map(|(k, v)| (k.as_str(), v.as_str()))
            .collect();
        self.bash(
            &["--noprofile", "--norc", "-eo", "pipefail", "-c"],
            guion,
            &entorno,
        )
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

    /// Un tar.gz como el de la release de gitleaks, con un `gitleaks` falso
    /// que anota cómo lo llamaron y sale con FALLA_GITLEAKS. Devuelve la ruta
    /// del archivo y su sha256.
    fn release_de_gitleaks(&self) -> (String, String) {
        let paquete = self.dir.join("paquete");
        std::fs::create_dir_all(&paquete).unwrap();
        escribir_ejecutable(
            &paquete.join("gitleaks"),
            "#!/usr/bin/env bash\n\
             echo \"gitleaks $*\" >> \"$REGISTRO\"\n\
             exit \"${FALLA_GITLEAKS:-0}\"\n",
        );
        let archivo = self.dir.join("gitleaks.tar.gz");
        let tar = Command::new("tar")
            .arg("-czf")
            .arg(&archivo)
            .arg("-C")
            .arg(&paquete)
            .arg("gitleaks")
            .status()
            .expect("no se pudo ejecutar tar");
        assert!(tar.success());
        let suma = Command::new("sha256sum")
            .arg(&archivo)
            .output()
            .expect("no se pudo ejecutar sha256sum");
        let suma = String::from_utf8(suma.stdout).unwrap();
        let suma = suma.split_whitespace().next().unwrap().to_string();
        (archivo.display().to_string(), suma)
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

/// Variables del `env:` de nivel superior del workflow, que GitHub pasa a
/// todos los pasos.
fn env_del_workflow() -> Vec<(String, String)> {
    workflow()
        .lines()
        .skip_while(|l| *l != "env:")
        .skip(1)
        .take_while(|l| l.is_empty() || l.starts_with("  "))
        .map(str::trim)
        .filter(|l| !l.is_empty() && !l.starts_with('#'))
        .filter_map(|l| l.split_once(": "))
        .map(|(k, v)| (k.to_string(), v.trim_matches('"').to_string()))
        .collect()
}

fn variable_del_workflow(nombre: &str) -> String {
    env_del_workflow()
        .into_iter()
        .find_map(|(k, v)| (k == nombre).then_some(v))
        .unwrap_or_else(|| panic!("el env: del workflow no define {nombre}"))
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
    // En cada PR la auditoría es la de AUDIT_CMD (api/ y web/), no la de legacy/.
    assert!(
        !harness.contains("audit-deps"),
        "el job de PR no audita legacy/"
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
fn r14_la_auditoria_semanal_revisa_legacy_y_solo_avisa() {
    let auditoria = job("audit");
    let legacy = run_del_paso(&auditoria, "Audit legacy/ (solo avisa)");

    // Con composer encontrando un aviso en los dos repos, el paso no falla
    // pero deja un ::warning por repo en el resumen de GitHub.
    let falsos = AuditoresFalsos::nuevos("r14-legacy");
    let salida = falsos.ejecutar_paso(&legacy, &[("FALLA_COMPOSER", "1")]);
    assert!(salida.status.success(), "{salida:?}");
    let stdout = String::from_utf8_lossy(&salida.stdout);
    for repo in ["legacy/bitacora", "legacy/planificador"] {
        assert!(
            stdout.contains(&format!("::warning title=Auditoría de {repo}")),
            "{stdout}"
        );
    }
    let llamadas = falsos.llamadas();
    assert_eq!(llamadas.matches("composer audit").count(), 2, "{llamadas}");
    assert!(
        !llamadas.contains("cargo"),
        "solo audita legacy/: {llamadas}"
    );
}

#[test]
fn r14_rust_toolchain_fija_la_version_de_stack_md_con_clippy_y_rustfmt() {
    let toolchain = std::fs::read_to_string(raiz().join("api/rust-toolchain.toml"))
        .expect("falta api/rust-toolchain.toml");
    assert!(toolchain.contains("channel = \"1.100.1\""), "{toolchain}");
    assert!(toolchain.contains("\"clippy\"") && toolchain.contains("\"rustfmt\""));
}

// ── Herramientas de seguridad del CI ────────────────────────────────────
// cargo-deny, gitleaks y zizmor, aprobadas en .claude/stack-profile.md
// («Herramientas propuestas»). No salen de una spec, así que no llevan R-id.
// Como con la auditoría, se ejecuta el `run:` real de cada paso del job de
// PR con los programas falsos delante del PATH.

/// Una versión exacta `X.Y.Z`, sin rangos ni `latest`.
fn es_version_exacta(version: &str) -> bool {
    let partes: Vec<&str> = version.split('.').collect();
    partes.len() == 3
        && partes
            .iter()
            .all(|p| !p.is_empty() && p.chars().all(|c| c.is_ascii_digit()))
}

const PASO_CARGO_DENY: &str = "cargo-deny (avisos, licencias, duplicados y orígenes de api/)";

#[test]
fn ci_cargo_deny_revisa_api_con_su_deny_toml_y_version_fijada() {
    let version = variable_del_workflow("CARGO_DENY_VERSION");
    assert!(es_version_exacta(&version), "{version}");
    let paso = run_del_paso(&job("harness"), PASO_CARGO_DENY);

    let falsos = AuditoresFalsos::nuevos("ci-deny-ok");
    let instalada = format!("cargo-deny {version}");
    let salida = falsos.ejecutar_paso(&paso, &[("VERSION_CARGO", &instalada)]);

    assert!(salida.status.success(), "{salida:?}");
    let llamadas = falsos.llamadas();
    // Sin --config, cargo-deny toma el deny.toml que está junto al manifiesto.
    assert!(
        llamadas.contains("cargo deny --manifest-path api/Cargo.toml --locked check"),
        "{llamadas}"
    );
    assert!(!llamadas.contains("cargo install"), "{llamadas}");

    let config =
        std::fs::read_to_string(raiz().join("api/deny.toml")).expect("falta api/deny.toml");
    for regla in [
        // Los duplicados solo avisan.
        "multiple-versions = \"warn\"",
        // Solo crates.io: ningún otro registro ni repositorio git.
        "unknown-registry = \"deny\"",
        "unknown-git = \"deny\"",
        "allow-registry = [\"https://github.com/rust-lang/crates.io-index\"]",
        "allow-git = []",
    ] {
        assert!(config.contains(regla), "api/deny.toml no tiene {regla:?}");
    }
}

#[test]
fn ci_cargo_deny_bloquea_si_encuentra_algo() {
    let version = variable_del_workflow("CARGO_DENY_VERSION");
    let paso = run_del_paso(&job("harness"), PASO_CARGO_DENY);

    let falsos = AuditoresFalsos::nuevos("ci-deny-falla");
    let instalada = format!("cargo-deny {version}");
    let salida = falsos.ejecutar_paso(
        &paso,
        &[("VERSION_CARGO", &instalada), ("FALLA_CARGO", "1")],
    );

    assert!(
        !salida.status.success(),
        "un aviso, una licencia o un origen no permitidos deben bloquear"
    );
    assert!(
        falsos
            .llamadas()
            .contains("cargo deny --manifest-path api/Cargo.toml")
    );
}

#[test]
fn ci_la_cache_de_cargo_no_cuela_otra_version_de_cargo_audit_ni_de_cargo_deny() {
    // (job, paso, herramienta, variable con su versión)
    let instalaciones = [
        (
            "harness",
            "cargo-audit (para AUDIT_CMD)",
            "cargo-audit",
            "CARGO_AUDIT_VERSION",
        ),
        ("audit", "cargo-audit", "cargo-audit", "CARGO_AUDIT_VERSION"),
        (
            "harness",
            PASO_CARGO_DENY,
            "cargo-deny",
            "CARGO_DENY_VERSION",
        ),
    ];
    for (nombre_job, nombre_paso, herramienta, variable) in instalaciones {
        let paso = run_del_paso(&job(nombre_job), nombre_paso);
        let version = variable_del_workflow(variable);

        // restore-keys de la caché puede traer el binario de otra versión:
        // se reinstala encima (--force) la fijada.
        let falsos = AuditoresFalsos::nuevos(&format!("ci-cache-vieja-{nombre_job}-{herramienta}"));
        let vieja = format!("{herramienta} 0.0.1");
        let salida = falsos.ejecutar_paso(&paso, &[("VERSION_CARGO", &vieja)]);
        assert!(salida.status.success(), "{nombre_paso}: {salida:?}");
        let instalar = format!("cargo install {herramienta} --version {version} --locked --force");
        assert!(
            falsos.llamadas().contains(&instalar),
            "{nombre_paso}: {}",
            falsos.llamadas()
        );
        drop(falsos);

        // Con la fijada ya en la caché no se compila otra vez. cargo audit
        // --version dice «cargo-audit-audit 0.23.0»: cuenta la última palabra.
        let falsos =
            AuditoresFalsos::nuevos(&format!("ci-cache-al-dia-{nombre_job}-{herramienta}"));
        let al_dia = format!("{herramienta}-audit {version}");
        let salida = falsos.ejecutar_paso(&paso, &[("VERSION_CARGO", &al_dia)]);
        assert!(salida.status.success(), "{nombre_paso}: {salida:?}");
        assert!(
            !falsos.llamadas().contains("cargo install"),
            "{nombre_paso}: {}",
            falsos.llamadas()
        );
    }
}

const PASO_GITLEAKS: &str = "gitleaks (secretos en el historial de git)";

#[test]
fn ci_gitleaks_revisa_todo_el_historial_con_el_binario_verificado() {
    let version = variable_del_workflow("GITLEAKS_VERSION");
    let harness = job("harness");
    let paso = run_del_paso(&harness, PASO_GITLEAKS);

    let falsos = AuditoresFalsos::nuevos("ci-gitleaks-ok");
    let (descarga, sha256) = falsos.release_de_gitleaks();
    let salida = falsos.ejecutar_paso(
        &paso,
        &[("DESCARGA_FALSA", &descarga), ("GITLEAKS_SHA256", &sha256)],
    );

    assert!(salida.status.success(), "{salida:?}");
    let llamadas = falsos.llamadas();
    let release = format!(
        "https://github.com/gitleaks/gitleaks/releases/download/v{version}/gitleaks_{version}_linux_x64.tar.gz"
    );
    assert!(llamadas.contains(&release), "{llamadas}");
    // `gitleaks git` recorre todos los commits que trae el checkout
    // (fetch-depth: 0) y --redact no deja el secreto en el registro del CI.
    // .gitleaks.toml suma a las reglas por defecto las URL de base con
    // contraseña y el DSN de Sentry.
    let gitleaks = llamadas
        .lines()
        .find(|l| l.starts_with("gitleaks "))
        .unwrap_or_else(|| panic!("no se ejecutó gitleaks: {llamadas}"));
    for opcion in [
        "gitleaks git ",
        "--config .gitleaks.toml",
        "--redact",
        "--exit-code 1",
    ] {
        assert!(gitleaks.contains(opcion), "{gitleaks}");
    }
    assert!(harness.contains("fetch-depth: 0"));
    let config =
        std::fs::read_to_string(raiz().join(".gitleaks.toml")).expect("falta .gitleaks.toml");
    for pieza in [
        "useDefault = true",
        "id = \"credencial-en-url-de-base\"",
        "id = \"dsn-de-sentry\"",
    ] {
        assert!(config.contains(pieza), ".gitleaks.toml no tiene {pieza:?}");
    }
}

#[test]
fn ci_gitleaks_no_ejecuta_un_binario_con_otro_sha256() {
    let paso = run_del_paso(&job("harness"), PASO_GITLEAKS);

    // La descarga falsa no es la release real: no tiene el sha256 fijado.
    let falsos = AuditoresFalsos::nuevos("ci-gitleaks-sha256");
    let (descarga, _) = falsos.release_de_gitleaks();
    let salida = falsos.ejecutar_paso(&paso, &[("DESCARGA_FALSA", &descarga)]);

    assert!(
        !salida.status.success(),
        "un binario con otro sha256 no pasa"
    );
    let llamadas = falsos.llamadas();
    assert!(
        !llamadas.lines().any(|l| l.starts_with("gitleaks ")),
        "no debe ejecutarse: {llamadas}"
    );
}

#[test]
fn ci_gitleaks_bloquea_si_encuentra_un_secreto() {
    let paso = run_del_paso(&job("harness"), PASO_GITLEAKS);

    let falsos = AuditoresFalsos::nuevos("ci-gitleaks-secreto");
    let (descarga, sha256) = falsos.release_de_gitleaks();
    let salida = falsos.ejecutar_paso(
        &paso,
        &[
            ("DESCARGA_FALSA", &descarga),
            ("GITLEAKS_SHA256", &sha256),
            ("FALLA_GITLEAKS", "1"),
        ],
    );

    assert!(
        !salida.status.success(),
        "un secreto en el historial bloquea"
    );
}

#[test]
fn ci_gitleaks_fija_la_version_y_el_sha256_sin_la_accion_de_pago() {
    let version = variable_del_workflow("GITLEAKS_VERSION");
    assert!(es_version_exacta(&version), "{version}");
    let sha256 = variable_del_workflow("GITLEAKS_SHA256");
    assert!(
        sha256.len() == 64 && sha256.chars().all(|c| matches!(c, '0'..='9' | 'a'..='f')),
        "{sha256}"
    );
    // La acción oficial de gitleaks pide licencia de pago en organizaciones.
    let texto = workflow();
    assert!(
        !texto
            .lines()
            .any(|l| l.trim_start().starts_with("uses:") && l.contains("gitleaks")),
        "gitleaks se descarga de su release, no con una acción"
    );
}

const PASO_ZIZMOR: &str = "zizmor (análisis estático de los workflows)";

#[test]
fn ci_zizmor_revisa_los_workflows_sin_red_con_version_fijada() {
    let version = variable_del_workflow("ZIZMOR_VERSION");
    assert!(es_version_exacta(&version), "{version}");
    let paso = run_del_paso(&job("harness"), PASO_ZIZMOR);

    let falsos = AuditoresFalsos::nuevos("ci-zizmor-ok");
    let salida = falsos.ejecutar_paso(&paso, &[]);

    assert!(salida.status.success(), "{salida:?}");
    // .github/ entero: los workflows y dependabot.yml.
    let llamadas = falsos.llamadas();
    assert!(
        llamadas.contains(&format!("pipx run zizmor=={version} --offline .github/")),
        "{llamadas}"
    );
}

#[test]
fn ci_zizmor_bloquea_si_encuentra_algo() {
    let paso = run_del_paso(&job("harness"), PASO_ZIZMOR);

    let falsos = AuditoresFalsos::nuevos("ci-zizmor-falla");
    let salida = falsos.ejecutar_paso(&paso, &[("FALLA_PIPX", "1")]);

    assert!(!salida.status.success(), "un hallazgo de zizmor bloquea");
}

#[test]
fn ci_las_acciones_van_fijadas_por_sha_con_su_version() {
    let texto = workflow();
    let usos: Vec<&str> = texto
        .lines()
        .filter_map(|l| l.trim().strip_prefix("uses: "))
        .collect();
    assert!(!usos.is_empty());
    for uso in usos {
        // «dueño/acción@<SHA de 40> # vX.Y.Z»: un tag se puede mover; un SHA,
        // no. El comentario dice la versión y Dependabot lo actualiza.
        let (accion, resto) = uso.split_once('@').unwrap_or_else(|| panic!("{uso}"));
        let (sha, version) = resto
            .split_once(" # v")
            .unwrap_or_else(|| panic!("{accion}: falta « # vX.Y.Z» tras el SHA"));
        assert!(
            sha.len() == 40 && sha.chars().all(|c| matches!(c, '0'..='9' | 'a'..='f')),
            "{accion}: {sha:?} no es un SHA de 40 caracteres"
        );
        assert!(es_version_exacta(version), "{accion}: v{version}");
    }
}

#[test]
fn ci_los_checkout_no_guardan_el_token_en_disco() {
    for nombre in ["harness", "audit"] {
        let texto = job(nombre);
        let checkout = texto
            .split("- name: ")
            .find(|paso| paso.contains("uses: actions/checkout@"))
            .unwrap_or_else(|| panic!("el job {nombre} no hace checkout"));
        assert!(
            checkout.contains("persist-credentials: false"),
            "{nombre}: {checkout}"
        );
    }
}
