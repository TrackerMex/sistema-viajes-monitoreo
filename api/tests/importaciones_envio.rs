//! Las dos rutas que reciben el libro completo, por HTTP
//! (migracion-importar-informes, R2, R6, R8, R9 y R15): el mismo extractor, la
//! misma plaza y los mismos topes que la inspección, y quién gana cuando dos
//! peticiones llegan a la vez.

#![allow(clippy::unwrap_used, clippy::expect_used)]

mod comun;

use axum::http::header;
use comun::importar::{
    Parte, Peticion, TIPO_XLSX, clave, confirmar, confirmar_como, cuerpo_multipart, de_ana, fila,
    libro, opciones, partes, previsualizar, previsualizar_como,
};
use comun::lectura::{Api, Respuesta};
use comun::portal::{Envio, mandar};
use comun::programar::{
    AHORA, ANA, JUAN, OTRA_UNIDAD, UNIDAD, a_la_vez, api_a_las, ejecutar, foto, heredado, jornada,
    mientras_espera, montar, viaje,
};
use serde_json::{Value, json};
use sqlx::PgPool;
use tracker_api::casos::notificaciones::detectar_planificaciones;
use tracker_api::domain::importaciones::MAXIMO_DE_BYTES;

const VISTAS: &str = "/api/v2/importaciones/vistas-previas";

async fn enviar(api: &Api, ruta: &str, version: Option<&str>, cuerpo: Vec<u8>) -> Respuesta {
    api.multipart(Peticion {
        ruta,
        token: Some(api.token_de(1, true)),
        clave: Some(&clave(500)),
        version,
        cuerpo,
    })
    .await
}

/// Una vista previa lista para confirmar, con su libro y sus opciones.
async fn una_vista(api: &Api, numero: u32) -> (Value, Vec<u8>, Value) {
    let (hoja, opciones) = (libro(&[fila(&[])]), opciones(json!({})));
    let vista = previsualizar(api, &clave(numero), &hoja, &opciones).await;
    assert_eq!(vista.estado.as_u16(), 200, "{}", vista.texto);
    (vista.json(), hoja, opciones)
}

async fn cuantos(pool: &PgPool, tabla: &str) -> i64 {
    sqlx::query_scalar(sqlx::AssertSqlSafe(format!("SELECT count(*) FROM {tabla}")))
        .fetch_one(pool)
        .await
        .unwrap()
}

