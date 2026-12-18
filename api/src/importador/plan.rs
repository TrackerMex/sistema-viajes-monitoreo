//! Compara el esquema del origen con el de PostgreSQL antes de leer filas
//! (R5, R6, R7) y arma el plan de la corrida: qué columnas se copian de cada
//! tabla del catálogo, con qué tipo, en qué orden y cómo se refresca.

use std::collections::{BTreeMap, BTreeSet};

use super::Modo;
use super::catalogo::{self, Estrategia};
use super::conversion::TipoDestino;
use super::destino::{AlBorrar, EsquemaPg, ForaneaPg, Unica};
use super::origen::EsquemaOrigen;
use super::reporte::{AvisoEsquema, Reporte, ResumenTabla, TipoAviso};

/// Padre de una FK `ON DELETE SET NULL` de una columna (R14 d).
#[derive(Debug, Clone)]
pub struct PadreConNulo {
    pub tabla: String,
    pub columna: String,
    pub en_origen: bool,
}

#[derive(Debug, Clone)]
pub struct ColumnaPlan {
    pub nombre: String,
    /// `format_type()` de PostgreSQL, para el cast.
    pub formato: String,
    pub tipo: TipoDestino,
    pub nula: bool,
    /// Si la columna es una FK `ON DELETE SET NULL` de una sola columna.
    pub padre_con_nulo: Option<PadreConNulo>,
}

#[derive(Debug, Clone)]
pub struct TablaPlan {
    pub nombre: String,
    /// `false`: la tabla no existe en el origen y se trata como vacía (R6).
    pub en_origen: bool,
    /// Columnas que existen en las dos bases, en el orden de PostgreSQL.
    pub columnas: Vec<ColumnaPlan>,
    pub primaria: Vec<String>,
    pub unicas: Vec<Unica>,
    pub estrategia: Estrategia,
    pub auto_increment: Option<i64>,
    /// Columna identity, si la hay (R10).
    pub identidad: Option<String>,
}

impl TablaPlan {
    pub fn nombres(&self) -> Vec<&str> {
        self.columnas.iter().map(|c| c.nombre.as_str()).collect()
    }

    pub fn primaria(&self) -> Vec<&str> {
        self.primaria.iter().map(String::as_str).collect()
    }

    /// Posiciones de la clave primaria entre las columnas copiadas.
    pub fn posiciones_primaria(&self) -> Vec<usize> {
        self.primaria
            .iter()
            .filter_map(|p| self.columnas.iter().position(|c| &c.nombre == p))
            .collect()
    }

    /// Por columna de la clave primaria, si es entera.
    pub fn enteras(&self) -> Vec<bool> {
        self.primaria
            .iter()
            .map(|p| {
                self.columnas
                    .iter()
                    .find(|c| &c.nombre == p)
                    .is_some_and(|c| matches!(c.tipo, TipoDestino::Entero { .. }))
            })
            .collect()
    }

    /// Condición sobre el alias `alias` que deja fuera (o, sin `negado`,
    /// solo deja) las filas con esas claves primarias.
    pub fn filtro_claves<'a>(
        &self,
        alias: &str,
        claves: impl IntoIterator<Item = &'a Vec<String>>,
        negado: bool,
    ) -> String {
        super::origen::en_claves(alias, &self.primaria(), &self.enteras(), claves, negado)
    }
}

#[derive(Debug, Clone, Default)]
pub struct Plan {
    /// Tablas del catálogo, padres primero.
    pub tablas: Vec<TablaPlan>,
    /// FK entre tablas del catálogo.
    pub foraneas: Vec<ForaneaPg>,
}

impl Plan {
    pub fn tabla(&self, nombre: &str) -> Option<&TablaPlan> {
        self.tablas.iter().find(|t| t.nombre == nombre)
    }
}

