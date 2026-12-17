//! Qué mensajes tiene sin leer cada usuario y hasta dónde leyó cada
//! conversación (mensajes-viaje, R7, R8).

use sqlx::AssertSqlSafe;

use super::formato::instante;
use super::mensajes::Conversacion;
use super::sesion::TransaccionDeUsuario;
use crate::domain::roles::Usuario;
use crate::domain::viajes::FiltroDeCliente;

/// Conversaciones que trae la campana. Las demás solo cuentan.
pub const CONVERSACIONES_MAXIMAS: i64 = 50;

/// Los viajes a la vista del usuario con mensajes de la otra parte posteriores
/// a lo que leyó. `$1` son sus clientes, o nulo para monitoreo.
///
/// - La condición del origen va escrita y no como parámetro: así aplican los
///   índices parciales de la 0018. No trae nada del usuario.
/// - La visibilidad es la de `enlaces::cliente_del_viaje`, la misma con la que
///   se abre la conversación: un aviso que no se puede abrir tampoco se podría
///   marcar como leído.
fn pendientes(usuario: &Usuario) -> String {
    let de_la_otra_parte = if usuario.rol.es_monitoreo() {
        "m.origen = 'cliente'"
    } else {
        "m.origen <> 'cliente'"
    };
    format!(
        "WITH sin_leer AS ( \
             SELECT m.viaje_id, m.cliente_id, count(*) AS no_leidos, max(m.id) AS ultimo \
               FROM viaje_mensajes m \
               LEFT JOIN viaje_mensaje_lecturas l ON l.viaje_id = m.viaje_id \
                    AND l.usuario_id = (SELECT tracker_usuario_actual()) \
              WHERE {de_la_otra_parte} AND m.id > coalesce(l.ultimo_mensaje_id, 0) \
                AND ($1::bigint[] IS NULL OR m.cliente_id = ANY($1)) \
              GROUP BY m.viaje_id, m.cliente_id \
         ), pendientes AS ( \
             SELECT s.viaje_id, v.folio, c.nombre AS cliente, s.no_leidos, s.ultimo \
               FROM sin_leer s \
               JOIN viajes v ON v.id = s.viaje_id AND v.cliente_id = s.cliente_id \
                    AND v.eliminado_at IS NULL \
               JOIN clientes c ON c.id = v.cliente_id AND c.activo \
               JOIN unidades u ON u.id = v.unidad_id AND u.cliente_id = v.cliente_id AND u.activo \
              WHERE EXISTS (SELECT FROM viaje_tramos t WHERE t.viaje_id = v.id \
                    AND t.eliminado_at IS NULL \
                    AND (t.estado <> 'cancelado' OR v.estado = 'cancelado')) \
         ) "
    )
}

fn consulta_sin_leer(usuario: &Usuario) -> String {
    format!(
        "{} SELECT p.viaje_id, p.folio, p.cliente, p.no_leidos, \
                   (sum(p.no_leidos) OVER ())::bigint AS total_no_leidos, \
                   m.id AS mensaje_id, m.autor_nombre, m.origen, m.cuerpo, {} AS created_at \
              FROM pendientes p JOIN viaje_mensajes m ON m.id = p.ultimo \
             ORDER BY m.created_at DESC, m.id DESC LIMIT {CONVERSACIONES_MAXIMAS}",
        pendientes(usuario),
        instante("m.created_at")
    )
}

/// `None` para monitoreo, que ve los de todos.
fn clientes(usuario: &Usuario) -> Option<Vec<i64>> {
    match FiltroDeCliente::para(usuario, None) {
        FiltroDeCliente::Todos => None,
        FiltroDeCliente::Clientes(ids) => Some(ids),
    }
}

/// De la conversación con el mensaje más reciente a la más antigua.
pub async fn sin_leer(
    tx: &mut TransaccionDeUsuario,
    usuario: &Usuario,
) -> Result<Vec<Conversacion>, sqlx::Error> {
    sqlx::query_as(AssertSqlSafe(consulta_sin_leer(usuario)))
        .bind(clientes(usuario))
        .fetch_all(tx.conexion())
        .await
}

