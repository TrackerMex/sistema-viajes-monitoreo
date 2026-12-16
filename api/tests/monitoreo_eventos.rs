//! R4–R9: límites de la persistencia. Las pruebas hacen SQL directo con
//! tracker_app para que las guardas HTTP no oculten una política demasiado amplia.
#![allow(clippy::unwrap_used)]

use serde_json::json;
use sqlx::{Executor, PgPool};
use tracker_api::db::eventos::{Evento, registrar};
use tracker_api::db::fase::confirmar_escritura;
use tracker_api::db::sesion::{TransaccionDeUsuario, transaccion_de_usuario};
use tracker_api::domain::roles::{Rol, Usuario};

async fn preparar(pool: &PgPool) {
    pool.execute(
        "INSERT INTO clientes(id,nombre,slug) VALUES (1,'Norte','norte'),(2,'Sur','sur');
         INSERT INTO unidades(id,cliente_id,economico) VALUES (1,1,'E1'),(2,2,'E1');
         INSERT INTO viajes(id,cliente_id,unidad_id,folio,fecha_inicio)
         VALUES (11,1,1,'F-1','2026-12-16'),(22,2,2,'F-1','2026-12-16');
         INSERT INTO viaje_tramos(id,viaje_id,tramo_numero) VALUES (111,11,1),(222,22,1);
         INSERT INTO usuarios(id,email,password_hash,nombre,role) VALUES
         (1,'a@example.com','x','Ana','admin'),(2,'b@example.com','x','Bea','editor'),
         (3,'c@example.com','x','Carla','editor'),(4,'d@example.com','x','Dani','lector');
         INSERT INTO decisiones_rol(usuario_id,rol,rol_legacy_al_decidir,decidido_por)
         VALUES (1,'admin','admin','Prueba'),(2,'monitorista','editor','Prueba'),
                (3,'cliente_editor','editor','Prueba');
         INSERT INTO usuario_clientes(usuario_id,cliente_id) VALUES (3,1),(4,1);",
    )
    .await
    .unwrap();
}

async fn encender(pool: &PgPool) {
    pool.execute("SELECT tracker_cambiar_fase(true,'prueba')")
        .await
        .unwrap();
}

async fn sesion(pool: &PgPool, rol: Rol) -> TransaccionDeUsuario {
    let id = match rol {
        Rol::Admin => 1,
        Rol::Monitorista => 2,
        Rol::ClienteEditor => 3,
        Rol::ClienteLector => 4,
    };
    let usuario = Usuario {
        id,
        rol,
        clientes: if rol.es_cliente() { vec![1] } else { vec![] },
    };
    transaccion_de_usuario(pool, &usuario).await.unwrap()
}

fn nota() -> Evento {
    Evento {
        accion: "nota_agregada".into(),
        entidad: "viaje".into(),
        entidad_id: 11,
        viaje_id: 11,
        tramo_numero: None,
        antes: None,
        despues: Some(json!({"texto":"Revisar carga"})),
        motivo: None,
    }
}

async fn operacion(tx: &mut TransaccionDeUsuario) -> String {
    sqlx::query_scalar("SELECT gen_random_uuid()::text")
        .fetch_one(tx.conexion())
        .await
        .unwrap()
}

#[sqlx::test(migrator = "tracker_api::db::MIGRATOR")]
async fn r4_r6_r8_r9_la_nota_conserva_autor_y_folio_y_no_se_expone_a_clientes(pool: PgPool) {
    preparar(&pool).await;
    encender(&pool).await;
    let mut tx = sesion(&pool, Rol::Monitorista).await;
    confirmar_escritura(&mut tx).await.unwrap();
    let op = operacion(&mut tx).await;
    let id = registrar(&mut tx, &op, &nota()).await.unwrap();
    tx.commit().await.unwrap();
    pool.execute(
        "UPDATE usuarios SET nombre='Otro' WHERE id=2;
                  UPDATE viajes SET folio='F-2' WHERE id=11",
    )
    .await
    .unwrap();
    for rol in Rol::TODOS {
        let mut tx = sesion(&pool, rol).await;
        let visible: bool = sqlx::query_scalar(
            "SELECT EXISTS (SELECT 1 FROM bitacora_eventos WHERE id=$1
             AND operacion_id=$2::text::uuid AND instante <= clock_timestamp()
             AND actor_id=2 AND actor_nombre='Bea' AND cliente_id=1 AND viaje_id=11 AND folio='F-1'
             AND accion='nota_agregada' AND entidad='viaje' AND entidad_id=11
             AND antes IS NULL AND despues->>'texto'='Revisar carga'
             AND tramo_numero IS NULL AND motivo IS NULL AND regla_proponente IS NULL)",
        )
        .bind(id)
        .bind(&op)
        .fetch_one(tx.conexion())
        .await
        .unwrap();
        assert_eq!(visible, rol.es_monitoreo());
    }
}

