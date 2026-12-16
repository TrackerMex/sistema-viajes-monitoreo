//! INFRASTRUCTURE: importador de la MariaDB legacy a PostgreSQL
//! (`migracion-importador`; se elimina en `migracion-limpieza`).
//!
//! `tracker-api importar <completo|incremental> [--reporte <ruta>]` hace una
//! corrida:
//!
//! 1. Toma el bloqueo de la base PostgreSQL (R24) y abre una transacción.
//! 2. Abre un snapshot de solo lectura en MariaDB (R4) y compara los dos
//!    esquemas antes de leer filas (R5–R7).
//! 3. Lee las filas por páginas de clave primaria, las convierte (R8, R9,
//!    R12, R14) y las deja en tablas de paso temporales; busca huérfanas y
//!    duplicados (R13). Si hay algún caso que pide una decisión, código 2.
//! 4. Escribe: `TRUNCATE` y copia (completo, R19) o upsert y borrado de las
//!    tablas de recarga (incremental, R20), y ajusta identidades (R10).
//! 5. Compara conteo y huella de cada tabla (R16); en incremental recarga la
//!    que no cuadre (R21). Si algo no cuadra, revierte todo (R18).
//! 6. Registra la corrida (R22) y confirma.
//!
//! Códigos de salida: ver [`Codigo`] y specs/migracion-importador/requirements.md.

pub mod catalogo;
pub mod conversion;
pub mod destino;
pub mod origen;
pub mod plan;
pub mod reporte;
pub mod verificacion;

use std::collections::{BTreeMap, BTreeSet, HashMap, HashSet};
use std::path::PathBuf;

use serde::Serialize;
use sqlx::mysql::{MySqlConnectOptions, MySqlRow};
use sqlx::postgres::PgConnectOptions;
use sqlx::{AssertSqlSafe, Connection, MySqlConnection, PgConnection, Row};

use catalogo::Estrategia;
use conversion::{Regla, Salida, TipoDestino};
use destino::{AlBorrar, ForaneaPg};
use plan::{ColumnaPlan, Plan, TablaPlan};
pub use reporte::Reporte;
use reporte::{Clave, Correccion, Observacion, Problema, TipoProblema};

/// Clave de `pg_try_advisory_xact_lock` que impide dos corridas a la vez
/// contra la misma base PostgreSQL (R24): «tracker1» en ASCII.
pub const CLAVE_BLOQUEO: i64 = 0x7472_6163_6b65_7231;

/// Margen de la ventana del modo incremental (R20): cubre las transacciones
/// del PHP que empezaron antes del snapshot y se confirmaron después. Si
/// hiciera falta cambiarlo, se decide en `migracion-convivencia-lectura`.
pub const MARGEN_VENTANA_MINUTOS: i32 = 10;

/// Filas por página al leer el origen y por lote al escribir el paso.
pub const TAMANO_LOTE: usize = 5_000;

pub const USO: &str = "tracker-api importar <completo|incremental> [--reporte <ruta>]";

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum Modo {
    Completo,
    Incremental,
}

impl Modo {
    pub fn nombre(self) -> &'static str {
        match self {
            Self::Completo => "completo",
            Self::Incremental => "incremental",
        }
    }
}

/// Códigos de salida de una corrida.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Codigo {
    /// 0: confirmada; PostgreSQL quedó igual al snapshot del origen.
    Confirmada,
    /// 1: configuración, uso, conexión u otro error; nada se confirmó.
    Error,
    /// 2: esquema o datos que piden una decisión (R5–R7, R12, R13).
    RequiereDecision,
    /// 3: conteos o huellas que no cuadraron (R18).
    NoCuadra,
    /// 4: ya había otra corrida en curso (R24).
    EnCurso,
    /// 5: el corte ya activó las escrituras nativas.
    DespuesDelCorte,
}

impl Codigo {
    pub fn numero(self) -> u8 {
        match self {
            Self::Confirmada => 0,
            Self::Error => 1,
            Self::RequiereDecision => 2,
            Self::NoCuadra => 3,
            Self::EnCurso => 4,
            Self::DespuesDelCorte => 5,
        }
    }

    pub fn desde_numero(numero: u8) -> Self {
        match numero {
            0 => Self::Confirmada,
            2 => Self::RequiereDecision,
            3 => Self::NoCuadra,
            4 => Self::EnCurso,
            5 => Self::DespuesDelCorte,
            _ => Self::Error,
        }
    }
}

/// Lo que pide la línea de comandos.
#[derive(Debug, PartialEq, Eq)]
pub struct Orden {
    pub modo: Modo,
    pub reporte: Option<PathBuf>,
}

