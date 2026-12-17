//! Aislamiento por cliente del portal (specs/migracion-portal-cliente, R47):
//! con el filtro explícito apagado de verdad (`FiltroDeCliente::Todos` o SQL
//! sin filtro), RLS sola impide que un `cliente_editor` del cliente 2 lea,
//! cuente o escriba nada del cliente 1.
#![allow(clippy::unwrap_used)]

mod comun;

use comun::lectura::{BAJIO, EDITOR_BAJIO, NORTE};
use comun::portal::preparar;
use sqlx::{AssertSqlSafe, PgPool};
use tracker_api::db::contactos::{self, DatosDeContacto};
use tracker_api::db::eventos::{EventoDeCatalogo, registrar_en_catalogo};
use tracker_api::db::sesion::{TransaccionDeUsuario, transaccion_de_usuario};
use tracker_api::db::unidades::{self, DatosDeUnidad};
use tracker_api::db::{operadores, programacion, rutas};
use tracker_api::domain::horarios::Ocupacion;
use tracker_api::domain::roles::{Rol, Usuario};
use tracker_api::domain::viajes::FiltroDeCliente;

const TODOS: FiltroDeCliente = FiltroDeCliente::Todos;

async fn como_editor(pool: &PgPool) -> TransaccionDeUsuario {
    let editor = Usuario {
        id: EDITOR_BAJIO,
        rol: Rol::ClienteEditor,
        clientes: vec![BAJIO],
    };
    transaccion_de_usuario(pool, &editor).await.unwrap()
}

/// Las tablas del portal y cómo se llega a su cliente.
const TABLAS: [(&str, &str); 7] = [
    ("viajes", "t.cliente_id"),
    (
        "viaje_tramos",
        "(SELECT v.cliente_id FROM viajes v WHERE v.id = t.viaje_id)",
    ),
    ("despachos", "t.cliente_id"),
    ("tramos_catalogo", "t.cliente_id"),
    ("unidades", "t.cliente_id"),
    ("operadores", "t.cliente_id"),
    ("directorio_monitoreo", "t.cliente_id"),
];

/// Todo lo del cliente 1 en esas tablas, como lo ve el dueño de la base.
async fn huella_del_norte(pool: &PgPool) -> Vec<String> {
    let mut huella = vec![];
    for (tabla, cliente) in TABLAS {
        let filas: Vec<String> = sqlx::query_scalar(AssertSqlSafe(format!(
            "SELECT to_jsonb(t)::text FROM {tabla} t WHERE {cliente} = 1 ORDER BY t.id"
        )))
        .fetch_all(pool)
        .await
        .unwrap();
        assert!(!filas.is_empty(), "{tabla} no tiene filas del cliente 1");
        huella.extend(filas);
    }
    huella
}

#[sqlx::test(migrator = "tracker_api::db::MIGRATOR")]
async fn r47_sin_filtro_no_lee_ni_cuenta_nada_de_otro_cliente(pool: PgPool) {
    preparar(&pool).await;
    let mut tx = como_editor(&pool).await;
    for (tabla, _) in TABLAS {
        // Sin filtro ni unión: lo que cuenta es solo RLS.
        let consulta = format!("SELECT id FROM {tabla} ORDER BY id");
        let visibles: Vec<i64> = sqlx::query_scalar(AssertSqlSafe(consulta))
            .fetch_all(tx.conexion())
            .await
            .unwrap();
        let propios: Vec<i64> = sqlx::query_scalar(AssertSqlSafe(format!(
            "SELECT t.id FROM {tabla} t WHERE {} = 2 ORDER BY t.id",
            TABLAS.iter().find(|(otra, _)| *otra == tabla).unwrap().1
        )))
        .fetch_all(&pool)
        .await
        .unwrap();
        assert!(!propios.is_empty(), "{tabla}");
        assert!(
            visibles.iter().all(|id| propios.contains(id)),
            "{tabla}: {visibles:?} no son todos de {propios:?}"
        );
        assert!(!visibles.is_empty(), "{tabla}: RLS tampoco da lo propio");
        let total: i64 = sqlx::query_scalar(AssertSqlSafe(format!("SELECT count(*) FROM {tabla}")))
            .fetch_one(tx.conexion())
            .await
            .unwrap();
        assert_eq!(total, visibles.len() as i64, "{tabla}");
    }
}

