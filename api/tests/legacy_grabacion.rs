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
    // Las URL van sin clave: la de DB_PASS basta para comprobar que el
    // script no la usa, y gitleaks no ve una credencial donde no la hay.
    let variables = [
        (
            "LEGACY_DATABASE_URL",
            "mysql://ajeno@produccion.example.com:3306/ajena",
        ),
        (
            "LEGACY_ADMIN_DATABASE_URL",
            "mysql://ajeno@produccion.example.com:3306/ajena",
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

// ── R19: normalización cerrada y anotada ────────────────────────────────

fn normalizar(entrada: &serde_json::Value) -> serde_json::Value {
    use std::io::Write;
    let mut hijo = Command::new("bash")
        .arg(script())
        .arg("normalizar")
        .current_dir(raiz())
        .stdin(std::process::Stdio::piped())
        .stdout(std::process::Stdio::piped())
        .stderr(std::process::Stdio::piped())
        .spawn()
        .unwrap();
    hijo.stdin
        .take()
        .unwrap()
        .write_all(entrada.to_string().as_bytes())
        .unwrap();
    let salida = hijo.wait_with_output().unwrap();
    assert!(
        salida.status.success(),
        "normalizar falló: {}",
        texto(&salida.stderr)
    );
    serde_json::from_slice(&salida.stdout).unwrap()
}

#[test]
fn r19_quita_el_bom_y_reemplaza_jwt_hora_de_php_y_lo_declarado() {
    // Un JWT con la forma de los del PHP (no firmado con ningún secreto real).
    // Armado por partes: el código no lleva un JWT literal.
    let jwt = [
        "eyJ0eXAiOiJKV1QiLCJhbGciOiJIUzI1NiJ9",
        "eyJzdWIiOjF9",
        "c2luLWZpcm1hLXJlYWw",
    ]
    .join(".");
    let cuerpo = serde_json::json!({
        "ok": true,
        "token": jwt,
        "expires_at": 1_797_040_800,
        "user": { "email": "admin@bitacora.local", "nota": format!("Bearer {jwt}") },
        "data": [{ "id": 1, "generado": "a" }, { "id": 2, "generado": "b" }],
        "creado": "2026-12-11 12:00:00"
    });
    let entrada = serde_json::json!({
        "respuesta": {
            "estado": 200,
            "tipo_contenido": "application/json; charset=utf-8",
            "cors": null,
            "texto": format!("\u{FEFF}{cuerpo}")
        },
        "normalizar": [{ "ruta": "$.data[*].generado", "motivo": "valor al azar del PHP" }]
    });
    let salida = normalizar(&entrada);
    let respuesta = &salida["respuesta"];
    assert_eq!(respuesta["estado"], 200);
    assert_eq!(respuesta["cuerpo_texto"], serde_json::Value::Null);
    let cuerpo = &respuesta["cuerpo"];
    assert_eq!(cuerpo["token"], "<token>");
    assert_eq!(cuerpo["user"]["nota"], "Bearer <token>");
    assert_eq!(cuerpo["expires_at"], "<hora-php>");
    assert_eq!(cuerpo["data"][0]["generado"], "<normalizado>");
    assert_eq!(cuerpo["data"][1]["generado"], "<normalizado>");
    // Lo que sale de MariaDB no se toca (R19: su reloj está fijo).
    assert_eq!(cuerpo["creado"], "2026-12-11 12:00:00");
    assert_eq!(cuerpo["data"][1]["id"], 2);
    assert!(!salida.to_string().contains(&jwt), "quedó el JWT: {salida}");
    let notas: Vec<(String, String)> = salida["normalizado"]
        .as_array()
        .unwrap()
        .iter()
        .map(|n| {
            (
                n["ruta"].as_str().unwrap().to_owned(),
                n["regla"].as_str().unwrap().to_owned(),
            )
        })
        .collect();
    for esperada in [
        ("$", "bom"),
        ("$.token", "token"),
        ("$.user.nota", "token"),
        ("$.expires_at", "hora-php"),
        ("$.data[0].generado", "declarada"),
        ("$.data[1].generado", "declarada"),
    ] {
        assert!(
            notas
                .iter()
                .any(|(r, g)| r == esperada.0 && g == esperada.1),
            "falta {esperada:?} en {notas:?}"
        );
    }
    assert_eq!(notas.len(), 6, "{notas:?}");
}

#[test]
fn r19_una_respuesta_que_no_es_json_queda_como_texto_sin_tokens() {
    let jwt = ["eyJ0eXAiOiJKV1QifQ", "eyJzdWIiOjJ9", "b3RyYS1maXJtYQ"].join(".");
    let entrada = serde_json::json!({
        "respuesta": {
            "estado": 200,
            "tipo_contenido": "text/html; charset=UTF-8",
            "cors": "*",
            "texto": format!("<p>sesión {jwt}</p>")
        }
    });
    let salida = normalizar(&entrada);
    assert_eq!(salida["respuesta"]["cuerpo"], serde_json::Value::Null);
    assert_eq!(salida["respuesta"]["cuerpo_texto"], "<p>sesión <token></p>");
    assert_eq!(salida["respuesta"]["cors"], "*");
    assert_eq!(
        salida["normalizado"],
        serde_json::json!([{ "ruta": "$", "regla": "token" }])
    );
}

// ── R15: MariaDB propio, apps de legacy sin cambios y reloj en la fecha ancla

fn compose_fixtures() -> String {
    std::fs::read_to_string(raiz().join("compose.fixtures.yml")).unwrap()
}

/// El bloque de un servicio de compose.fixtures.yml (hasta el siguiente).
fn servicio(texto: &str, nombre: &str) -> String {
    let cabecera = format!("  {nombre}:");
    let mut lineas = texto.lines().skip_while(|l| *l != cabecera);
    let primera = lineas
        .next()
        .unwrap_or_else(|| panic!("compose.fixtures.yml no tiene el servicio {nombre}"));
    let cuerpo = lineas.take_while(|l| l.is_empty() || l.starts_with("   "));
    std::iter::once(primera)
        .chain(cuerpo)
        .collect::<Vec<_>>()
        .join("\n")
}

#[test]
fn r15_compose_fixtures_tiene_su_mariadb_y_las_apps_de_legacy_sin_cambios() {
    let texto = compose_fixtures();
    assert!(
        texto.contains("\nname: tracker-fixtures\n"),
        "proyecto propio"
    );
    let db = servicio(&texto, "legacy-db-fixtures");
    // migracion-esquema-produccion (R15): la versión de producción, 12.3.4.
    assert!(db.contains("image: mariadb:12.3.4"), "{db}");
    assert!(
        db.contains("--init-connect=SET timestamp = 1797012000"),
        "{db}"
    );
    assert!(db.contains("tmpfs:"), "{db}");
    assert!(
        !db.contains("ports:"),
        "la base de fotografías no publica puertos: {db}"
    );
    for (nombre, contexto, puerto) in [
        ("bitacora-fixtures", "legacy/bitacora", "127.0.0.1:8083:80"),
        (
            "planificador-fixtures",
            "legacy/planificador",
            "127.0.0.1:8084:80",
        ),
    ] {
        let app = servicio(&texto, nombre);
        assert!(
            app.contains(&format!("context: {contexto}"))
                || app.contains(&format!("build: {contexto}")),
            "{nombre} se construye desde {contexto}: {app}"
        );
        assert!(app.contains(puerto), "{nombre} en {puerto}: {app}");
    }
    assert!(texto.contains("ENVIRONMENT: production"));
    assert!(texto.contains("DB_HOST: legacy-db-fixtures"));
    assert!(texto.contains("DB_NAME: bitacora_fixtures"));
    // Lo que se monta en la base: los cuatro archivos del escenario, en solo lectura.
    for archivo in [
        "legacy/bitacora/docker/db/01_schema.sql",
        "legacy/bitacora/docker/db/02_seed.sql",
        "api/tests/fixtures/importador/planificador.sql",
        "api/tests/fixtures/paridad/escenario.sql",
    ] {
        assert!(db.contains(archivo), "falta montar {archivo}: {db}");
        assert!(raiz().join(archivo).is_file(), "falta {archivo}");
    }
}

/// Corre un módulo ES con las funciones exportadas de grabar-fixtures.mjs.
fn con_el_script(codigo: &str) -> Output {
    let modulo = raiz().join("scripts/grabar-fixtures.mjs");
    let programa = format!(
        "const g = await import({:?});\ntry {{\n{codigo}\n}} finally {{ g.apagar(); }}",
        format!("file://{}", modulo.display())
    );
    Command::new("node")
        .args(["--input-type=module", "-e", &programa])
        .current_dir(raiz())
        .output()
        .unwrap()
}

#[test]
#[ignore = "graba contra compose.fixtures.yml"]
fn r15_el_php_ve_la_fecha_ancla_sobre_el_escenario_recien_creado() {
    let _turno = turno();
    let salida = con_el_script(
        "g.levantar();\n\
         g.restaurar();\n\
         process.stdout.write(g.sqlComoPhp(\
           \"SELECT NOW(), CURDATE(), CURRENT_TIMESTAMP, \
             (SELECT COUNT(*) FROM usuarios), (SELECT COUNT(*) FROM viajes);\"));\n\
         for (const puerto of [8083, 8084]) {\n\
           const r = await fetch(`http://127.0.0.1:${puerto}/`);\n\
           process.stdout.write(`\\n${puerto} ${r.status}`);\n\
         }",
    );
    let texto = String::from_utf8_lossy(&salida.stdout);
    assert!(
        salida.status.success(),
        "falló: {texto}\n{}",
        String::from_utf8_lossy(&salida.stderr)
    );
    let mut lineas = texto.lines();
    assert_eq!(
        lineas.next().unwrap_or(""),
        "2026-12-11 12:00:00\t2026-12-11\t2026-12-11 12:00:00\t7\t11",
        "NOW(), CURDATE() y CURRENT_TIMESTAMP de la cuenta bitacora, y filas del escenario"
    );
    let apps: Vec<&str> = lineas.filter(|l| !l.is_empty()).collect();
    assert_eq!(
        apps,
        vec!["8083 200", "8084 200"],
        "las dos apps responden su página"
    );
}

// ── R20, R23 y R25: grabaciones de punta a punta ────────────────────────

/// Las pruebas que levantan compose.fixtures.yml comparten el proyecto
/// `tracker-fixtures`: corren de una en una.
static DOCKER: std::sync::Mutex<()> = std::sync::Mutex::new(());

fn turno() -> std::sync::MutexGuard<'static, ()> {
    DOCKER
        .lock()
        .unwrap_or_else(std::sync::PoisonError::into_inner)
}

/// Corre el script de verdad (con el `docker` del sistema).
fn grabar(argumentos: &[&str]) -> Output {
    Command::new("bash")
        .arg(script())
        .args(argumentos)
        .current_dir(raiz())
        .output()
        .expect("no se pudo ejecutar bash")
}

const PLANIFICACIONES: &str = "GET bitacora:src/notificaciones/planificaciones.php";

fn casos_de_planificaciones(tipo: &str) -> String {
    format!(
        r#"{{
          "usuarios": {{ "admin": {{ "correo": "admin@bitacora.local", "login": "bitacora" }} }},
          "endpoints": [
            {{ "id": "{PLANIFICACIONES}", "tipo": "{tipo}",
               "casos": [{{ "caso": "admin", "usuario": "admin" }}] }}
          ]
        }}"#
    )
}