/// Lee los argumentos que siguen a `importar` (R2). El error explica qué
/// falta; quien llama muestra además [`USO`].
pub fn leer_argumentos(argumentos: &[String]) -> Result<Orden, String> {
    let mut modo = None;
    let mut reporte = None;
    let mut resto = argumentos.iter();
    while let Some(argumento) = resto.next() {
        match argumento.as_str() {
            "completo" | "incremental" if modo.is_some() => {
                return Err("el modo va una sola vez".to_owned());
            }
            "completo" => modo = Some(Modo::Completo),
            "incremental" => modo = Some(Modo::Incremental),
            "--reporte" if reporte.is_some() => {
                return Err("--reporte va una sola vez".to_owned());
            }
            "--reporte" => match resto.next() {
                Some(ruta) if !ruta.trim().is_empty() && !ruta.starts_with("--") => {
                    let ruta = PathBuf::from(ruta);
                    let carpeta = ruta.parent().filter(|p| !p.as_os_str().is_empty());
                    if carpeta.is_some_and(|c| !c.is_dir()) {
                        return Err(format!(
                            "la carpeta del reporte no existe: {}",
                            carpeta.map(|c| c.display().to_string()).unwrap_or_default()
                        ));
                    }
                    reporte = Some(ruta);
                }
                _ => return Err("--reporte necesita una ruta".to_owned()),
            },
            otro => return Err(format!("argumento no válido: «{otro}»")),
        }
    }
    let modo = modo.ok_or_else(|| "falta el modo: completo o incremental".to_owned())?;
    Ok(Orden { modo, reporte })
}

/// Todo lo que necesita una corrida.
pub struct Opciones {
    pub modo: Modo,
    pub destino: PgConnectOptions,
    pub origen: MySqlConnectOptions,
    /// Contraseñas que nunca deben salir en un mensaje (R3).
    pub secretos: Vec<String>,
}

/// Hace una corrida y devuelve su reporte; el código de salida va en
/// `reporte.codigo_salida`. Nunca entra en pánico por un error de las bases.
pub async fn correr(opciones: &Opciones) -> Reporte {
    let mut fase = match crate::db::comando::tomar_para_comando(&opciones.destino).await {
        Ok(fase) => fase,
        Err(salida) => {
            let mut reporte = Reporte::nuevo(opciones.modo);
            reporte.terminar(Codigo::desde_numero(salida.codigo()), salida.to_string());
            return reporte;
        }
    };
    let reporte = correr_en_sesion(opciones, &mut fase).await;
    let _ = fase.conexion.close().await;
    reporte
}

/// La protección del corte y las escrituras comparten la misma conexión.
/// Si se pierde la sesión, PostgreSQL revierte la transacción en curso.
pub(crate) async fn correr_en_sesion(
    opciones: &Opciones,
    fase: &mut crate::db::comando::GuardaComando,
) -> Reporte {
    let mut reporte = Reporte::nuevo(opciones.modo);
    let pg = &mut fase.conexion;
    if let Err(fallo) = ejecutar(opciones, pg, &mut reporte).await {
        reporte.terminar(fallo.codigo, fallo.mensaje);
        // R22: la corrida fallida se registra después de revertir (la
        // transacción ya se soltó), si PostgreSQL responde. Con otra corrida
        // en curso no se toca nada (R24).
        if fallo.codigo != Codigo::EnCurso
            && let Err(error) = destino::registrar_corrida(pg, &reporte).await
        {
            tracing::warn!(
                error = %describir(&error, &opciones.secretos),
                "no se pudo registrar la corrida fallida en importador_corridas"
            );
        }
    }
    reporte
}

/// Qué base falló (R3).
#[derive(Clone, Copy, Debug)]
enum Base {
    Origen,
    Destino,
}

impl Base {
    fn nombre(self) -> &'static str {
        match self {
            Self::Origen => "la MariaDB de origen",
            Self::Destino => "el PostgreSQL de destino",
        }
    }
}

#[derive(Debug)]
struct Fallo {
    codigo: Codigo,
    mensaje: String,
}

impl Fallo {
    fn nuevo(codigo: Codigo, mensaje: impl Into<String>) -> Self {
        Self {
            codigo,
            mensaje: mensaje.into(),
        }
    }
}

/// Describe un error de SQLx sin secretos ni valores de columnas (R3, R15):
/// de un error de la base solo se dan su SQLSTATE y su restricción, salvo en
/// las clases de conexión, autorización y permisos, cuyos mensajes no llevan
/// datos de filas y sirven para diagnosticar.
fn describir(error: &sqlx::Error, secretos: &[String]) -> String {
    let texto = match error {
        sqlx::Error::Database(base) => {
            let codigo = base.code().map(|c| c.into_owned()).unwrap_or_default();
            let mut texto = format!("la base respondió con un error (SQLSTATE {codigo}");
            if let Some(restriccion) = base.constraint() {
                texto.push_str(&format!(", restricción {restriccion}"));
            }
            texto.push(')');
            if ["08", "28", "3D", "42"]
                .iter()
                .any(|clase| codigo.starts_with(clase))
            {
                texto.push_str(&format!(": {}", base.message()));
            }
            texto
        }
        otro => otro.to_string(),
    };
    secretos
        .iter()
        .filter(|s| !s.is_empty())
        .fold(texto, |texto, secreto| {
            texto.replace(secreto.as_str(), "****")
        })
}