#[sqlx::test(migrator = "tracker_api::db::MIGRATOR")]
async fn r47_cada_lectura_con_todos_solo_da_lo_de_sus_clientes(pool: PgPool) {
    preparar(&pool).await;
    let mut tx = como_editor(&pool).await;
    let tx = &mut tx;

    // Operadores: el 1 es del cliente 1; el 3, suyo.
    let del_norte = operadores::activos_del_cliente(tx, NORTE, &TODOS).await;
    assert_eq!(del_norte.unwrap().len(), 0);
    assert_eq!(
        operadores::activos_del_cliente(tx, BAJIO, &TODOS)
            .await
            .unwrap()
            .len(),
        2
    );
    assert!(operadores::leer(tx, 1, &TODOS).await.unwrap().is_none());
    assert!(operadores::leer(tx, 3, &TODOS).await.unwrap().is_some());
    let en_uso = async |tx: &mut TransaccionDeUsuario, cliente, nombre| {
        operadores::nombre_en_uso(tx, cliente, nombre, None)
            .await
            .unwrap()
    };
    assert!(!en_uso(tx, NORTE, "Juan Pérez Martínez").await);
    assert!(en_uso(tx, BAJIO, "Alberto Nava Ruiz").await);

    // Unidades: la 1 es TN-101, del cliente 1; la 3, LB-201.
    assert!(
        unidades::activas_del_cliente(tx, NORTE, &TODOS)
            .await
            .unwrap()
            .is_empty()
    );
    assert!(unidades::leer(tx, 1, &TODOS).await.unwrap().is_none());
    assert!(unidades::leer(tx, 3, &TODOS).await.unwrap().is_some());
    for (cliente, economico, esperada) in [(NORTE, "TN-101", false), (BAJIO, "LB-201", true)] {
        let unidad = unidades::con_economico(tx, cliente, economico, None, &TODOS).await;
        assert_eq!(unidad.unwrap().is_some(), esperada, "{economico}");
    }
    for (operador, esperadas) in [(1, 0), (2, 1)] {
        let lista = unidades::del_operador(tx, operador, false, &TODOS).await;
        assert_eq!(lista.unwrap().len(), esperadas, "operador {operador}");
    }
    for (unidad, esperado) in [(1, false), (3, true)] {
        let activos = unidades::con_viajes_activos(tx, unidad, &TODOS).await;
        assert_eq!(activos.unwrap(), esperado, "unidad {unidad}");
    }

    // Contactos: sin cliente, todos los que ve.
    let contactos = contactos::activos(tx, None, &TODOS).await.unwrap();
    assert_eq!(contactos.len(), 2);
    assert!(
        contactos
            .iter()
            .all(|contacto| contacto.cliente_id == BAJIO)
    );
    assert!(
        contactos::activos(tx, Some(NORTE), &TODOS)
            .await
            .unwrap()
            .is_empty()
    );
    assert!(contactos::leer(tx, 1, &TODOS).await.unwrap().is_none());
    assert!(contactos::leer(tx, 2, &TODOS).await.unwrap().is_some());

    // Rutas: del catálogo y de los tramos.
    for (cliente, esperadas) in [(NORTE, 0), (BAJIO, 3)] {
        let lista = rutas::frecuentes(tx, cliente, &TODOS, None, 10).await;
        assert_eq!(lista.unwrap().len(), esperadas, "cliente {cliente}");
    }

    // Empalmes: los viajes 1 a 4 y 9 son de otras unidades u otro cliente.
    let siempre = Ocupacion {
        desde: 0,
        hasta: i64::MAX / 2,
        completa: true,
    };
    for (unidad, operador, esperados) in [(1, 1, 0), (2, 1, 0), (3, 2, 1)] {
        let lista = programacion::empalmes(tx, Some(unidad), Some(operador), &siempre, None).await;
        assert_eq!(lista.unwrap().len(), esperados, "unidad {unidad}");
    }
}

/// Corre `escritura` y exige que la base la rechace por permisos o que no
/// toque ninguna fila; luego la deshace sin perder la transacción.
async fn sin_efecto(
    tx: &mut TransaccionDeUsuario,
    nombre: &str,
    escritura: impl AsyncFnOnce(&mut TransaccionDeUsuario) -> Result<u64, sqlx::Error>,
) {
    sqlx::query("SAVEPOINT antes")
        .execute(tx.conexion())
        .await
        .unwrap();
    match escritura(tx).await {
        Ok(filas) => assert_eq!(filas, 0, "{nombre} tocó {filas} filas"),
        Err(error) => assert_eq!(
            error
                .as_database_error()
                .and_then(|error| error.code())
                .as_deref(),
            Some("42501"),
            "{nombre}: {error}"
        ),
    }
    sqlx::query("ROLLBACK TO SAVEPOINT antes")
        .execute(tx.conexion())
        .await
        .unwrap();
}