#[sqlx::test(migrations = "../db/migrations")]
async fn r6_r8_las_dos_rutas_revisan_el_envío_igual(pool: PgPool) {
    let api = montar(&pool).await;
    let (vista, hoja, opciones) = una_vista(&api, 1).await;
    let antes = (foto(&pool).await, cuantos(&pool, "import_lotes").await);
    let confirmaciones = format!("{VISTAS}/{}/confirmaciones", vista["lote_id"]);
    let opciones = opciones.to_string();
    let buenas = opciones.as_bytes();
    let [archivo, suyas] = partes(&hoja, buenas);

    let de_mas = vec![b'x'; MAXIMO_DE_BYTES + 1];
    let muchas = vec![b' '; 64 * 1024 + 1];
    let con_otra_clave = opciones.replacen('{', "{\"usuario\":1,", 1);
    let repetida = opciones.replacen('{', "{\"cliente_id\":2,", 1);
    fn opcion(texto: &[u8]) -> Parte<'_> {
        ("opciones", None, Some("application/json"), texto)
    }
    let nombrado = |nombre, tipo| ("archivo", Some(nombre), Some(tipo), hoja.as_slice());
    let casos: [(&str, Vec<Parte<'_>>, u16, &str); 12] = [
        (
            "libro de más de 25 MiB",
            vec![
                ("archivo", Some("viajes.xlsx"), Some(TIPO_XLSX), &de_mas),
                suyas,
            ],
            413,
            "limite_excedido",
        ),
        (
            "opciones de más de 64 KiB",
            vec![archivo, opcion(&muchas)],
            413,
            "cuerpo_demasiado_grande",
        ),
        (
            "opciones que no son UTF-8",
            vec![archivo, opcion(b"{\"hoja\":\"\xff\"}")],
            400,
            "datos_invalidos",
        ),
        (
            "una opción que no existe",
            vec![archivo, opcion(con_otra_clave.as_bytes())],
            400,
            "datos_invalidos",
        ),
        (
            "una opción repetida",
            vec![archivo, opcion(repetida.as_bytes())],
            400,
            "datos_invalidos",
        ),
        ("sin opciones", vec![archivo], 400, "datos_invalidos"),
        ("sin libro", vec![suyas], 400, "datos_invalidos"),
        (
            "dos libros",
            vec![archivo, archivo, suyas],
            400,
            "datos_invalidos",
        ),
        (
            "una parte de más",
            vec![archivo, suyas, ("autor", None, None, b"1")],
            400,
            "datos_invalidos",
        ),
        (
            "otra extensión",
            vec![nombrado("viajes.xls", TIPO_XLSX), suyas],
            415,
            "tipo_no_admitido",
        ),
        (
            "otro tipo",
            vec![nombrado("viajes.xlsx", "text/csv"), suyas],
            415,
            "tipo_no_admitido",
        ),
        (
            "no es un libro",
            vec![
                ("archivo", Some("viajes.xlsx"), Some(TIPO_XLSX), b"hola"),
                suyas,
            ],
            422,
            "archivo_invalido",
        ),
    ];
    // Otro archivo no llega a leerse al confirmar: ya no es el de la vista.
    for (ruta, version, no_es_libro) in [
        (VISTAS, None, (422, "archivo_invalido")),
        (
            confirmaciones.as_str(),
            vista["version"].as_str(),
            (409, "conflicto"),
        ),
    ] {
        for (nombre, partes, estado, codigo) in &casos {
            let respuesta = enviar(&api, ruta, version, cuerpo_multipart(partes)).await;
            let (estado, codigo) = match *nombre {
                "no es un libro" => no_es_libro,
                _ => (*estado, *codigo),
            };
            assert_eq!(
                (respuesta.estado.as_u16(), respuesta.error().0.as_str()),
                (estado, codigo),
                "{ruta}, {nombre}: {}",
                respuesta.texto
            );
        }
        let mut cortado = cuerpo_multipart(&[archivo, suyas]);
        cortado.truncate(cortado.len() - 40);
        // Más de 26 MiB antes de la primera parte: lo corta el tope del envío.
        let mut relleno = vec![b' '; 27 * 1024 * 1024];
        relleno.extend(b"\r\n");
        relleno.extend(cuerpo_multipart(&[archivo, suyas]));
        for (nombre, cuerpo, estado, codigo) in [
            ("cortado", cortado, 400, "datos_invalidos"),
            ("un envío enorme", relleno, 413, "limite_excedido"),
            ("vacío", Vec::new(), 400, "datos_invalidos"),
        ] {
            let respuesta = enviar(&api, ruta, version, cuerpo).await;
            assert_eq!(
                (respuesta.estado.as_u16(), respuesta.error().0.as_str()),
                (estado, codigo),
                "{ruta}, {nombre}: {}",
                respuesta.texto
            );
        }
        let con_parametros = format!("{ruta}?hoja=Viajes");
        let respuesta = enviar(
            &api,
            &con_parametros,
            version,
            cuerpo_multipart(&[archivo, suyas]),
        )
        .await;
        assert_eq!(respuesta.estado.as_u16(), 400, "{}", respuesta.texto);
        // Sin la clave del intento.
        let respuesta = api
            .multipart(Peticion {
                ruta,
                token: Some(api.token_de(1, true)),
                clave: None,
                version,
                cuerpo: cuerpo_multipart(&[archivo, suyas]),
            })
            .await;
        assert_eq!(respuesta.estado.as_u16(), 400, "{}", respuesta.texto);
        assert!(respuesta.texto.contains("idempotency-key"));
    }
    let sin_version = enviar(
        &api,
        &confirmaciones,
        None,
        cuerpo_multipart(&[archivo, suyas]),
    )
    .await;
    assert_eq!(sin_version.estado.as_u16(), 400, "{}", sin_version.texto);
    assert!(sin_version.texto.contains("if-match"));
    assert_eq!(
        (foto(&pool).await, cuantos(&pool, "import_lotes").await),
        antes
    );
}