fn fallo_de(base: Base, error: &sqlx::Error, secretos: &[String]) -> Fallo {
    let detalle = describir(error, secretos);
    tracing::error!(base = base.nombre(), error = %detalle, "falló el importador");
    Fallo::nuevo(
        Codigo::Error,
        format!("error en {}: {detalle}", base.nombre()),
    )
}

/// `?` con la base que falló.
trait EnBase<T> {
    fn en(self, base: Base, secretos: &[String]) -> Result<T, Fallo>;
}

impl<T> EnBase<T> for Result<T, sqlx::Error> {
    fn en(self, base: Base, secretos: &[String]) -> Result<T, Fallo> {
        self.map_err(|error| fallo_de(base, &error, secretos))
    }
}

/// Huérfanas de FK `SET NULL` por (tabla, columna): sus claves primarias.
type Nulos = HashMap<(String, String), HashSet<Vec<String>>>;

/// Claves primarias de las filas del origen que no se copian, por tabla
/// (R10 de migracion-esquema-produccion). Ordenadas: el SQL que las lista
/// sale siempre igual.
pub type Omitidas = HashMap<String, BTreeSet<Vec<String>>>;

/// Lo que se decidió sobre las huérfanas del snapshot y lo que cuelga de ellas.
#[derive(Default)]
struct Huerfanas {
    /// Columnas que llegan en NULL (R14 d).
    nulos: Nulos,
    /// Filas que no se copian (R10).
    omitidas: Omitidas,
}

/// Cuántas claves omitidas lleva cada consulta de dependientes.
const CLAVES_POR_CONSULTA: usize = 1_000;

async fn ejecutar(op: &Opciones, pg: &mut PgConnection, rep: &mut Reporte) -> Result<(), Fallo> {
    let s = op.secretos.as_slice();
    let mut tx = pg.begin().await.en(Base::Destino, s)?;
    if !destino::tomar_bloqueo(&mut tx).await.en(Base::Destino, s)? {
        return Err(Fallo::nuevo(
            Codigo::EnCurso,
            "ya hay otra corrida del importador en curso contra esta base PostgreSQL: no se tocó nada",
        ));
    }
    destino::marcar_importando(&mut tx)
        .await
        .en(Base::Destino, s)?;

    let mut maria = MySqlConnection::connect_with(&op.origen)
        .await
        .en(Base::Origen, s)?;
    let marca = origen::abrir_snapshot(&mut maria)
        .await
        .en(Base::Origen, s)?;
    rep.marca_origen = Some(format!(
        "{}{}",
        marca.replacen(' ', "T", 1),
        conversion::DESFASE_ORIGEN
    ));

    let esquema_origen = origen::leer_esquema(&mut maria).await.en(Base::Origen, s)?;
    let esquema_pg = destino::leer_esquema(&mut tx, &catalogo::TABLAS)
        .await
        .en(Base::Destino, s)?;
    let plan = plan::armar(&esquema_origen, &esquema_pg, op.modo, rep);
    if rep.esquema.iter().any(|a| a.bloquea) {
        return Err(Fallo::nuevo(
            Codigo::RequiereDecision,
            "el esquema del origen no se puede importar sin una decisión (ver «esquema»): no se escribió nada",
        ));
    }

    let ventana = match op.modo {
        Modo::Completo => None,
        Modo::Incremental => destino::ventana(&mut tx).await.en(Base::Destino, s)?,
    };
    let huerfanas = buscar_huerfanas(&mut maria, &plan, rep, s).await?;
    for tabla in &plan.tablas {
        let ventana_tabla = match tabla.estrategia {
            Estrategia::PorUpdatedAt => ventana.as_deref(),
            Estrategia::Recarga => None,
        };
        cargar_paso(
            &mut maria,
            &mut tx,
            tabla,
            ventana_tabla,
            &huerfanas,
            rep,
            s,
        )
        .await?;
        buscar_duplicados(&mut tx, tabla, ventana_tabla.is_some(), rep, s).await?;
    }
    exigir_sin_problemas(rep)?;

    match op.modo {
        Modo::Completo => escribir_completo(&mut tx, &plan, rep, s).await?,
        Modo::Incremental => escribir_incremental(&mut tx, &plan, rep, s).await?,
    }
    let omitidas = &huerfanas.omitidas;
    let mut no_cuadran = verificar(&mut maria, &mut tx, &plan, omitidas, rep, s).await?;

    // R21: en incremental, una tabla por updated_at que no cuadra se recarga
    // completa en la misma transacción y se vuelve a verificar todo. Así sale
    // también de PostgreSQL una fila que ya estaba y ahora se omite (R10).
    if op.modo == Modo::Incremental {
        let a_recargar: Vec<&TablaPlan> = no_cuadran
            .iter()
            .filter_map(|nombre| plan.tabla(nombre))
            .filter(|t| t.estrategia == Estrategia::PorUpdatedAt)
            .collect();
        if !a_recargar.is_empty() {
            for tabla in a_recargar {
                recargar(&mut maria, &mut tx, tabla, &huerfanas, rep, s).await?;
            }
            exigir_sin_problemas(rep)?;
            no_cuadran = verificar(&mut maria, &mut tx, &plan, omitidas, rep, s).await?;
        }
    }
    if !no_cuadran.is_empty() {
        return Err(Fallo::nuevo(
            Codigo::NoCuadra,
            format!(
                "no cuadraron el conteo o la huella de: {}. Se revirtió todo",
                no_cuadran.join(", ")
            ),
        ));
    }

    // R10 al final, ya verificado: el ajuste va dentro de la transacción y se
    // revierte con ella si algo falla de aquí al COMMIT (R3, R18).
    ajustar_identidades(&mut tx, &plan, s).await?;
    rep.terminar(
        Codigo::Confirmada,
        "la corrida se confirmó: PostgreSQL quedó igual al snapshot del origen",
    );
    destino::registrar_corrida(&mut tx, rep)
        .await
        .en(Base::Destino, s)?;
    tx.commit().await.en(Base::Destino, s)?;
    let _ = maria.close().await;
    Ok(())
}

