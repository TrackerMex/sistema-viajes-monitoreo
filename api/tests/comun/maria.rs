//! Una base MariaDB por prueba para el importador
//! (specs/migracion-importador/design.md, «Pruebas»).
//!
//! Con `LEGACY_ADMIN_DATABASE_URL` (la cuenta root de `legacy-db`) crea la
//! base `imp_<sufijo>`, le carga los archivos pedidos y crea un usuario con
//! solo `SELECT` sobre ella: el importador se conecta con ese usuario (R4).
//! Al soltarse, borra la base y el usuario, también si la prueba falla.

use std::collections::BTreeMap;
use std::str::FromStr;
use std::sync::atomic::{AtomicU32, Ordering};
use std::time::{SystemTime, UNIX_EPOCH};

use sqlx::mysql::MySqlConnectOptions;
use sqlx::{AssertSqlSafe, ConnectOptions, Connection, MySqlConnection};

use super::variable;

/// Esquema de la rama legacy (28 tablas).
pub const ESQUEMA: &str = include_str!("../../../legacy/bitacora/docker/db/01_schema.sql");
/// Seed de desarrollo (2 clientes, 3 usuarios, 4 viajes, 11 tramos…).
pub const SEED: &str = include_str!("../../../legacy/bitacora/docker/db/02_seed.sql");
/// La tabla `operadores` y las 11 columnas del Planificador.
pub const PLANIFICADOR: &str = include_str!("../fixtures/importador/planificador.sql");

/// La estructura de producción, sin filas (migracion-esquema-produccion, R2):
/// la genera `scripts/estructura-produccion` a partir del volcado.
pub const PRODUCCION: &str = include_str!("../../../db/dev/produccion/estructura.sql");
/// Datos inventados con la forma de producción, para cargar sobre
/// [`PRODUCCION`] (migracion-esquema-produccion, R13).
pub const PRODUCCION_SINTETICA: &str =
    include_str!("../fixtures/importador/produccion_sintetica.sql");

/// El escenario de las fotografías de paridad (migracion-inventario-legacy).
pub const ESCENARIO: &str = include_str!("../fixtures/paridad/escenario.sql");
/// La fecha ancla del escenario: 2026-12-11 12:00:00 -06:00, en segundos Unix.
pub const FECHA_ANCLA: i64 = 1_797_012_000;

/// Lo que se carga en la base nueva, en este orden.
pub const CON_SEED: &[&str] = &[ESQUEMA, SEED, PLANIFICADOR];
/// La base de las fotografías: se carga con [`BaseMaria::en_fecha_ancla`].
pub const CON_ESCENARIO: &[&str] = &[ESQUEMA, SEED, PLANIFICADOR, ESCENARIO];
pub const SEED_SIN_PLANIFICADOR: &[&str] = &[ESQUEMA, SEED];
pub const SOLO_ESQUEMA: &[&str] = &[ESQUEMA, PLANIFICADOR];

static CONTADOR: AtomicU32 = AtomicU32::new(0);

pub struct BaseMaria {
    pub nombre: String,
    pub usuario: String,
    clave: String,
    admin: MySqlConnectOptions,
}

fn opciones_admin() -> MySqlConnectOptions {
    MySqlConnectOptions::from_str(&variable("LEGACY_ADMIN_DATABASE_URL"))
        .expect("LEGACY_ADMIN_DATABASE_URL no es una URL de MariaDB")
        .disable_statement_logging()
}

/// URL con usuario y contraseña, armada por partes (no deja en el código una
/// URL con contraseña que gitleaks tome por secreto).
pub fn url(
    esquema: &str,
    usuario: &str,
    clave: &str,
    servidor: &str,
    puerto: u16,
    base: &str,
) -> String {
    format!("{esquema}://{usuario}:{clave}@{servidor}:{puerto}/{base}")
}

impl BaseMaria {
    /// Crea la base y le carga `archivos` con la cuenta root.
    pub async fn nueva(archivos: &[&str]) -> Self {
        Self::crear(archivos, "").await
    }

    /// Como [`BaseMaria::nueva`], pero con el reloj de la sesión que carga
    /// fijo en la fecha ancla y en `-06:00`, como `scripts/grabar-fixtures`.
    pub async fn en_fecha_ancla(archivos: &[&str]) -> Self {
        let previo = format!("SET time_zone = '-06:00'; SET timestamp = {FECHA_ANCLA};");
        Self::crear(archivos, &previo).await
    }