#[sqlx::test(migrator = "tracker_api::db::MIGRATOR")]
async fn r47_sin_filtro_no_escribe_catalogos_de_otro_cliente(pool: PgPool) {
    preparar(&pool).await;
    let antes = huella_del_norte(&pool).await;
    let mut tx = como_editor(&pool).await;
    let tx = &mut tx;
    let unidad = DatosDeUnidad {
        economico: "AJENA".to_owned(),
        placas: None,
        operador_id: None,
        operador: None,
        telefonos: None,
        equipos: None,
    };
    let contacto = DatosDeContacto {
        nombre: "Ajeno".to_owned(),
        cargo: None,
        area: None,
        prioridad: None,
        telefonos: Some("4775550133".to_owned()),
        correos: None,
        acciones: None,
        observaciones: None,
    };

    // Altas con el cliente 1.
    sin_efecto(tx, "alta de operador", async |tx| {
        operadores::insertar(tx, NORTE, "Ajeno", None)
            .await
            .map(|_| 1)
    })
    .await;
    sin_efecto(tx, "alta de unidad", async |tx| {
        unidades::insertar(tx, NORTE, &unidad).await.map(|_| 1)
    })
    .await;
    sin_efecto(tx, "alta de contacto", async |tx| {
        contactos::insertar(tx, NORTE, &contacto).await.map(|_| 1)
    })
    .await;
    // Esas altas piden la fila con RETURNING, así que también las frena la
    // política de lectura. Sin él, solo queda la de alta.
    for (tabla, columnas, valores) in [
        ("operadores", "nombre", "'Ajeno'"),
        ("unidades", "economico", "'AJENA'"),
        (
            "directorio_monitoreo",
            "nombre, telefonos, correos",
            "'Ajeno', '[]', '[]'",
        ),
    ] {
        let alta = |cliente: i64| {
            format!("INSERT INTO {tabla} (cliente_id, {columnas}) VALUES ({cliente}, {valores})")
        };
        sin_efecto(tx, &alta(NORTE), async |tx| {
            sqlx::query(AssertSqlSafe(alta(NORTE)))
                .execute(tx.conexion())
                .await
                .map(|hecho| hecho.rows_affected())
        })
        .await;
        // La misma alta con su cliente sí entra.
        let propia = sqlx::query(AssertSqlSafe(alta(BAJIO)))
            .execute(tx.conexion())
            .await
            .unwrap();
        assert_eq!(propia.rows_affected(), 1, "{tabla}");
    }
    sin_efecto(tx, "ocultar una ruta", async |tx| {
        rutas::ocultar(tx, NORTE, Some("Patio Querétaro"), None, None)
            .await
            .map(|_| 1)
    })
    .await;

    // Cambios y bajas sobre sus filas, sin filtro.
    sin_efecto(tx, "cambio de operador", async |tx| {
        operadores::actualizar(tx, 1, &TODOS, "Ajeno", None).await
    })
    .await;
    sin_efecto(tx, "baja de operador", async |tx| {
        operadores::dar_de_baja(tx, 1, &TODOS).await
    })
    .await;
    sin_efecto(tx, "cambio de unidad", async |tx| {
        unidades::guardar(tx, 1, &TODOS, &unidad).await
    })
    .await;
    sin_efecto(tx, "nombre en la unidad", async |tx| {
        unidades::copiar_nombre_del_operador(tx, 1, &TODOS, "Ajeno").await
    })
    .await;
    sin_efecto(tx, "cambio de contacto", async |tx| {
        contactos::actualizar(tx, 1, &TODOS, &contacto).await
    })
    .await;
    sin_efecto(tx, "baja de contacto", async |tx| {
        contactos::dar_de_baja(tx, 1, &TODOS).await
    })
    .await;
    // Su unidad con el operador de otro cliente, y un evento de ese operador.
    let con_operador_ajeno = DatosDeUnidad {
        economico: "LB-201".to_owned(),
        operador_id: Some(1),
        ..unidad
    };
    sin_efecto(tx, "operador de otro cliente", async |tx| {
        unidades::guardar(tx, 3, &TODOS, &con_operador_ajeno).await
    })
    .await;
    sin_efecto(tx, "evento de otro cliente", async |tx| {
        let evento = EventoDeCatalogo {
            accion: "operador_cambiado",
            entidad: "operador",
            entidad_id: 1,
            cliente_id: BAJIO,
            antes: None,
            despues: None,
        };
        registrar_en_catalogo(tx, "00000000-0000-4000-8000-000000000001", &evento)
            .await
            .map(|()| 1)
    })
    .await;

    // Las mismas funciones sí escriben lo suyo: la prueba no pasa en vacío.
    assert_eq!(
        operadores::actualizar(tx, 3, &TODOS, "Propio", None)
            .await
            .unwrap(),
        1
    );
    assert_eq!(contactos::dar_de_baja(tx, 2, &TODOS).await.unwrap(), 1);
    assert_eq!(huella_del_norte(&pool).await, antes);
}