fn exigir_sin_problemas(rep: &Reporte) -> Result<(), Fallo> {
    if rep.problemas.is_empty() {
        return Ok(());
    }
    Err(Fallo::nuevo(
        Codigo::RequiereDecision,
        format!(
            "hay {} casos que no se pueden importar sin una decisión (ver «problemas»): no se escribió nada",
            rep.problemas.len()
        ),
    ))
}

fn clave(primaria: &[String], valores: &[String]) -> Clave {
    primaria
        .iter()
        .cloned()
        .zip(valores.iter().cloned())
        .collect()
}

/// La tabla hija de `foranea` si se lee del origen con las columnas de la
/// FK. Sin ellas, la FK queda en NULL: no hay huérfanas ni dependientes.
fn hija_con_foranea<'p>(plan: &'p Plan, foranea: &ForaneaPg) -> Option<&'p TablaPlan> {
    let hija = plan.tabla(&foranea.tabla)?;
    let copiadas = hija.nombres();
    (hija.en_origen
        && foranea
            .columnas
            .iter()
            .all(|c| copiadas.contains(&c.as_str())))
    .then_some(hija)
}

/// Anota la fila como omitida y la corrección que lo dice, si no lo estaba;
/// si es nueva, queda pendiente de buscarle dependientes.
fn omitir(
    huerfanas: &mut Huerfanas,
    pendientes: &mut Omitidas,
    rep: &mut Reporte,
    foranea: &ForaneaPg,
    hija: &TablaPlan,
    valores: Vec<String>,
) {
    let tabla = foranea.tabla.clone();
    if !huerfanas
        .omitidas
        .entry(tabla.clone())
        .or_default()
        .insert(valores.clone())
    {
        return;
    }
    rep.correcciones.push(Correccion {
        tabla: tabla.clone(),
        columna: foranea.columnas.join(","),
        clave: clave(&hija.primaria, &valores),
        regla: Regla::HuerfanaOmitida,
        foranea: Some(foranea.nombre.clone()),
    });
    pendientes.entry(tabla).or_default().insert(valores);
}