fn denegado(error: sqlx::Error) {
    assert_eq!(
        error.as_database_error().unwrap().code().as_deref(),
        Some("42501")
    );
}

#[sqlx::test(migrator = "tracker_api::db::MIGRATOR")]
async fn r4_r6_rechaza_por_sql_actor_cliente_viaje_tramo_y_accion_falsos(pool: PgPool) {
    preparar(&pool).await;
    encender(&pool).await;
    for (actor, nombre, cliente, accion, entidad, id, numero) in [
        (1_i64, "Ana", 1_i64, "nota_agregada", "viaje", 11_i64, None),
        (2, "Ana", 1, "nota_agregada", "viaje", 11, None),
        (2, "Bea", 2, "nota_agregada", "viaje", 11, None),
        (2, "Bea", 1, "nota_agregada", "viaje", 22, None),
        (2, "Bea", 1, "estado_tramo", "tramo", 222, Some(1_i32)),
        (2, "Bea", 1, "estado_tramo", "tramo", 111, Some(2)),
        (2, "Bea", 1, "inventada", "viaje", 11, None),
    ] {
        let mut tx = sesion(&pool, Rol::Monitorista).await;
        let error = sqlx::query(
            "INSERT INTO bitacora_eventos(operacion_id,actor_id,actor_nombre,cliente_id,
                viaje_id,folio,accion,entidad,entidad_id,tramo_numero,despues)
             VALUES(gen_random_uuid(),$1,$2,$3,11,'F-1',$4,$5,$6,$7,'{\"texto\":\"nota\"}')",
        )
        .bind(actor)
        .bind(nombre)
        .bind(cliente)
        .bind(accion)
        .bind(entidad)
        .bind(id)
        .bind(numero)
        .execute(tx.conexion())
        .await
        .unwrap_err();
        denegado(error);
    }
}

#[sqlx::test(migrator = "tracker_api::db::MIGRATOR")]
async fn r4_r5_r8_solo_columnas_de_monitoreo_y_sin_editar_ni_borrar_notas(pool: PgPool) {
    preparar(&pool).await;
    encender(&pool).await;
    let mut tx = sesion(&pool, Rol::Admin).await;
    confirmar_escritura(&mut tx).await.unwrap();
    let op = operacion(&mut tx).await;
    registrar(&mut tx, &op, &nota()).await.unwrap();
    tx.commit().await.unwrap();
    for instruccion in [
        "UPDATE viajes SET folio='otro'",
        "UPDATE viaje_tramos SET cita_carga=now()",
        "UPDATE bitacora_eventos SET motivo='otro'",
        "DELETE FROM bitacora_eventos",
        "TRUNCATE bitacora_eventos",
        "INSERT INTO bitacora_eventos(regla_proponente) VALUES ('automatica')",
    ] {
        let mut tx = sesion(&pool, Rol::Admin).await;
        denegado(tx.conexion().execute(instruccion).await.unwrap_err());
    }
}

#[sqlx::test(migrator = "tracker_api::db::MIGRATOR")]
async fn r3_r4_r6_fase_y_rol_impiden_escritura_directa_incluso_sobre_viaje_propio(pool: PgPool) {
    preparar(&pool).await;
    for encendida in [false, true] {
        if encendida {
            encender(&pool).await;
        }
        for rol in Rol::TODOS {
            let mut tx = sesion(&pool, rol).await;
            let permitida = encendida && rol.es_monitoreo();
            for sentencia in [
                "UPDATE viajes SET estado='en_curso'",
                "UPDATE viaje_tramos SET salida_patio_real=now(), cita_carga_real=now(),
                 salida_carga_real=now(), descarga_real=now(), vacio_real=now(),
                 regreso_origen_real=now(), operador_monitoreo='GEO-01', estado='en_curso',
                 gps_timestamp=now(), gps_estado='{}'",
            ] {
                let total = tx
                    .conexion()
                    .execute(sentencia)
                    .await
                    .unwrap()
                    .rows_affected();
                assert_eq!(total, if permitida { 2 } else { 0 });
            }
            if !permitida {
                let op = operacion(&mut tx).await;
                denegado(registrar(&mut tx, &op, &nota()).await.unwrap_err());
            }
            tx.rollback().await.unwrap();
        }
    }
}