    async fn crear(archivos: &[&str], previo: &str) -> Self {
        let n = CONTADOR.fetch_add(1, Ordering::Relaxed);
        let nanos = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap()
            .subsec_nanos();
        let sufijo = format!("{}_{n}_{nanos}", std::process::id());
        let nombre = format!("imp_{sufijo}");
        let usuario = format!("imp_{sufijo}");
        let clave = format!("lector{nanos}");
        let admin = opciones_admin();

        let mut conn = admin
            .clone()
            .connect()
            .await
            .expect("legacy-db de compose.dev.yml (puerto 3307) no responde a root");
        sqlx::raw_sql(AssertSqlSafe(format!(
            "CREATE DATABASE `{nombre}` CHARACTER SET utf8mb4 COLLATE utf8mb4_unicode_ci; \
             CREATE USER '{usuario}'@'%' IDENTIFIED BY '{clave}'; \
             GRANT SELECT ON `{nombre}`.* TO '{usuario}'@'%';"
        )))
        .execute(&mut conn)
        .await
        .expect("no se pudo crear la base de prueba");
        let _ = conn.close().await;

        let base = Self {
            nombre,
            usuario,
            clave,
            admin,
        };
        let mut conn = base.admin().await;
        if !previo.is_empty() {
            sqlx::raw_sql(AssertSqlSafe(previo.to_owned()))
                .execute(&mut conn)
                .await
                .expect("no se pudo fijar el reloj de la sesión");
        }
        for archivo in archivos {
            sqlx::raw_sql(AssertSqlSafe(*archivo))
                .execute(&mut conn)
                .await
                .expect("no se pudo cargar un archivo SQL en la base de prueba");
        }
        base
    }

    /// Conexión root a esta base.
    pub async fn admin(&self) -> MySqlConnection {
        self.admin
            .clone()
            .database(&self.nombre)
            .connect()
            .await
            .expect("no se pudo conectar como root a la base de prueba")
    }

    /// Ejecuta SQL como root en esta base, sin modo estricto ni revisión de
    /// claves foráneas: así se dejan datos que MariaDB acepta sin quejarse en
    /// producción (fechas cero, ENUM vacío, huérfanas).
    pub async fn ejecutar(&self, sql: &str) {
        let mut conn = self.admin().await;
        sqlx::raw_sql(AssertSqlSafe(format!(
            "SET SESSION sql_mode = ''; SET FOREIGN_KEY_CHECKS = 0; {sql}"
        )))
        .execute(&mut conn)
        .await
        .unwrap_or_else(|e| panic!("falló el SQL de la prueba: {e}\n{sql}"));
    }

    /// Opciones del usuario con solo `SELECT` (el que usa el importador).
    pub fn lector(&self) -> MySqlConnectOptions {
        self.admin
            .clone()
            .username(&self.usuario)
            .password(&self.clave)
            .database(&self.nombre)
    }

    /// `LEGACY_DATABASE_URL` del usuario con solo `SELECT`.
    pub fn url_lector(&self) -> String {
        url(
            "mysql",
            &self.usuario,
            &self.clave,
            self.admin.get_host(),
            self.admin.get_port(),
            &self.nombre,
        )
    }

    /// `CHECKSUM TABLE` de cada tabla de la base.
    pub async fn checksums(&self) -> BTreeMap<String, Option<i64>> {
        let mut conn = self.admin().await;
        let tablas: Vec<String> = sqlx::query_scalar(
            "SELECT CAST(table_name AS CHAR) FROM information_schema.tables \
             WHERE table_schema = DATABASE() AND table_type = 'BASE TABLE'",
        )
        .fetch_all(&mut conn)
        .await
        .unwrap();
        let mut sumas = BTreeMap::new();
        for tabla in tablas {
            let (nombre, suma): (String, Option<i64>) =
                sqlx::query_as(AssertSqlSafe(format!("CHECKSUM TABLE `{tabla}`")))
                    .fetch_one(&mut conn)
                    .await
                    .unwrap();
            sumas.insert(nombre, suma);
        }
        sumas
    }

    /// Un número de una consulta (`COUNT(*)`, etc.) como root.
    pub async fn numero(&self, sql: &str) -> i64 {
        let mut conn = self.admin().await;
        sqlx::query_scalar::<_, i64>(AssertSqlSafe(sql.to_owned()))
            .fetch_one(&mut conn)
            .await
            .unwrap_or_else(|e| panic!("falló la consulta de la prueba: {e}\n{sql}"))
    }
}

impl Drop for BaseMaria {
    fn drop(&mut self) {
        let admin = self.admin.clone();
        let sql = format!(
            "DROP DATABASE IF EXISTS `{}`; DROP USER IF EXISTS '{}'@'%';",
            self.nombre, self.usuario
        );
        // Drop no puede esperar un future: un hilo con su propio runtime.
        let hilo = std::thread::spawn(move || {
            let Ok(runtime) = tokio::runtime::Builder::new_current_thread()
                .enable_all()
                .build()
            else {
                return;
            };
            runtime.block_on(async move {
                if let Ok(mut conn) = admin.connect().await {
                    let _ = sqlx::raw_sql(AssertSqlSafe(sql)).execute(&mut conn).await;
                    let _ = conn.close().await;
                }
            });
        });
        let _ = hilo.join();
    }
}