/// R13 y R14 d de migracion-importador, y R10 de
/// migracion-esquema-produccion: huérfanas de cada FK del catálogo, en el
/// snapshot.
/// - `SET NULL`: la columna llega en NULL (se corrige al leer la fila).
/// - `CASCADE`: la fila se omite, y con ella lo que depende de ella por otra
///   FK `CASCADE`, a cualquier profundidad; lo que depende por `SET NULL`
///   llega en NULL y lo que depende por `RESTRICT` es un problema
///   `depende_de_omitida`.
/// - `RESTRICT` o `NO ACTION`: un problema.
async fn buscar_huerfanas(
    maria: &mut MySqlConnection,
    plan: &Plan,
    rep: &mut Reporte,
    s: &[String],
) -> Result<Huerfanas, Fallo> {
    let mut huerfanas = Huerfanas::default();
    let mut pendientes = Omitidas::new();
    for foranea in &plan.foraneas {
        let Some(hija) = hija_con_foranea(plan, foranea) else {
            continue;
        };
        let referidas: Vec<&str> = foranea
            .columnas_referidas
            .iter()
            .map(String::as_str)
            .collect();
        let padre_en_origen = plan
            .tabla(&foranea.referida)
            .is_some_and(|p| p.en_origen && referidas.iter().all(|r| p.nombres().contains(r)));
        let columnas: Vec<&str> = foranea.columnas.iter().map(String::as_str).collect();
        let claves = origen::huerfanas(
            maria,
            &foranea.tabla,
            &hija.primaria(),
            &columnas,
            padre_en_origen.then_some((foranea.referida.as_str(), referidas.as_slice())),
        )
        .await
        .en(Base::Origen, s)?;
        for valores in claves {
            match foranea.al_borrar {
                AlBorrar::Nulo if foranea.columnas.len() == 1 => {
                    huerfanas
                        .nulos
                        .entry((foranea.tabla.clone(), foranea.columnas[0].clone()))
                        .or_default()
                        .insert(valores);
                }
                AlBorrar::Cascada => {
                    omitir(&mut huerfanas, &mut pendientes, rep, foranea, hija, valores);
                }
                _ => rep
                    .problemas
                    .push(problema_de_foranea(foranea, hija, &valores, "huerfana")),
            }
        }
    }

    // Cierre por dependencias: cada vuelta solo trae filas nuevas.
    let mut dependen: Vec<(&ForaneaPg, &TablaPlan, Vec<String>)> = Vec::new();
    while let Some(padre) = pendientes.keys().next().cloned() {
        let claves: Vec<Vec<String>> = pendientes
            .remove(&padre)
            .unwrap_or_default()
            .into_iter()
            .collect();
        let Some(tabla_padre) = plan.tabla(&padre) else {
            continue;
        };
        for foranea in plan.foraneas.iter().filter(|f| f.referida == padre) {
            let Some(hija) = hija_con_foranea(plan, foranea) else {
                continue;
            };
            let columnas: Vec<&str> = foranea.columnas.iter().map(String::as_str).collect();
            let referidas: Vec<&str> = foranea
                .columnas_referidas
                .iter()
                .map(String::as_str)
                .collect();
            for tanda in claves.chunks(CLAVES_POR_CONSULTA) {
                let filas = origen::dependientes(
                    maria,
                    &foranea.tabla,
                    &hija.primaria(),
                    &columnas,
                    &padre,
                    &referidas,
                    &tabla_padre.filtro_claves("p", tanda, false),
                )
                .await
                .en(Base::Origen, s)?;
                for valores in filas {
                    match foranea.al_borrar {
                        AlBorrar::Cascada => {
                            omitir(&mut huerfanas, &mut pendientes, rep, foranea, hija, valores);
                        }
                        AlBorrar::Nulo if foranea.columnas.len() == 1 => {
                            huerfanas
                                .nulos
                                .entry((foranea.tabla.clone(), foranea.columnas[0].clone()))
                                .or_default()
                                .insert(valores);
                        }
                        _ => dependen.push((foranea, hija, valores)),
                    }
                }
            }
        }
    }
    // Una fila que también se omite no impide nada: MariaDB la habría borrado.
    for (foranea, hija, valores) in dependen {
        let omitida = huerfanas
            .omitidas
            .get(&foranea.tabla)
            .is_some_and(|o| o.contains(&valores));
        if !omitida {
            rep.problemas.push(problema_de_foranea(
                foranea,
                hija,
                &valores,
                "depende_de_omitida",
            ));
        }
    }
    Ok(huerfanas)
}

/// Un problema de la fila `valores` de `hija` en `foranea`.
fn problema_de_foranea(
    foranea: &ForaneaPg,
    hija: &TablaPlan,
    valores: &[String],
    tipo: &'static str,
) -> Problema {
    Problema {
        tabla: foranea.tabla.clone(),
        columna: Some(foranea.columnas.join(",")),
        clave: Some(clave(&hija.primaria, valores)),
        tipo: TipoProblema::Huerfana {
            tipo,
            foranea: foranea.nombre.clone(),
        },
    }
}