#[sqlx::test(migrator = "tracker_api::db::MIGRATOR")]
async fn r5_r6_no_persiste_credenciales_enlaces_ni_telefonos_en_los_cambios(pool: PgPool) {
    preparar(&pool).await;
    encender(&pool).await;
    let mut tx = sesion(&pool, Rol::Monitorista).await;
    confirmar_escritura(&mut tx).await.unwrap();
    let op = operacion(&mut tx).await;
    for campo in [
        "token",
        "url",
        "telefonos",
        "password_hash",
        "Authorization",
    ] {
        let evento = Evento {
            despues: Some(json!({"datos":[{(campo):"prohibido"}]})),
            ..nota()
        };
        let error = registrar(&mut tx, &op, &evento).await.unwrap_err();
        assert!(!error.to_string().contains("prohibido"));
    }
    let vacia: bool = sqlx::query_scalar("SELECT NOT EXISTS (SELECT 1 FROM bitacora_eventos)")
        .fetch_one(tx.conexion())
        .await
        .unwrap();
    assert!(vacia);
}

const RECIBO: &str = "INSERT INTO recibos_escritura(actor_id,clave,huella,estado,resultado,cliente_id)
     VALUES ($1,$2::text::uuid,'huella',200,'{\"ok\":true}', CASE WHEN tracker_rol_actual()='cliente_editor' THEN 1 END)";

#[sqlx::test(migrator = "tracker_api::db::MIGRATOR")]
async fn r6_r7_ultimo_evento_fallido_revierte_cambios_historial_y_recibo(pool: PgPool) {
    preparar(&pool).await;
    encender(&pool).await;
    let mut tx = sesion(&pool, Rol::Monitorista).await;
    confirmar_escritura(&mut tx).await.unwrap();
    let op = operacion(&mut tx).await;
    tx.conexion()
        .execute(
            "UPDATE viajes SET estado='en_curso' WHERE id=11;
                           UPDATE viaje_tramos SET estado='en_curso' WHERE id=111",
        )
        .await
        .unwrap();
    let mut cambio = Evento {
        accion: "estado_viaje".into(),
        antes: Some(json!({"estado":"planificado"})),
        despues: Some(json!({"estado":"en_curso"})),
        ..nota()
    };
    registrar(&mut tx, &op, &cambio).await.unwrap();
    cambio.accion = "estado_tramo".into();
    cambio.entidad = "tramo".into();
    cambio.entidad_id = 111;
    cambio.tramo_numero = Some(1);
    cambio.antes = Some(json!({"estado":"pendiente"}));
    registrar(&mut tx, &op, &cambio).await.unwrap();
    let cantidad: i64 = sqlx::query_scalar("SELECT count(*) FROM bitacora_eventos WHERE operacion_id=$1::text::uuid AND despues->>'estado'='en_curso'")
        .bind(&op).fetch_one(tx.conexion()).await.unwrap();
    assert_eq!(cantidad, 2);
    sqlx::query(RECIBO)
        .bind(2_i64)
        .bind(&op)
        .execute(tx.conexion())
        .await
        .unwrap();
    cambio.entidad_id = 222;
    denegado(registrar(&mut tx, &op, &cambio).await.unwrap_err());
    tx.rollback().await.unwrap();
    let intacto: bool = sqlx::query_scalar(
        "SELECT (SELECT estado='planificado' FROM viajes WHERE id=11)
            AND (SELECT estado='pendiente' FROM viaje_tramos WHERE id=111)
            AND NOT EXISTS (SELECT 1 FROM bitacora_eventos)
            AND NOT EXISTS (SELECT 1 FROM recibos_escritura)",
    )
    .fetch_one(&pool)
    .await
    .unwrap();
    assert!(intacto);
}