/// Compara los esquemas y arma el plan. Los avisos van a `reporte.esquema`;
/// los que bloquean (`bloquea: true`) impiden la corrida (código 2).
pub fn armar(origen: &EsquemaOrigen, pg: &EsquemaPg, modo: Modo, reporte: &mut Reporte) -> Plan {
    let mut avisos = Vec::new();
    let mut aviso = |tipo, tabla: &str, columna: Option<&str>, detalle: String, bloquea| {
        avisos.push(AvisoEsquema {
            tipo,
            tabla: tabla.to_owned(),
            columna: columna.map(str::to_owned),
            detalle,
            bloquea,
        });
    };

    // R5: tablas del origen sin lugar en el catálogo, salvo las excluidas
    // (migracion-esquema-produccion, R9), que no se leen.
    for tabla in origen.keys() {
        if let Some(exclusion) = catalogo::exclusion(tabla) {
            aviso(
                TipoAviso::TablaExcluida,
                tabla,
                None,
                format!("no se lee: {}", exclusion.motivo),
                false,
            );
        } else if !catalogo::esta_en_catalogo(tabla) {
            aviso(
                TipoAviso::TablaDesconocida,
                tabla,
                None,
                "tabla del origen que no está en el catálogo del importador".to_owned(),
                true,
            );
        }
    }
    // Una tabla excluida cuenta como ausente del origen: queda vacía (R9).
    let se_lee = |tabla: &str| origen.contains_key(tabla) && !catalogo::es_excluida(tabla);

    let mut tablas = Vec::new();
    for nombre in catalogo::TABLAS {
        let Some(tabla_pg) = pg.tablas.get(nombre) else {
            aviso(
                TipoAviso::TablaSinCrear,
                nombre,
                None,
                "tabla del catálogo que no existe en PostgreSQL: faltan migraciones".to_owned(),
                true,
            );
            continue;
        };
        // R11 de migracion-esquema-produccion: el importador no sabe revisar
        // los choques de una única sobre expresiones.
        for indice in &tabla_pg.de_expresion {
            aviso(
                TipoAviso::UnicaDeExpresion,
                nombre,
                None,
                format!(
                    "la clave única {indice} es sobre expresiones y el importador no sabe \
                     revisar sus choques"
                ),
                true,
            );
        }
        let tabla_origen = origen.get(nombre).filter(|_| se_lee(nombre));
        if !origen.contains_key(nombre) {
            aviso(
                TipoAviso::TablaAusente,
                nombre,
                None,
                "no existe en el origen: se trata como vacía".to_owned(),
                false,
            );
        }

        if let Some(tabla_origen) = tabla_origen {
            // R5: columnas del origen que no existen en PostgreSQL.
            for columna in &tabla_origen.columnas {
                if catalogo::es_nativa(nombre, &columna.nombre)
                    || !tabla_pg.columnas.iter().any(|c| c.nombre == columna.nombre)
                {
                    aviso(
                        TipoAviso::ColumnaDesconocida,
                        nombre,
                        Some(&columna.nombre),
                        "columna del origen que no existe en la tabla de PostgreSQL".to_owned(),
                        true,
                    );
                }
            }
        }

        let mut columnas = Vec::new();
        for columna in &tabla_pg.columnas {
            if catalogo::es_nativa(nombre, &columna.nombre) {
                continue;
            }
            let en_origen = tabla_origen.is_some_and(|t| t.tiene(&columna.nombre));
            if !en_origen {
                // R6: con la tabla ausente basta el aviso de la tabla: queda
                // vacía y sus columnas no importan.
                if tabla_origen.is_none() {
                    continue;
                }
                if columna.obligatoria && !columna.con_defecto {
                    aviso(
                        TipoAviso::ColumnaAusenteObligatoria,
                        nombre,
                        Some(&columna.nombre),
                        "no existe en el origen y en PostgreSQL es NOT NULL sin DEFAULT".to_owned(),
                        true,
                    );
                } else {
                    aviso(
                        TipoAviso::ColumnaAusente,
                        nombre,
                        Some(&columna.nombre),
                        "no existe en el origen: se llena con su DEFAULT (o NULL)".to_owned(),
                        false,
                    );
                }
                continue;
            }
            let Some(tipo) = TipoDestino::desde_postgres(
                &columna.formato,
                &columna.collation,
                columna.valores_enum.as_deref(),
            ) else {
                aviso(
                    TipoAviso::TipoNoSoportado,
                    nombre,
                    Some(&columna.nombre),
                    format!(
                        "el importador no sabe convertir al tipo {}",
                        columna.formato
                    ),
                    true,
                );
                continue;
            };
            let padre_con_nulo = pg
                .foraneas
                .iter()
                .find(|f| {
                    f.tabla == nombre
                        && f.al_borrar == AlBorrar::Nulo
                        && f.columnas.len() == 1
                        && f.columnas[0] == columna.nombre
                })
                .map(|f| PadreConNulo {
                    tabla: f.referida.clone(),
                    columna: f.columnas_referidas[0].clone(),
                    en_origen: se_lee(&f.referida),
                });
            columnas.push(super::plan::ColumnaPlan {
                nombre: columna.nombre.clone(),
                formato: columna.formato.clone(),
                tipo,
                nula: !columna.obligatoria,
                padre_con_nulo,
            });
        }

        let estrategia = match modo {
            Modo::Completo => Estrategia::Recarga,
            Modo::Incremental => catalogo::estrategia(
                nombre,
                tabla_origen.is_some_and(|t| t.tiene(catalogo::COLUMNA_SONDEO)),
            ),
        };
        reporte.tablas.push(ResumenTabla {
            tabla: nombre.to_owned(),
            estrategia,
            filas_origen: None,
            filas_postgres: None,
            insertadas: 0,
            actualizadas: 0,
            borradas: 0,
            recargada: estrategia == Estrategia::Recarga,
            motivo_recarga: None,
            huella_cuadra: None,
            suma_origen: None,
            suma_destino: None,
            json_cuadra: None,
        });
        tablas.push(TablaPlan {
            nombre: nombre.to_owned(),
            en_origen: tabla_origen.is_some(),
            columnas,
            primaria: tabla_pg.primaria.clone(),
            unicas: tabla_pg.unicas.clone(),
            estrategia,
            auto_increment: tabla_origen.and_then(|t| t.auto_increment),
            identidad: tabla_pg
                .columnas
                .iter()
                .find(|c| c.identidad)
                .map(|c| c.nombre.clone()),
        });
    }

    // R7: una FK de fuera del catálogo haría que vaciar (completo) o borrar
    // (incremental, si la FK arrastra filas) toque filas ajenas.
    for foranea in &pg.foraneas_ajenas {
        let arrastra = matches!(
            foranea.al_borrar,
            AlBorrar::Cascada | AlBorrar::Nulo | AlBorrar::Defecto
        );
        if modo == Modo::Completo || arrastra {
            aviso(
                TipoAviso::ForaneaAjena,
                &foranea.tabla,
                None,
                format!(
                    "la FK {} apunta a {}, del catálogo: importar tocaría filas de una tabla ajena",
                    foranea.nombre, foranea.referida
                ),
                true,
            );
        }
    }

    reporte.esquema.extend(avisos);
    let tablas = ordenar_por_foraneas(tablas, &pg.foraneas);
    Plan {
        tablas,
        foraneas: pg.foraneas.clone(),
    }
}