/// R13: filas que chocan en la clave primaria o en una única de PostgreSQL
/// (con su collation y, si es parcial, solo las que cumplen su predicado). Con `solo_ventana`, la tabla de paso no tiene todo el
/// origen, y los choques con filas que ya están en PostgreSQL también
/// cuentan; no en la clave primaria, donde coincidir es actualizar.
async fn buscar_duplicados(
    tx: &mut PgConnection,
    tabla: &TablaPlan,
    solo_ventana: bool,
    rep: &mut Reporte,
    s: &[String],
) -> Result<(), Fallo> {
    if !tabla.en_origen {
        return Ok(());
    }
    let copiadas = tabla.nombres();
    let primaria = tabla.primaria();
    let mut claves = vec![(
        format!("{}_pkey", tabla.nombre),
        tabla.primaria.clone(),
        None,
        false,
    )];
    claves.extend(tabla.unicas.iter().map(|unica| {
        (
            unica.nombre.clone(),
            unica.columnas.clone(),
            unica.predicado.as_deref(),
            solo_ventana,
        )
    }));
    for (restriccion, columnas, predicado, con_destino) in claves {
        let columnas: Vec<&str> = columnas.iter().map(String::as_str).collect();
        if !columnas.iter().all(|c| copiadas.contains(c)) {
            continue;
        }
        let grupos = destino::duplicados(
            tx,
            &tabla.nombre,
            &columnas,
            &primaria,
            predicado,
            con_destino,
        )
        .await
        .en(Base::Destino, s)?;
        for grupo in grupos {
            rep.problemas.push(Problema {
                tabla: tabla.nombre.clone(),
                columna: Some(columnas.join(",")),
                clave: None,
                tipo: TipoProblema::Duplicada {
                    tipo: "duplicada",
                    restriccion: restriccion.clone(),
                    claves: grupo.iter().map(|v| clave(&tabla.primaria, v)).collect(),
                },
            });
        }
    }
    Ok(())
}

/// Valor de la clave primaria para el cursor de la página siguiente.
fn ligar_cursor<'q>(
    mut consulta: sqlx::query::Query<'q, sqlx::MySql, sqlx::mysql::MySqlArguments>,
    tabla: &TablaPlan,
    cursor: &[String],
) -> sqlx::query::Query<'q, sqlx::MySql, sqlx::mysql::MySqlArguments> {
    // (a > ?) OR (a = ? AND b > ?) OR …: cada nivel repite los anteriores.
    for nivel in 0..cursor.len() {
        for (i, valor) in cursor.iter().enumerate().take(nivel + 1) {
            let es_entero = tabla
                .columnas
                .iter()
                .find(|c| c.nombre == tabla.primaria[i])
                .is_some_and(|c| matches!(c.tipo, TipoDestino::Entero { .. }));
            consulta = match (es_entero, valor.parse::<i64>()) {
                (true, Ok(numero)) => consulta.bind(numero),
                _ => consulta.bind(valor.clone()),
            };
        }
    }
    consulta
}