#[sqlx::test(migrator = "tracker_api::db::MIGRATOR")]
async fn r47_sin_filtro_no_programa_viajes_de_otro_cliente(pool: PgPool) {
    preparar(&pool).await;
    let antes = huella_del_norte(&pool).await;
    let mut tx = como_editor(&pool).await;
    let ajenos: (i64, i64, i64, i64) = sqlx::query_as(
        "SELECT v.id, t.id, v.unidad_id, \
                (SELECT min(d.id) FROM despachos d WHERE d.cliente_id = 1) \
           FROM viajes v JOIN viaje_tramos t ON t.viaje_id = v.id \
          WHERE v.cliente_id = 1 AND v.estado IN ('planificado', 'en_curso') \
            AND v.eliminado_at IS NULL AND t.eliminado_at IS NULL \
            AND t.estado IN ('pendiente', 'en_curso') ORDER BY v.id, t.id LIMIT 1",
    )
    .fetch_one(&pool)
    .await
    .unwrap();
    let (viaje, tramo, unidad, despacho) = ajenos;
    let horas = "now(), now() + interval '1 hour', now() + interval '2 hours', \
                 now() + interval '3 hours'";
    let textos = "'R', 'O', 'L', 'D', NULL";
    for sentencia in [
        // Las funciones de programación, con recursos del cliente 1.
        format!("SELECT tracker_prog_insertar_viaje(1, {unidad}, 'X-1', current_date, NULL)"),
        format!("SELECT tracker_prog_insertar_viaje(2, {unidad}, 'X-1', current_date, NULL)"),
        format!("SELECT tracker_prog_insertar_tramo({viaje}, 9, {textos}, {horas}, false, NULL)"),
        format!("SELECT tracker_prog_actualizar_tramo({tramo}, {textos}, {horas}, false, NULL)"),
        format!("SELECT tracker_prog_actualizar_folio({viaje}, 'X-1')"),
        format!("SELECT tracker_prog_actualizar_fechas({viaje}, current_date, current_date)"),
        format!("SELECT tracker_prog_insertar_despacho({tramo}, now())"),
        format!(
            "SELECT tracker_prog_actualizar_despacho({despacho}, {tramo}, '{{folio}}', 'X-1', \
             {textos}, {horas}, '[]', now())"
        ),
        "SELECT tracker_prog_registrar_ruta(1, 'R', 'O', 'L', 'D', NULL)".to_owned(),
        // Sin pasar por ellas: la API no tiene permiso de escribirlos.
        format!("UPDATE viajes SET folio = 'X-1' WHERE id = {viaje}"),
        format!("UPDATE viaje_tramos SET origen = 'X' WHERE id = {tramo}"),
        format!("UPDATE despachos SET folio = 'X-1' WHERE id = {despacho}"),
        "UPDATE tramos_catalogo SET activo = false WHERE cliente_id = 1".to_owned(),
        format!("DELETE FROM viajes WHERE id = {viaje}"),
        "DELETE FROM unidades WHERE id = 1".to_owned(),
        "DELETE FROM operadores WHERE id = 1".to_owned(),
        "DELETE FROM directorio_monitoreo WHERE id = 1".to_owned(),
        format!("INSERT INTO viajes (cliente_id, unidad_id, folio) VALUES (1, {unidad}, 'X-1')"),
    ] {
        sin_efecto(&mut tx, &sentencia, async |tx| {
            sqlx::query(AssertSqlSafe(sentencia.clone()))
                .execute(tx.conexion())
                .await
                .map(|resultado| resultado.rows_affected())
        })
        .await;
    }
    assert_eq!(huella_del_norte(&pool).await, antes);
}