#[sqlx::test(migrations = "../db/migrations")]
async fn r8_un_libro_de_varios_mib_cabe_en_las_dos_rutas(pool: PgPool) {
    let api = montar(&pool).await;
    // Un comentario de 6 MiB después de las filas: no es ningún dato. Sin
    // comprimir, el envío pasa del tope de 2 MiB que Axum pone por omisión.
    let opciones = opciones(json!({}));
    let hoja = comun::importar::hoja_numerada(
        &[(1, &comun::importar::encabezados()), (2, &fila(&[]))],
        &format!("<!--{}-->", "x".repeat(6 * 1024 * 1024)),
    );
    let grande = comun::importar::Libro::nuevo(&[("Viajes", hoja)]).bytes_crudos();
    assert!(grande.len() > 6 * 1024 * 1024);
    let vista = previsualizar(&api, &clave(1), &grande, &opciones).await;
    assert_eq!(vista.estado.as_u16(), 200, "{}", vista.texto);
    let confirmada = confirmar(&api, &vista.json(), &clave(2), &grande, &opciones).await;
    assert_eq!(confirmada.estado.as_u16(), 201, "{}", confirmada.texto);
}

/// Con un archivo de la misma persona en curso, otro se rechaza en cualquiera
/// de las rutas.
async fn ocupada(api: &Api, vista: &Value, hoja: &[u8], opciones: &Value) {
    let inspeccion = json!({ "cliente_id": 2 });
    for (ruta, respuesta) in [
        ("hojas", api.inspeccionar(1, hoja, &inspeccion).await),
        (
            "vistas-previas",
            previsualizar(api, &clave(600), hoja, opciones).await,
        ),
        (
            "confirmaciones",
            confirmar(api, vista, &clave(601), hoja, opciones).await,
        ),
    ] {
        assert_eq!(
            respuesta.estado.as_u16(),
            429,
            "{ruta}: {}",
            respuesta.texto
        );
        assert_eq!(respuesta.error().0, "limite");
        assert_eq!(respuesta.cabecera(header::RETRY_AFTER), "30");
    }
}

#[sqlx::test(migrations = "../db/migrations")]
async fn r9_la_plaza_es_una_por_persona_entre_las_tres_rutas(pool: PgPool) {
    let api = montar(&pool).await;
    let (vista, hoja, opciones) = una_vista(&api, 1).await;

    // Cada petición se detiene dentro de su transacción, con la plaza tomada.
    let previa = mientras_espera(
        &pool,
        &format!("envio:1:{}", clave(2)),
        previsualizar(&api, &clave(2), &hoja, &opciones),
        async |_| ocupada(&api, &vista, &hoja, &opciones).await,
    )
    .await;
    assert_eq!(previa.estado.as_u16(), 200, "{}", previa.texto);
    let confirmada = mientras_espera(
        &pool,
        &format!("lote:{}", vista["lote_id"]),
        confirmar(&api, &vista, &clave(3), &hoja, &opciones),
        async |_| ocupada(&api, &vista, &hoja, &opciones).await,
    )
    .await;
    assert_eq!(confirmada.estado.as_u16(), 201, "{}", confirmada.texto);
    // Al terminar queda libre.
    let libre = previsualizar(&api, &clave(4), &hoja, &opciones).await;
    assert_eq!(libre.estado.as_u16(), 200, "{}", libre.texto);
}

#[sqlx::test(migrations = "../db/migrations")]
async fn r2_quien_pierde_el_rol_a_media_petición_recibe_403(pool: PgPool) {
    let api = montar(&pool).await;
    let (vista, hoja, opciones) = una_vista(&api, 1).await;
    let lotes = cuantos(&pool, "import_lotes").await;
    let perdidas = [
        (
            "UPDATE decisiones_rol SET rol = 'monitorista' WHERE usuario_id = 1",
            "UPDATE decisiones_rol SET rol = 'admin' WHERE usuario_id = 1",
        ),
        (
            "UPDATE usuarios SET activo = false WHERE id = 1",
            "UPDATE usuarios SET activo = true WHERE id = 1",
        ),
    ];
    for (perder, recuperar) in perdidas {
        let quitar = async |conexion: &mut sqlx::PgConnection| {
            sqlx::raw_sql(perder).execute(conexion).await.unwrap();
        };
        let previa = mientras_espera(
            &pool,
            &format!("envio:1:{}", clave(2)),
            previsualizar(&api, &clave(2), &hoja, &opciones),
            quitar,
        )
        .await;
        assert_eq!(previa.estado.as_u16(), 403, "{perder}: {}", previa.texto);
        ejecutar(&pool, recuperar).await;
        // Al confirmar, en el bloqueo del lote y en el de la unidad, ya con la
        // vista leída.
        for recurso in [
            format!("lote:{}", vista["lote_id"]),
            "unidad:201".to_owned(),
        ] {
            let confirmada = mientras_espera(
                &pool,
                &recurso,
                confirmar(&api, &vista, &clave(3), &hoja, &opciones),
                quitar,
            )
            .await;
            assert_eq!(
                confirmada.estado.as_u16(),
                403,
                "{perder}, {recurso}: {}",
                confirmada.texto
            );
            ejecutar(&pool, recuperar).await;
        }
    }
    assert_eq!(cuantos(&pool, "import_lotes").await, lotes);
    assert_eq!(cuantos(&pool, "viajes").await, 0);
    // La vista sigue sirviendo.
    let confirmada = confirmar(&api, &vista, &clave(3), &hoja, &opciones).await;
    assert_eq!(confirmada.estado.as_u16(), 201, "{}", confirmada.texto);
}