/// Lee las filas de `tabla` del snapshot (todas, o las de la ventana), las
/// convierte y las deja en su tabla de paso. Los problemas y correcciones van
/// al reporte; una fila con problema no entra al paso, y una omitida (R10 de
/// migracion-esquema-produccion) ni se convierte.
async fn cargar_paso(
    maria: &mut MySqlConnection,
    tx: &mut PgConnection,
    tabla: &TablaPlan,
    ventana: Option<&str>,
    huerfanas: &Huerfanas,
    rep: &mut Reporte,
    s: &[String],
) -> Result<(), Fallo> {
    destino::preparar_paso(tx, &tabla.nombre)
        .await
        .en(Base::Destino, s)?;
    if !tabla.en_origen || tabla.columnas.is_empty() {
        return Ok(());
    }
    let nombres = tabla.nombres();
    let primaria = tabla.primaria();
    let posiciones_primaria = tabla.posiciones_primaria();
    let casts: Vec<(&str, &str)> = tabla
        .columnas
        .iter()
        .map(|c| (c.nombre.as_str(), c.formato.as_str()))
        .collect();
    let nulos_por_columna: Vec<Option<&HashSet<Vec<String>>>> = tabla
        .columnas
        .iter()
        .map(|c| {
            huerfanas
                .nulos
                .get(&(tabla.nombre.clone(), c.nombre.clone()))
        })
        .collect();
    let omitidas = huerfanas.omitidas.get(&tabla.nombre);
    // R12: el año de la marca fija el límite de arriba de una fecha plausible.
    let anio_marca: Option<i32> = rep
        .marca_origen
        .as_deref()
        .and_then(|m| m.get(..4))
        .and_then(|a| a.parse().ok());

    let mut cursor: Option<Vec<String>> = None;
    loop {
        let sql = origen::sql_pagina(
            &tabla.nombre,
            &nombres,
            &primaria,
            ventana.is_some(),
            cursor.is_some(),
            TAMANO_LOTE,
        );
        let mut consulta = sqlx::query(AssertSqlSafe(sql));
        if let Some(ventana) = ventana {
            consulta = consulta.bind(ventana.to_owned());
        }
        if let Some(cursor) = &cursor {
            consulta = ligar_cursor(consulta, tabla, cursor);
        }
        let filas: Vec<MySqlRow> = consulta.fetch_all(&mut *maria).await.en(Base::Origen, s)?;

        let mut lote: Vec<Vec<Option<String>>> =
            vec![Vec::with_capacity(filas.len()); nombres.len()];
        for fila in &filas {
            let valores: Vec<Option<String>> = (0..nombres.len())
                .map(|i| fila.try_get(i))
                .collect::<Result<_, _>>()
                .en(Base::Origen, s)?;
            let valores_clave: Vec<String> = posiciones_primaria
                .iter()
                .map(|&i| valores[i].clone().unwrap_or_default())
                .collect();
            if omitidas.is_some_and(|o| o.contains(&valores_clave)) {
                cursor = Some(valores_clave);
                continue;
            }
            let mut convertida = Vec::with_capacity(nombres.len());
            let mut valida = true;
            for (i, columna) in tabla.columnas.iter().enumerate() {
                let mut valor = valores[i].as_deref();
                if valor.is_some()
                    && nulos_por_columna[i].is_some_and(|n| n.contains(&valores_clave))
                {
                    valor = None;
                    rep.correcciones.push(Correccion {
                        tabla: tabla.nombre.clone(),
                        columna: columna.nombre.clone(),
                        clave: clave(&tabla.primaria, &valores_clave),
                        regla: Regla::HuerfanaANulo,
                        foranea: None,
                    });
                }
                match conversion::convertir(valor, &columna.tipo, columna.nula) {
                    Salida::Valor(valor) => {
                        if let (Some(texto), Some(anio)) = (valor.as_deref(), anio_marca) {
                            observar_fecha(rep, tabla, columna, &valores_clave, texto, anio);
                        }
                        convertida.push(valor);
                    }
                    Salida::Corregido { valor, regla } => {
                        rep.correcciones.push(Correccion {
                            tabla: tabla.nombre.clone(),
                            columna: columna.nombre.clone(),
                            clave: clave(&tabla.primaria, &valores_clave),
                            regla,
                            foranea: None,
                        });
                        convertida.push(valor);
                    }
                    Salida::Problema(problema) => {
                        rep.problemas.push(Problema {
                            tabla: tabla.nombre.clone(),
                            columna: Some(columna.nombre.clone()),
                            clave: Some(clave(&tabla.primaria, &valores_clave)),
                            tipo: TipoProblema::Valor(problema),
                        });
                        valida = false;
                        convertida.push(None);
                    }
                }
            }
            if valida {
                for (columna, valor) in lote.iter_mut().zip(convertida) {
                    columna.push(valor);
                }
            }
            cursor = Some(valores_clave);
        }
        if lote.first().is_some_and(|c| !c.is_empty()) {
            destino::insertar_lote(tx, &tabla.nombre, &casts, lote)
                .await
                .en(Base::Destino, s)?;
        }
        if filas.len() < TAMANO_LOTE {
            return Ok(());
        }
    }
}

/// R12 de migracion-esquema-produccion: anota una fecha u hora implausible
/// que se copia tal cual, salvo el «nunca» del PHP.
fn observar_fecha(
    rep: &mut Reporte,
    tabla: &TablaPlan,
    columna: &ColumnaPlan,
    valores_clave: &[String],
    valor: &str,
    anio_marca: i32,
) {
    if !matches!(columna.tipo, TipoDestino::Fecha | TipoDestino::Instante)
        || (tabla.nombre.as_str(), columna.nombre.as_str(), valor) == conversion::CENTINELA_NUNCA
    {
        return;
    }
    if let Some(limite) = conversion::fecha_implausible(valor, anio_marca) {
        rep.observaciones.push(Observacion {
            tabla: tabla.nombre.clone(),
            columna: columna.nombre.clone(),
            clave: clave(&tabla.primaria, valores_clave),
            tipo: "fecha_implausible",
            limite,
        });
    }
}

/// R19: `TRUNCATE` de las 29 tablas y copia desde el paso, padres primero.
async fn escribir_completo(
    tx: &mut PgConnection,
    plan: &Plan,
    rep: &mut Reporte,
    s: &[String],
) -> Result<(), Fallo> {
    for tabla in &plan.tablas {
        let previas = destino::contar(tx, &tabla.nombre)
            .await
            .en(Base::Destino, s)?;
        if let Some(resumen) = rep.tabla_mut(&tabla.nombre) {
            resumen.borradas = u64::try_from(previas).unwrap_or_default();
        }
    }
    let nombres: Vec<&str> = plan.tablas.iter().map(|t| t.nombre.as_str()).collect();
    destino::truncar(tx, &nombres).await.en(Base::Destino, s)?;
    for tabla in &plan.tablas {
        if !tabla.en_origen || tabla.columnas.is_empty() {
            continue;
        }
        let insertadas = destino::copiar_de_paso(tx, &tabla.nombre, &tabla.nombres())
            .await
            .en(Base::Destino, s)?;
        if let Some(resumen) = rep.tabla_mut(&tabla.nombre) {
            resumen.insertadas = insertadas;
        }
    }
    Ok(())
}

