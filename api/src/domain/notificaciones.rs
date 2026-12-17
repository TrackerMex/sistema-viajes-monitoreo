//! Estado de lectura de una planificación por usuario.
pub fn calcular_viajes_nuevos(total_viajes: i64, viajes_leidos: i64) -> i64 {
    total_viajes.saturating_sub(viajes_leidos).max(0)
}

/// El tope se aplica después de descartar las entradas inválidas. Repetir
/// un id no multiplica sus efectos (la consulta selecciona por pertenencia).
pub fn primeros_ids(ids: impl Iterator<Item = i64>) -> Vec<i64> {
    ids.filter(|&id| id > 0).take(100).collect()
}

pub fn creador(nombre: Option<&str>, email: Option<&str>) -> Option<String> {
    [nombre, email]
        .into_iter()
        .flatten()
        .map(str::trim)
        .find(|texto| !texto.is_empty())
        .map(str::to_owned)
}