#[sqlx::test(migrations = "../db/migrations")]
async fn r15_la_misma_clave_contra_otra_vista_del_mismo_libro_es_409(pool: PgPool) {
    let api = montar(&pool).await;
    let (una, hoja, opciones) = una_vista(&api, 1).await;
    let (otra, _, _) = una_vista(&api, 2).await;
    assert_ne!(una["lote_id"], otra["lote_id"]);
    // El mismo contenido da la misma versión: lo que las distingue es el lote.
    assert_eq!(una["version"], otra["version"]);

    let primera = confirmar(&api, &una, &clave(3), &hoja, &opciones).await;
    assert_eq!(primera.estado.as_u16(), 201, "{}", primera.texto);
    let segunda = confirmar(&api, &otra, &clave(3), &hoja, &opciones).await;
    assert_eq!(segunda.estado.as_u16(), 409, "{}", segunda.texto);
    assert_eq!(cuantos(&pool, "viajes").await, 1);
}

/// Planificar y confirmar el mismo horario, en los dos órdenes. Toman los
/// bloqueos por el mismo camino: nadie se traba y quien llega después recibe
/// su conflicto, no un error del servidor.
#[sqlx::test(migrations = "../db/migrations")]
async fn r15_planificar_y_confirmar_a_la_vez(pool: PgPool) {
    let api = montar(&pool).await;
    let opciones = opciones(json!({}));
    for (posicion, dia) in (0_u32..).zip(["2026-12-17", "2026-12-19"]) {
        // Dos viajes de dos unidades: los bloqueos del libro son varios.
        let folios = [format!("JUAN-{posicion}"), format!("ANA-{posicion}")];
        let el_dia = [("fecha_inicio", dia)];
        let hoja = libro(&[
            fila(&[[("folio", folios[0].as_str())], el_dia].concat()),
            fila(&[de_ana(&folios[1]).as_slice(), &el_dia].concat()),
        ]);
        let vista = previsualizar(&api, &clave(10 + posicion), &hoja, &opciones).await;
        assert_eq!(vista.estado.as_u16(), 200, "{}", vista.texto);
        let vista = vista.json();
        let clave = clave(20 + posicion);
        let confirmacion = confirmar(&api, &vista, &clave, &hoja, &opciones);
        let (unidad, operador) = [(UNIDAD, JUAN), (OTRA_UNIDAD, ANA)][posicion as usize];
        let alta = viaje(
            &format!("PORTAL-{posicion}"),
            unidad,
            operador,
            vec![jornada(dia)],
        );
        let planificar = mandar(&api, Envio::alta("viajes", alta).como(5));
        let recurso = format!("unidad:{unidad}");
        let (confirmada, planificada) = if posicion == 0 {
            a_la_vez(&pool, &recurso, confirmacion, planificar).await
        } else {
            let (planificada, confirmada) =
                a_la_vez(&pool, &recurso, planificar, confirmacion).await;
            (confirmada, planificada)
        };
        let estados = (confirmada.estado.as_u16(), planificada.estado.as_u16());
        if posicion == 0 {
            assert_eq!(estados, (201, 409), "{}", planificada.texto);
            assert_eq!(planificada.error().0, "empalme");
        } else {
            assert_eq!(estados, (409, 201), "{}", confirmada.texto);
            assert_eq!(confirmada.error().0, "conflicto");
        }
    }
    // Los dos del primer libro y el de la segunda planificación.
    assert_eq!(cuantos(&pool, "viajes").await, 3);
}