/// R20: upsert de todas las tablas (padres primero) y, en las de recarga,
/// borrado de las filas que ya no están en el origen (hijos primero).
async fn escribir_incremental(
    tx: &mut PgConnection,
    plan: &Plan,
    rep: &mut Reporte,
    s: &[String],
) -> Result<(), Fallo> {
    for tabla in &plan.tablas {
        if !tabla.en_origen || tabla.columnas.is_empty() {
            continue;
        }
        let (insertadas, actualizadas) =
            destino::upsert(tx, &tabla.nombre, &tabla.nombres(), &tabla.primaria())
                .await
                .en(Base::Destino, s)?;
        if let Some(resumen) = rep.tabla_mut(&tabla.nombre) {
            resumen.insertadas = insertadas;
            resumen.actualizadas = actualizadas;
        }
    }
    for tabla in plan.tablas.iter().rev() {
        if tabla.estrategia != Estrategia::Recarga {
            continue;
        }
        let borradas = destino::borrar_ausentes(tx, &tabla.nombre, &tabla.primaria())
            .await
            .en(Base::Destino, s)?;
        if let Some(resumen) = rep.tabla_mut(&tabla.nombre) {
            resumen.borradas = borradas;
        }
    }
    Ok(())
}

/// R21: recarga completa de una tabla por updated_at que no cuadró.
async fn recargar(
    maria: &mut MySqlConnection,
    tx: &mut PgConnection,
    tabla: &TablaPlan,
    huerfanas: &Huerfanas,
    rep: &mut Reporte,
    s: &[String],
) -> Result<(), Fallo> {
    // Se releen todas sus filas: las correcciones de la ventana se repetirían.
    // Las omisiones no salen de la lectura, sino de todo el snapshot: quedan.
    rep.correcciones
        .retain(|c| c.tabla != tabla.nombre || c.regla == Regla::HuerfanaOmitida);
    rep.observaciones.retain(|o| o.tabla != tabla.nombre);
    cargar_paso(maria, tx, tabla, None, huerfanas, rep, s).await?;
    buscar_duplicados(tx, tabla, false, rep, s).await?;
    exigir_sin_problemas(rep)?;
    let (insertadas, actualizadas) =
        destino::upsert(tx, &tabla.nombre, &tabla.nombres(), &tabla.primaria())
            .await
            .en(Base::Destino, s)?;
    let borradas = destino::borrar_ausentes(tx, &tabla.nombre, &tabla.primaria())
        .await
        .en(Base::Destino, s)?;
    if let Some(resumen) = rep.tabla_mut(&tabla.nombre) {
        resumen.insertadas += insertadas;
        resumen.actualizadas += actualizadas;
        resumen.borradas += borradas;
        resumen.recargada = true;
        resumen.motivo_recarga = Some(
            "el conteo o la huella no cuadraron tras la ventana por updated_at: se recargó completa (R21)"
                .to_owned(),
        );
    }
    Ok(())
}

/// R10, en todas las tablas con identidad.
async fn ajustar_identidades(
    tx: &mut PgConnection,
    plan: &Plan,
    s: &[String],
) -> Result<(), Fallo> {
    for tabla in &plan.tablas {
        if let Some(columna) = &tabla.identidad {
            destino::ajustar_identidad(tx, &tabla.nombre, columna, tabla.auto_increment)
                .await
                .en(Base::Destino, s)?;
        }
    }
    Ok(())
}

async fn verificar(
    maria: &mut MySqlConnection,
    tx: &mut PgConnection,
    plan: &Plan,
    omitidas: &Omitidas,
    rep: &mut Reporte,
    s: &[String],
) -> Result<Vec<String>, Fallo> {
    verificacion::verificar(maria, tx, plan, omitidas, rep)
        .await
        .map_err(|falla| match falla {
            verificacion::Falla::Origen(error) => fallo_de(Base::Origen, &error, s),
            verificacion::Falla::Destino(error) => fallo_de(Base::Destino, &error, s),
            verificacion::Falla::Ambas(error) => {
                let detalle = describir(&error, s);
                tracing::error!(error = %detalle, "falló la comparación de columnas JSON");
                Fallo::nuevo(
                    Codigo::Error,
                    format!("error al comparar las columnas JSON entre las dos bases: {detalle}"),
                )
            }
        })
}

/// Resumen por tabla de las correcciones (para pruebas y diagnósticos).
pub fn correcciones_por_regla(reporte: &Reporte) -> BTreeMap<(String, String, Regla), usize> {
    let mut conteo = BTreeMap::new();
    for c in &reporte.correcciones {
        *conteo
            .entry((c.tabla.clone(), c.columna.clone(), c.regla))
            .or_insert(0) += 1;
    }
    conteo
}