#[test]
#[ignore = "graba contra compose.fixtures.yml"]
fn r20_una_lectura_que_cambia_la_base_falla_y_la_que_escribe_anota_sus_efectos() {
    let _turno = turno();
    let dir = Temporal::nueva("r20");
    let casos = dir.0.join("casos.json");
    let salida = dir.0.join("salida");
    let (casos_txt, salida_txt) = (casos.to_str().unwrap(), salida.to_str().unwrap());

    std::fs::write(&casos, casos_de_planificaciones("lectura")).unwrap();
    let r = grabar(&[
        "--solo",
        PLANIFICACIONES,
        "--casos",
        casos_txt,
        "--salida",
        salida_txt,
    ]);
    let error = texto(&r.stderr);
    assert_eq!(r.status.code(), Some(1), "{error}");
    assert!(
        error.contains("R20") && error.contains(PLANIFICACIONES),
        "{error}"
    );
    assert!(
        error.contains("notificaciones"),
        "nombra las tablas: {error}"
    );

    std::fs::write(&casos, casos_de_planificaciones("lectura-con-escritura")).unwrap();
    let r = grabar(&[
        "--solo",
        PLANIFICACIONES,
        "--casos",
        casos_txt,
        "--salida",
        salida_txt,
    ]);
    assert!(r.status.success(), "{}", texto(&r.stderr));
    let foto = salida.join("bitacora/src/notificaciones/planificaciones/GET/admin.json");
    let foto: serde_json::Value =
        serde_json::from_str(&std::fs::read_to_string(foto).unwrap()).unwrap();
    let efectos: Vec<&str> = foto["efectos"]
        .as_array()
        .unwrap()
        .iter()
        .filter_map(|v| v.as_str())
        .collect();
    assert!(efectos.contains(&"notificaciones"), "{efectos:?}");
}