#[sqlx::test(migrator = "tracker_api::db::MIGRATOR")]
async fn r4_r7_recibos_unicos_por_actor_aislados_y_solo_con_fase_encendida(pool: PgPool) {
    preparar(&pool).await;
    let mut tx = sesion(&pool, Rol::Monitorista).await;
    let clave = operacion(&mut tx).await;
    denegado(
        sqlx::query(RECIBO)
            .bind(2_i64)
            .bind(&clave)
            .execute(tx.conexion())
            .await
            .unwrap_err(),
    );
    tx.rollback().await.unwrap();
    encender(&pool).await;
    for rol in Rol::TODOS {
        let mut tx = sesion(&pool, rol).await;
        confirmar_escritura(&mut tx).await.unwrap();
        let actor: i64 = sqlx::query_scalar("SELECT tracker_usuario_actual()")
            .fetch_one(tx.conexion())
            .await
            .unwrap();
        let cantidad: i64 = sqlx::query_scalar("SELECT count(*) FROM recibos_escritura")
            .fetch_one(tx.conexion())
            .await
            .unwrap();
        assert_eq!(cantidad, 0);
        let intento = sqlx::query(RECIBO)
            .bind(actor)
            .bind(&clave)
            .execute(tx.conexion())
            .await;
        if rol == Rol::ClienteLector {
            denegado(intento.unwrap_err());
        } else {
            intento.unwrap();
            tx.commit().await.unwrap();
        }
    }
    let mut tx = sesion(&pool, Rol::Admin).await;
    let repetido = sqlx::query(RECIBO)
        .bind(1_i64)
        .bind(&clave)
        .execute(tx.conexion())
        .await
        .unwrap_err();
    assert_eq!(
        repetido.as_database_error().unwrap().code().as_deref(),
        Some("23505")
    );
    tx.rollback().await.unwrap();
    let mut tx = sesion(&pool, Rol::ClienteEditor).await;
    let otra = operacion(&mut tx).await;
    denegado(
        sqlx::query(RECIBO)
            .bind(1_i64)
            .bind(&otra)
            .execute(tx.conexion())
            .await
            .unwrap_err(),
    );
}

#[sqlx::test(migrator = "tracker_api::db::MIGRATOR")]
async fn r4_r7_r9_no_entrega_recibos_del_rol_anterior_ni_de_un_cliente_revocado(pool: PgPool) {
    preparar(&pool).await;
    encender(&pool).await;
    let mut tx = sesion(&pool, Rol::Monitorista).await;
    let clave = operacion(&mut tx).await;
    sqlx::query(RECIBO)
        .bind(2_i64)
        .bind(clave)
        .execute(tx.conexion())
        .await
        .unwrap();
    tx.commit().await.unwrap();
    pool.execute("UPDATE decisiones_rol SET rol='admin' WHERE usuario_id=2")
        .await
        .unwrap();
    let mut tx = sesion(&pool, Rol::Monitorista).await;
    let n: i64 = sqlx::query_scalar("SELECT count(*) FROM recibos_escritura")
        .fetch_one(tx.conexion())
        .await
        .unwrap();
    assert_eq!(n, 1, "el mismo usuario sigue pudiendo guardar en monitoreo");
    tx.rollback().await.unwrap();
    pool.execute("INSERT INTO recibos_escritura (actor_id,clave,huella,estado,resultado,rol,solo_admin) VALUES (2,gen_random_uuid(),'prueba',200,'{}','admin',true);
      UPDATE decisiones_rol SET rol='monitorista' WHERE usuario_id=2").await.unwrap();
    let mut tx = sesion(&pool, Rol::Monitorista).await;
    let n: i64 = sqlx::query_scalar("SELECT count(*) FROM recibos_escritura")
        .fetch_one(tx.conexion())
        .await
        .unwrap();
    assert_eq!(
        n, 1,
        "revocar administración oculta sus operaciones exclusivas"
    );
    tx.rollback().await.unwrap();
    pool.execute("UPDATE decisiones_rol SET rol='cliente_editor' WHERE usuario_id=2; INSERT INTO usuario_clientes(usuario_id,cliente_id) VALUES(2,1)").await.unwrap();
    let mut tx = sesion(&pool, Rol::Monitorista).await;
    let n: i64 = sqlx::query_scalar("SELECT count(*) FROM recibos_escritura")
        .fetch_one(tx.conexion())
        .await
        .unwrap();
    assert_eq!(n, 0);
    tx.rollback().await.unwrap();
    let mut tx = sesion(&pool, Rol::ClienteEditor).await;
    let clave = operacion(&mut tx).await;
    sqlx::query(RECIBO)
        .bind(3_i64)
        .bind(clave)
        .execute(tx.conexion())
        .await
        .unwrap();
    tx.commit().await.unwrap();
    pool.execute("DELETE FROM usuario_clientes WHERE usuario_id=3")
        .await
        .unwrap();
    let mut tx = sesion(&pool, Rol::ClienteEditor).await;
    let n: i64 = sqlx::query_scalar("SELECT count(*) FROM recibos_escritura")
        .fetch_one(tx.conexion())
        .await
        .unwrap();
    assert_eq!(n, 0);
}