/// Marca como leído lo pendiente de un viaje hasta `hasta`, o de todos sin
/// `viaje`. `hasta` es el id del mensaje más nuevo que la persona tenía en
/// pantalla (R8): la marca de cada viaje llega hasta ahí y nunca retrocede;
/// un mensaje posterior sigue sin leer. Dos marcas a la vez no retroceden:
/// queda el mensaje más reciente de las dos.
pub async fn marcar(
    tx: &mut TransaccionDeUsuario,
    usuario: &Usuario,
    viaje: Option<i64>,
    hasta: i64,
) -> Result<(), sqlx::Error> {
    // En orden de viaje, para que dos «marcar todas» no se bloqueen entre sí.
    sqlx::query(AssertSqlSafe(format!(
        "{} INSERT INTO viaje_mensaje_lecturas AS l (usuario_id, viaje_id, ultimo_mensaje_id) \
            SELECT tracker_usuario_actual(), p.viaje_id, least(p.ultimo, $3) FROM pendientes p \
             WHERE $2::bigint IS NULL OR p.viaje_id = $2 \
             ORDER BY p.viaje_id \
            ON CONFLICT (usuario_id, viaje_id) DO UPDATE \
               SET ultimo_mensaje_id = greatest(l.ultimo_mensaje_id, excluded.ultimo_mensaje_id)",
        pendientes(usuario)
    )))
    .bind(clientes(usuario))
    .bind(viaje)
    .bind(hasta)
    .execute(tx.conexion())
    .await?;
    Ok(())
}

#[cfg(test)]
#[allow(clippy::unwrap_used)]
mod pruebas {
    use super::*;
    use crate::db::sesion::transaccion_de_usuario;
    use crate::domain::roles::Rol;
    use sqlx::PgPool;

    /// Con 40 000 mensajes de 2 000 viajes casi todos leídos, la campana sale de
    /// los índices parciales de la 0018. Se mide la consulta real como
    /// `tracker_app`: el dueño de las tablas no pasa por la RLS.
    #[sqlx::test(migrator = "crate::db::MIGRATOR")]
    async fn r7_la_campana_usa_los_indices_parciales(pool: PgPool) {
        sqlx::raw_sql(
            "INSERT INTO clientes (id, nombre, slug) \
             SELECT n, 'Cliente ' || n, 'cliente-' || n FROM generate_series(1, 20) n; \
             INSERT INTO unidades (id, cliente_id, economico) \
             SELECT n, n, 'U-' || n FROM generate_series(1, 20) n; \
             INSERT INTO usuarios (id, email, nombre, password_hash, role) \
             VALUES (1, 'a@x.mx', 'Monitoreo', 'x', 'admin'), (2, 'b@x.mx', 'Lector', 'x', 'lector'); \
             INSERT INTO usuario_clientes (usuario_id, cliente_id) VALUES (2, 3); \
             INSERT INTO decisiones_rol (usuario_id, rol, rol_legacy_al_decidir, decidido_por) \
             VALUES (1, 'monitorista', 'admin', 'Prueba'), (2, 'cliente_lector', 'lector', 'Prueba'); \
             INSERT INTO viajes (id, cliente_id, unidad_id, folio, fecha_inicio) \
             SELECT n, 1 + n % 20, 1 + n % 20, 'F-' || n, '2026-12-11' \
               FROM generate_series(1, 2000) n; \
             INSERT INTO viaje_tramos (viaje_id, tramo_numero) \
             SELECT n, 1 FROM generate_series(1, 2000) n; \
             INSERT INTO viaje_mensajes (viaje_id, cliente_id, autor_id, autor_nombre, origen, \
                                         cuerpo) \
             SELECT 1 + n % 2000, 1 + (1 + n % 2000) % 20, 1, 'Autor', \
                    CASE WHEN (n / 2000) % 2 = 0 THEN 'cliente' ELSE 'monitoreo' END, \
                    repeat('texto ', 50) \
               FROM generate_series(0, 39999) n; \
             INSERT INTO viaje_mensaje_lecturas (usuario_id, viaje_id, ultimo_mensaje_id) \
             SELECT u, v, 37000 FROM generate_series(1, 2) u, generate_series(1, 2000) v; \
             ANALYZE",
        )
        .execute(&pool)
        .await
        .unwrap();
        for (id, rol, propios, indice) in [
            (
                1,
                Rol::Monitorista,
                vec![],
                "idx_viaje_mensajes_para_monitoreo",
            ),
            (
                2,
                Rol::ClienteLector,
                vec![3],
                "idx_viaje_mensajes_para_cliente",
            ),
        ] {
            let usuario = Usuario {
                id,
                rol,
                clientes: propios,
            };
            let mut tx = transaccion_de_usuario(&pool, &usuario).await.unwrap();
            let vistas = sin_leer(&mut tx, &usuario).await.unwrap();
            assert_eq!(vistas.len(), 50, "{rol:?}");
            let plan: Vec<String> = sqlx::query_scalar(AssertSqlSafe(format!(
                "EXPLAIN (ANALYZE, BUFFERS) {}",
                consulta_sin_leer(&usuario)
            )))
            .bind(clientes(&usuario))
            .fetch_all(tx.conexion())
            .await
            .unwrap();
            let plan = plan.join("\n");
            assert!(plan.contains(indice), "{plan}");
            assert!(!plan.contains("Seq Scan on viaje_mensajes"), "{plan}");
        }
    }
}