/// sha256 de cada archivo bajo una carpeta, por ruta relativa.
fn huellas_de(dir: &std::path::Path) -> Vec<(String, Vec<u8>)> {
    let mut salida = Vec::new();
    let mut pendientes = vec![dir.to_owned()];
    while let Some(actual) = pendientes.pop() {
        for entrada in std::fs::read_dir(&actual).unwrap().flatten() {
            let ruta = entrada.path();
            if ruta.is_dir() {
                pendientes.push(ruta);
            } else {
                let relativa = ruta.strip_prefix(dir).unwrap().display().to_string();
                salida.push((relativa, std::fs::read(&ruta).unwrap()));
            }
        }
    }
    salida.sort();
    salida
}

#[test]
#[ignore = "graba contra compose.fixtures.yml"]
fn r23_verificar_regraba_aparte_y_sale_con_0_solo_si_todo_es_igual() {
    let _turno = turno();
    let paridad = raiz().join("api/tests/fixtures/paridad");
    let antes = huellas_de(&paridad);
    let r = grabar(&["--verificar"]);
    assert!(
        r.status.success(),
        "{}{}",
        texto(&r.stdout),
        texto(&r.stderr)
    );
    assert!(
        antes == huellas_de(&paridad),
        "--verificar tocó las fotografías versionadas"
    );

    // Una fotografía alterada hace salir con 1 y nombra el archivo y la ruta.
    let dir = Temporal::nueva("r23");
    let carpeta = "bitacora/health/GET";
    std::fs::create_dir_all(dir.0.join(carpeta)).unwrap();
    for entrada in std::fs::read_dir(paridad.join(carpeta)).unwrap().flatten() {
        std::fs::copy(
            entrada.path(),
            dir.0.join(carpeta).join(entrada.file_name()),
        )
        .unwrap();
    }
    let alterada = dir.0.join(carpeta).join("admin.json");
    let mut foto: serde_json::Value =
        serde_json::from_str(&std::fs::read_to_string(&alterada).unwrap()).unwrap();
    foto["respuesta"]["estado"] = serde_json::json!(599);
    std::fs::write(&alterada, foto.to_string()).unwrap();
    let r = grabar(&[
        "--verificar",
        "--solo",
        "GET bitacora:health.php",
        "--salida",
        dir.0.to_str().unwrap(),
    ]);
    let error = texto(&r.stderr);
    assert_eq!(r.status.code(), Some(1), "{error}");
    assert!(error.contains("bitacora/health/GET/admin.json"), "{error}");
    assert!(error.contains("$.respuesta.estado"), "{error}");
}