/// Dos instancias de la API no comparten la plaza: la base las pone en fila.
#[sqlx::test(migrations = "../db/migrations")]
async fn r15_la_misma_clave_en_dos_instancias_aplica_una_vez(pool: PgPool) {
    let (una, otra) = (montar(&pool).await, api_a_las(&pool, AHORA).await);
    let (vista, hoja, opciones) = una_vista(&una, 1).await;
    let clave = clave(2);
    let (a, b) = a_la_vez(
        &pool,
        &format!("envio:1:{clave}"),
        confirmar(&una, &vista, &clave, &hoja, &opciones),
        confirmar(&otra, &vista, &clave, &hoja, &opciones),
    )
    .await;
    assert_eq!(a.estado.as_u16(), 201, "{}", a.texto);
    assert_eq!(b.estado.as_u16(), 201, "{}", b.texto);
    assert_eq!(a.json(), b.json());
    assert_eq!(cuantos(&pool, "viajes").await, 1);
    assert_eq!(cuantos(&pool, "despachos").await, 1);
}

/// Dos personas importan a la vez una unidad que el cliente no tenía.
#[sqlx::test(migrations = "../db/migrations")]
async fn r15_dos_personas_no_crean_dos_veces_la_misma_unidad(pool: PgPool) {
    let api = montar(&pool).await;
    ejecutar(
        &pool,
        "INSERT INTO usuarios (id, email, password_hash, nombre, role) \
           VALUES (6, 'admin2@example.com', 'x', 'Segundo Admin', 'admin'); \
         INSERT INTO decisiones_rol (usuario_id, rol, rol_legacy_al_decidir, decidido_por) \
           VALUES (6, 'admin', 'admin', 'Prueba'); \
         INSERT INTO vinculos_clerk (usuario_id, clerk_user_id) VALUES (6, 'user_escenario6');",
    )
    .await;
    let opciones = opciones(json!({}));
    let de = |folio, economico| {
        libro(&[fila(&[
            ("folio", folio),
            ("unidad", economico),
            ("operador", "Luis Mora"),
        ])])
    };
    let (suya, ajena) = (de("IMP-1", "B-300"), de("IMP-2", " b-300"));
    let vista = previsualizar(&api, &clave(1), &suya, &opciones).await;
    let otra = previsualizar_como(&api, 6, &clave(2), &ajena, &opciones).await;
    assert_eq!(otra.estado.as_u16(), 200, "{}", otra.texto);
    let (vista, otra) = (vista.json(), otra.json());
    let (claves, operador) = ((clave(3), clave(4)), "operador:23");
    let (a, b) = a_la_vez(
        &pool,
        operador,
        confirmar(&api, &vista, &claves.0, &suya, &opciones),
        confirmar_como(&api, 6, &otra, &claves.1, &ajena, &opciones),
    )
    .await;
    assert_eq!(a.estado.as_u16(), 201, "{}", a.texto);
    assert_eq!(b.estado.as_u16(), 409, "{}", b.texto);
    assert_eq!(b.error().0, "conflicto");
    // Las cuatro del escenario más la nueva.
    assert_eq!(cuantos(&pool, "unidades").await, 5 + 1);
    assert_eq!(cuantos(&pool, "viajes").await, 1);
}