/// Padres primero (como `orden_por_foraneas` de la prueba de esquema).
fn ordenar_por_foraneas(tablas: Vec<TablaPlan>, foraneas: &[ForaneaPg]) -> Vec<TablaPlan> {
    let nombres: BTreeSet<String> = tablas.iter().map(|t| t.nombre.clone()).collect();
    let mut padres: BTreeMap<String, BTreeSet<String>> = nombres
        .iter()
        .map(|t| (t.clone(), BTreeSet::new()))
        .collect();
    for f in foraneas {
        if f.tabla != f.referida
            && nombres.contains(&f.referida)
            && let Some(suyos) = padres.get_mut(&f.tabla)
        {
            suyos.insert(f.referida.clone());
        }
    }
    let mut orden: Vec<String> = Vec::new();
    while !padres.is_empty() {
        let listas: Vec<String> = padres
            .iter()
            .filter(|(_, suyos)| suyos.iter().all(|p| orden.contains(p)))
            .map(|(t, _)| t.clone())
            .collect();
        // Un ciclo de FK (no lo hay en el catálogo): lo que quede, en orden.
        let listas = if listas.is_empty() {
            padres.keys().cloned().collect()
        } else {
            listas
        };
        for t in listas {
            padres.remove(&t);
            orden.push(t);
        }
    }
    let mut tablas = tablas;
    tablas.sort_by_key(|t| orden.iter().position(|o| o == &t.nombre));
    tablas
}