#[test]
#[ignore = "graba contra compose.fixtures.yml"]
fn r25_los_archivos_que_no_son_endpoint_responden_lo_que_dice_su_clase() {
    let _turno = turno();
    let dir = Temporal::nueva("r25");
    let casos_versionados: serde_json::Value = serde_json::from_str(
        &std::fs::read_to_string(raiz().join("api/tests/fixtures/paridad/casos.json")).unwrap(),
    )
    .unwrap();
    let mut casos = serde_json::json!({
        "usuarios": casos_versionados["usuarios"].clone(),
        "endpoints": [],
        "no_endpoints": casos_versionados["no_endpoints"].clone(),
    });
    let ruta = dir.0.join("casos.json");
    std::fs::write(&ruta, casos.to_string()).unwrap();
    let salida = dir.0.join("salida");
    let args = |s: &std::path::Path| {
        vec![
            "--casos".to_owned(),
            ruta.display().to_string(),
            "--salida".to_owned(),
            s.display().to_string(),
        ]
    };
    let r = grabar(&args(&salida).iter().map(String::as_str).collect::<Vec<_>>());
    assert!(r.status.success(), "{}", texto(&r.stderr));
    let registro: serde_json::Value =
        serde_json::from_str(&std::fs::read_to_string(salida.join("no-endpoints.json")).unwrap())
            .unwrap();
    assert_eq!(
        registro["archivos"].as_array().unwrap().len(),
        casos["no_endpoints"].as_array().unwrap().len()
    );

    // health.php responde 200: declarado como consola, la grabación falla.
    casos["no_endpoints"]
        .as_array_mut()
        .unwrap()
        .push(serde_json::json!({ "archivo": "bitacora/health.php", "clase": "consola" }));
    std::fs::write(&ruta, casos.to_string()).unwrap();
    let r = grabar(
        &args(&dir.0.join("otra"))
            .iter()
            .map(String::as_str)
            .collect::<Vec<_>>(),
    );
    let error = texto(&r.stderr);
    assert_eq!(r.status.code(), Some(1), "{error}");
    assert!(
        error.contains("bitacora/health.php: es consola y respondió 200"),
        "{error}"
    );
}