/// Lo que la vista usó y cambió después, aunque no sea un error: hay que
/// volver a validar.
#[sqlx::test(migrations = "../db/migrations")]
async fn r15_cualquier_cambio_desde_la_vista_pide_otra(pool: PgPool) {
    let api = montar(&pool).await;
    heredado(
        &pool,
        90,
        ("IMP-9", UNIDAD),
        ("2026-12-19", Some("2026-12-19")),
        &[jornada("2026-12-19")],
        None,
    )
    .await;
    ejecutar(
        &pool,
        "INSERT INTO viajes (id, cliente_id, unidad_id, folio, fecha_inicio, eliminado_at) \
           VALUES (91, 2, 202, 'IMP-1', '2026-12-28', now()); \
         INSERT INTO import_plantillas_excel (id, cliente_id, nombre, encabezados_json, mapeo_json) \
           VALUES (7, 2, 'Semanal', '[]', '{}'), (8, 1, 'De otro cliente', '[]', '{}');",
    )
    .await;
    let version: String = sqlx::query_scalar(
        "SELECT encode(sha256(record_send(p)), 'hex') FROM import_plantillas_excel p WHERE id = 7",
    )
    .fetch_one(&pool)
    .await
    .unwrap();
    let con_plantilla = |id: i64, version: &str| {
        opciones(json!({ "plantilla_id": id, "version_plantilla": version }))
    };
    let hoja = libro(&[
        fila(&[]),
        // Un tramo más para un viaje planificado.
        fila(&[
            ("folio", "IMP-9"),
            ("fecha_inicio", "2026-12-19"),
            ("tramo_numero", "2"),
            ("salida_patio", "19:00"),
            ("cita_carga", "20:00"),
            ("salida_carga", "21:00"),
            ("descarga_programada", "22:00"),
        ]),
    ]);

    // La plantilla tiene que ser del cliente y la que se leyó.
    let ajena = previsualizar(&api, &clave(1), &hoja, &con_plantilla(8, &version)).await;
    assert_eq!(ajena.estado.as_u16(), 404, "{}", ajena.texto);
    assert_eq!(ajena.error().1, "No encontramos esa plantilla.");
    let vieja = previsualizar(&api, &clave(2), &hoja, &con_plantilla(7, "otra")).await;
    assert_eq!(vieja.estado.as_u16(), 409, "{}", vieja.texto);

    let usadas = con_plantilla(7, &version);
    let cambios = [
        "UPDATE unidades SET telefonos = telefonos || ' ' WHERE id = 201",
        "UPDATE operadores SET telefonos = '1' WHERE id = 21",
        "UPDATE viajes SET notas = 'otra' WHERE id = 90",
        // El viaje que estaba en la papelera vuelve, con su folio.
        "UPDATE viajes SET eliminado_at = NULL WHERE id = 91",
        "UPDATE import_plantillas_excel SET encabezados_json = '[\"Folio\"]' WHERE id = 7",
    ];
    for (numero, cambio) in (0_u32..).zip(cambios) {
        let vista = previsualizar(&api, &clave(10 + numero), &hoja, &usadas).await;
        assert_eq!(vista.estado.as_u16(), 200, "{cambio}: {}", vista.texto);
        let vista = vista.json();
        assert_eq!(vista["totales"]["nuevas"], 2, "{cambio}: {vista}");
        // El cambio llega con la confirmación ya empezada: la plantilla se
        // vuelve a leer tras el turno del lote; lo demás, tras el último bloqueo.
        let espera = if numero == 4 {
            format!("lote:{}", vista["lote_id"])
        } else {
            "viaje:90".to_owned()
        };
        let confirmada = mientras_espera(
            &pool,
            &espera,
            confirmar(&api, &vista, &clave(20 + numero), &hoja, &usadas),
            async |conexion| {
                sqlx::raw_sql(cambio).execute(conexion).await.unwrap();
            },
        )
        .await;
        assert_eq!(
            confirmada.estado.as_u16(),
            409,
            "{cambio}: {}",
            confirmada.texto
        );
        assert_eq!(confirmada.error().0, "conflicto");
        if numero == 3 {
            ejecutar(
                &pool,
                "UPDATE viajes SET eliminado_at = now() WHERE id = 91",
            )
            .await;
        }
    }
}

/// Las altas de una importación no se anuncian como planificaciones del
/// cliente; las del portal, sí.
#[sqlx::test(migrations = "../db/migrations")]
async fn r16_el_detector_de_planificaciones_no_ve_la_importación(pool: PgPool) {
    let api = montar(&pool).await;
    ejecutar(
        &pool,
        "INSERT INTO notificaciones_estado (clave, valor) \
         VALUES ('planificacion_baseline_viaje_id', 0)",
    )
    .await;
    let (vista, hoja, opciones) = una_vista(&api, 1).await;
    let confirmada = confirmar(&api, &vista, &clave(2), &hoja, &opciones).await;
    assert_eq!(confirmada.estado.as_u16(), 201, "{}", confirmada.texto);
    let detectar = async || {
        detectar_planificaciones(&pool, std::time::SystemTime::now())
            .await
            .unwrap()
    };
    assert_eq!(detectar().await, 0);
    let alta = viaje("PORTAL-1", OTRA_UNIDAD, ANA, vec![jornada("2026-12-18")]);
    let planificada = mandar(&api, Envio::alta("viajes", alta).como(5)).await;
    assert_eq!(planificada.estado.as_u16(), 201, "{}", planificada.texto);
    assert_eq!(detectar().await, 1);
}

/// El último evento del lote o el recibo fallan después de dar de alta la
/// unidad, el viaje, el tramo, su despacho y su ruta: no queda nada.
#[sqlx::test(migrations = "../db/migrations")]
async fn r5_r16_si_falla_lo_último_la_confirmación_no_deja_nada(pool: PgPool) {
    let api = montar(&pool).await;
    let opciones = opciones(json!({}));
    let hoja = libro(&[fila(&[("unidad", "B-300"), ("operador", "Luis Mora")])]);
    let vista = previsualizar(&api, &clave(1), &hoja, &opciones).await;
    assert_eq!(vista.estado.as_u16(), 200, "{}", vista.texto);
    let vista = vista.json();
    let antes = (foto(&pool).await, cuantos(&pool, "import_lotes").await);
    ejecutar(
        &pool,
        "CREATE FUNCTION prueba_fallo() RETURNS trigger LANGUAGE plpgsql AS \
           $$ BEGIN RAISE EXCEPTION 'fallo de prueba'; END $$",
    )
    .await;
    for (tabla, cuando) in [
        ("bitacora_eventos", "NEW.accion = 'lote_importado'"),
        ("recibos_escritura", "true"),
    ] {
        let disparador = format!(
            "CREATE TRIGGER prueba_fallo BEFORE INSERT ON {tabla} \
             FOR EACH ROW WHEN ({cuando}) EXECUTE FUNCTION prueba_fallo()"
        );
        sqlx::raw_sql(sqlx::AssertSqlSafe(disparador))
            .execute(&pool)
            .await
            .unwrap();
        let fallida = confirmar(&api, &vista, &clave(2), &hoja, &opciones).await;
        assert_eq!(fallida.estado.as_u16(), 500, "{tabla}: {}", fallida.texto);
        assert_eq!(fallida.error().0, "error_interno");
        assert_eq!(
            (foto(&pool).await, cuantos(&pool, "import_lotes").await),
            antes,
            "{tabla}"
        );
        let quitar = format!("DROP TRIGGER prueba_fallo ON {tabla}");
        sqlx::raw_sql(sqlx::AssertSqlSafe(quitar))
            .execute(&pool)
            .await
            .unwrap();
    }
    // La misma clave y la misma vista sirven para volver a intentarlo.
    let confirmada = confirmar(&api, &vista, &clave(2), &hoja, &opciones).await;
    assert_eq!(confirmada.estado.as_u16(), 201, "{}", confirmada.texto);
    assert_eq!(cuantos(&pool, "unidades").await, 5 + 1);
}

/// El recibo se mira antes que lo demás: retirar la plantilla o el cliente no
/// cambia la respuesta de algo que ya se aplicó.
#[sqlx::test(migrations = "../db/migrations")]
async fn r6_repetir_lo_ya_confirmado_responde_igual_aunque_se_retire_lo_que_usó(pool: PgPool) {
    let api = montar(&pool).await;
    let version: String = sqlx::query_scalar(
        "INSERT INTO import_plantillas_excel AS p (cliente_id, nombre, encabezados_json, mapeo_json) \
         VALUES (2, 'Semanal', '[]', '{}') RETURNING encode(sha256(record_send(p)), 'hex')",
    )
    .fetch_one(&pool)
    .await
    .unwrap();
    let plantilla: i64 = sqlx::query_scalar("SELECT max(id) FROM import_plantillas_excel")
        .fetch_one(&pool)
        .await
        .unwrap();
    let opciones = opciones(json!({ "plantilla_id": plantilla, "version_plantilla": version }));
    let hoja = libro(&[fila(&[])]);
    let vista = previsualizar(&api, &clave(1), &hoja, &opciones).await;
    assert_eq!(vista.estado.as_u16(), 200, "{}", vista.texto);
    let vista = vista.json();
    let confirmada = confirmar(&api, &vista, &clave(2), &hoja, &opciones).await;
    assert_eq!(confirmada.estado.as_u16(), 201, "{}", confirmada.texto);
    let antes = foto(&pool).await;

    ejecutar(
        &pool,
        "UPDATE import_plantillas_excel SET activo = false; \
         UPDATE clientes SET activo = false WHERE id = 2",
    )
    .await;
    let repetida = confirmar(&api, &vista, &clave(2), &hoja, &opciones).await;
    assert_eq!(repetida.estado.as_u16(), 201, "{}", repetida.texto);
    assert_eq!(repetida.json(), confirmada.json());
    assert_eq!(foto(&pool).await, antes);
}
