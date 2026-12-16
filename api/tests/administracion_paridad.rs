//! Paridad con `src/admin/*.php` (migracion-administracion, «Paridad
//! funcional»). Las expectativas salen de las fotografías del PHP. Cada
//! diferencia deliberada está escrita aquí con su requisito, y la tabla de
//! mapeo vive en docs/api-v2.md.

#![allow(clippy::unwrap_used, clippy::expect_used)]

mod comun;

use axum::http::Method;
use comun::administracion::{
    CLIENTES, COMBINADA, Con, RESUMEN, USUARIOS, enviar_crudo, ficha, preparar, sql,
};
use comun::inventario;
use comun::lectura::{ADMIN, Api, EDITOR_BAJIO, LECTOR_BAJIO};
use serde_json::{Value, json};
use sqlx::PgPool;

fn foto(carpeta: &str, archivo: &str) -> Value {
    let ruta = inventario::raiz()
        .join("api/tests/fixtures")
        .join(carpeta)
        .join(archivo);
    serde_json::from_slice(&std::fs::read(&ruta).unwrap_or_else(|e| panic!("{ruta:?}: {e}")))
        .unwrap()
}

/// La fecha del PHP, en hora de México sin zona, como instante RFC 3339.
fn instante(fecha: &Value) -> Value {
    json!(format!(
        "{}-06:00",
        fecha.as_str().unwrap().replace(' ', "T")
    ))
}

fn activo(valor: &Value) -> Value {
    json!(valor == 1)
}

/// El rol efectivo de la decisión de prueba de cada cuenta del escenario. El
/// PHP mostraba `usuarios.role` (R3, R4).
fn rol_efectivo(id: &Value) -> Value {
    match id.as_i64().unwrap() {
        1 => json!("admin"),
        2 => json!("monitorista"),
        3 | 4 => json!("cliente_lector"),
        5 => json!("cliente_editor"),
        // Un lector sin clientes y una cuenta inactiva no tienen rol efectivo.
        6 | 7 => Value::Null,
        otro => panic!("cuenta {otro} sin rol de prueba"),
    }
}

/// Deja solo `campos`, en una lista de objetos.
fn recortar(filas: &Value, campos: &[&str]) -> Vec<Value> {
    filas
        .as_array()
        .unwrap()
        .iter()
        .map(|fila| {
            campos
                .iter()
                .map(|campo| ((*campo).to_owned(), fila[*campo].clone()))
                .collect::<serde_json::Map<_, _>>()
                .into()
        })
        .collect()
}

#[sqlx::test(migrator = "tracker_api::db::MIGRATOR")]
async fn r2_r3_r4_los_tres_get_coinciden_con_sus_fotografias(pool: PgPool) {
    let api = preparar(&pool).await;
    // La cuenta 8 es de las pruebas de aislamiento, no del escenario del PHP.
    sql(&pool, "DELETE FROM usuarios WHERE id = 8").await;

    for (recurso, ruta) in [
        ("clientes", CLIENTES),
        ("usuarios", USUARIOS),
        ("resumen", RESUMEN),
    ] {
        let carpeta = format!("paridad/bitacora/src/admin/{recurso}/GET");
        for (caso, usuario) in [
            ("lector-un-cliente", LECTOR_BAJIO),
            ("editor-un-cliente", EDITOR_BAJIO),
        ] {
            let php = foto(&carpeta, &format!("{caso}.json"));
            let r = api.get(ruta, usuario).await;
            assert_eq!(
                php["respuesta"]["estado"],
                r.estado.as_u16(),
                "{ruta} {caso}"
            );
        }
        let php = foto(&carpeta, "sin-sesion.json");
        let r = api.pedir(Method::GET, ruta, None).await;
        assert_eq!(php["respuesta"]["estado"], r.estado.as_u16(), "{ruta}");
    }

    let php = foto("paridad/bitacora/src/admin/clientes/GET", "admin.json");
    let esperado: Vec<Value> = php["respuesta"]["cuerpo"]["data"]
        .as_array()
        .unwrap()
        .iter()
        .map(|c| {
            json!({"id": c["id"], "nombre": c["nombre"], "slug": c["slug"],
                   "activo": activo(&c["activo"]), "created_at": instante(&c["created_at"]),
                   "unidades_activas": c["total_unidades"],
                   "usuarios_asignados": c["total_usuarios"]})
        })
        .collect();
    let campos = [
        "id",
        "nombre",
        "slug",
        "activo",
        "created_at",
        "unidades_activas",
        "usuarios_asignados",
    ];
    let cuerpo = api.ok(CLIENTES, ADMIN).await;
    assert_eq!(recortar(&cuerpo["clientes"], &campos), esperado);

    let cuenta = |c: &Value| {
        json!({"id": c["id"], "nombre": c["nombre"], "correo": c["email"],
               "activo": activo(&c["activo"]), "created_at": instante(&c["created_at"]),
               "rol": rol_efectivo(&c["id"])})
    };
    let campos = ["id", "nombre", "correo", "activo", "created_at", "rol"];
    let php = foto("paridad/bitacora/src/admin/usuarios/GET", "admin.json");
    let php = php["respuesta"]["cuerpo"]["data"].as_array().unwrap();
    let cuerpo = api.ok(USUARIOS, ADMIN).await;
    assert_eq!(
        recortar(&cuerpo["usuarios"], &campos),
        php.iter().map(cuenta).collect::<Vec<_>>()
    );
    // Los clientes pasan de nombres unidos a objetos. Las pestañas (`tabs`)
    // del PHP no existen en la app nueva.
    for (c, fila) in php.iter().zip(cuerpo["usuarios"].as_array().unwrap()) {
        let nombres: Vec<&Value> = fila["clientes"]
            .as_array()
            .unwrap()
            .iter()
            .map(|c| &c["nombre"])
            .collect();
        assert_eq!(json!(nombres), c["clientes"], "{}", c["id"]);
    }

    let php = foto("paridad/bitacora/src/admin/resumen/GET", "admin.json");
    let php = &php["respuesta"]["cuerpo"]["data"];
    let recientes: Vec<Value> = php["ultimosClientes"]
        .as_array()
        .unwrap()
        .iter()
        .map(|c| {
            json!({"id": c["id"], "nombre": c["nombre"], "activo": activo(&c["activo"]),
                   "created_at": instante(&c["created_at"])})
        })
        .collect();
    let cuentas: Vec<Value> = php["ultimosUsuarios"]
        .as_array()
        .unwrap()
        .iter()
        .map(cuenta)
        .collect();
    assert_eq!(
        api.ok(RESUMEN, ADMIN).await,
        json!({"clientes_activos": php["clientesActivos"],
               "usuarios_activos": php["usuariosActivos"],
               "unidades_activas": php["unidadesActivas"],
               "despachos_hoy": php["despachosHoy"],
               "clientes_recientes": recientes, "usuarios_recientes": cuentas,
               "escritura_nativa": true})
    );
}

// ── Escrituras ──────────────────────────────────────────────────────────

/// Qué queda guardado después de repetir un caso del PHP en la API.
#[derive(PartialEq)]
enum Efecto {
    /// Lo mismo que dejó el PHP.
    Igual,
    /// Lo que había antes: el PHP escribía y la API lo rechaza.
    Ninguno,
}

struct Traduccion {
    metodo: Method,
    ruta: String,
    cuerpo: Value,
    estado: u16,
    codigo: Option<&'static str>,
    efecto: Efecto,
}

fn rol_nuevo(role: &Value) -> Value {
    match role.as_str().unwrap() {
        "lector" => json!("cliente_lector"),
        "editor" => json!("cliente_editor"),
        otro => json!(otro),
    }
}

/// Cada caso grabado y lo que hace la API con él. Un caso sin traducir falla.
fn traducir(recurso: &str, caso: &str, enviado: &Value) -> Traduccion {
    let alta = |ruta: &str, cuerpo, estado, codigo, efecto| Traduccion {
        metodo: Method::POST,
        ruta: ruta.to_owned(),
        cuerpo,
        estado,
        codigo,
        efecto,
    };
    let cambio = |ruta: &str, id: &Value, cuerpo, estado, codigo| Traduccion {
        metodo: Method::PATCH,
        ruta: format!("{ruta}/{id}"),
        cuerpo,
        estado,
        codigo,
        efecto: Efecto::Igual,
    };
    let (estado_de_acceso, codigo_de_acceso) = match caso {
        "lector-un-cliente" => (403, "sin_permiso"),
        "sin-sesion" => (401, "sin_sesion"),
        _ => (0, ""),
    };
    match recurso {
        "clientes" => {
            let nombre = json!({"nombre": enviado["nombre"]});
            match caso {
                "admin-alta" | "admin-alta-slug-repetido" => {
                    alta(CLIENTES, nombre, 201, None, Efecto::Igual)
                }
                "admin-nombre-vacio" => alta(
                    CLIENTES,
                    nombre,
                    400,
                    Some("datos_invalidos"),
                    Efecto::Igual,
                ),
                // R5: el PHP reactivaba el cliente existente.
                "admin-alta-nombre-repetido" => alta(
                    CLIENTES,
                    nombre,
                    409,
                    Some("cliente_ya_existe"),
                    Efecto::Ninguno,
                ),
                "admin-renombrar" => cambio(CLIENTES, &enviado["id"], nombre, 200, None),
                "admin-desactivar" => cambio(
                    CLIENTES,
                    &enviado["id"],
                    json!({"activo": enviado["activo"]}),
                    200,
                    None,
                ),
                // R6: el PHP contestaba 200 sin haber cambiado nada.
                "admin-id-ausente" => {
                    cambio(CLIENTES, &enviado["id"], nombre, 404, Some("no_encontrado"))
                }
                "lector-un-cliente" | "sin-sesion" => alta(
                    CLIENTES,
                    nombre,
                    estado_de_acceso,
                    Some(codigo_de_acceso),
                    Efecto::Igual,
                ),
                _ => panic!("clientes: falta traducir {caso}"),
            }
        }
        "usuarios" => {
            let cuerpo = json!({"nombre": enviado["nombre"], "correo": enviado["email"],
                "rol": rol_nuevo(&enviado["role"]),
                "cliente_ids": enviado.get("clienteIds").cloned().unwrap_or(json!([]))});
            match caso {
                "admin-alta" => alta(USUARIOS, cuerpo, 201, None, Efecto::Igual),
                // R7: el PHP guardaba la cuenta y descartaba el id ausente.
                "admin-alta-cliente-inexistente" => alta(
                    USUARIOS,
                    cuerpo,
                    400,
                    Some("datos_invalidos"),
                    Efecto::Ninguno,
                ),
                // R7: el PHP sobrescribía la cuenta que ya tenía ese correo.
                "admin-correo-repetido" => alta(
                    USUARIOS,
                    cuerpo,
                    409,
                    Some("correo_ya_registrado"),
                    Efecto::Ninguno,
                ),
                // El catálogo de roles es otro: aquí lo inválido es un rol
                // legacy, que nunca se vuelve una decisión (R9).
                "admin-rol-invalido" => {
                    let mut cuerpo = cuerpo;
                    cuerpo["rol"] = json!("editor");
                    alta(
                        USUARIOS,
                        cuerpo,
                        400,
                        Some("datos_invalidos"),
                        Efecto::Igual,
                    )
                }
                "admin-desactivar" => cambio(
                    USUARIOS,
                    &json!(LECTOR_BAJIO),
                    json!({"activo": enviado["activo"]}),
                    200,
                    None,
                ),
                "lector-un-cliente" | "sin-sesion" => alta(
                    USUARIOS,
                    cuerpo,
                    estado_de_acceso,
                    Some(codigo_de_acceso),
                    Efecto::Igual,
                ),
                _ => panic!("usuarios: falta traducir {caso}"),
            }
        }
        "cliente_usuario" => {
            let cuerpo = json!({"cliente_nombre": enviado["clienteNombre"],
                "nombre": enviado["usuarioNombre"], "correo": enviado["email"],
                "rol": rol_nuevo(&enviado["role"])});
            match caso {
                "admin-alta" => alta(COMBINADA, cuerpo, 201, None, Efecto::Igual),
                "admin-correo-invalido" => alta(
                    COMBINADA,
                    cuerpo,
                    400,
                    Some("datos_invalidos"),
                    Efecto::Igual,
                ),
                // R10: el PHP reactivaba el cliente por su nombre.
                "admin-cliente-inactivo" => alta(
                    COMBINADA,
                    cuerpo,
                    409,
                    Some("cliente_ya_existe"),
                    Efecto::Ninguno,
                ),
                // R10: el PHP creaba el cliente y sobrescribía la cuenta.
                "admin-correo-repetido" => alta(
                    COMBINADA,
                    cuerpo,
                    409,
                    Some("correo_ya_registrado"),
                    Efecto::Ninguno,
                ),
                "lector-un-cliente" | "sin-sesion" => alta(
                    COMBINADA,
                    cuerpo,
                    estado_de_acceso,
                    Some(codigo_de_acceso),
                    Efecto::Igual,
                ),
                _ => panic!("cliente_usuario: falta traducir {caso}"),
            }
        }
        _ => panic!("falta traducir {recurso}"),
    }
}

/// Las tablas de la fotografía en la forma de PostgreSQL. Las fechas no se
/// comparan: la API usa la hora de la base. Una cuenta nueva guarda
/// `role = editor` como valor de compatibilidad, y el rol pedido va en su
/// decisión (design, «Identidad»).
fn tablas_del_php(foto: &Value) -> Value {
    let filas = |tabla: &str, columnas: &[&str]| -> Vec<Value> {
        let mut filas = recortar(&foto[tabla], columnas);
        for fila in &mut filas {
            for bandera in ["activo", "permite_viajes_simultaneos"] {
                if fila.get(bandera).is_some() {
                    fila[bandera] = activo(&fila[bandera]);
                }
            }
            if tabla == "usuarios" && fila["id"].as_i64().unwrap() > 7 {
                fila["role"] = json!("editor");
            }
        }
        filas.sort_by_key(ToString::to_string);
        filas
    };
    let mut tablas = json!({});
    for (tabla, columnas) in TABLAS {
        if foto.get(tabla).is_some() {
            tablas[tabla] = json!(filas(tabla, columnas));
        }
    }
    tablas
}

const TABLAS: [(&str, &[&str]); 3] = [
    (
        "clientes",
        &[
            "id",
            "nombre",
            "slug",
            "activo",
            "permite_viajes_simultaneos",
        ],
    ),
    ("usuarios", &["id", "email", "nombre", "role", "activo"]),
    ("usuario_clientes", &["usuario_id", "cliente_id"]),
];

async fn tablas_de_postgres(pool: &PgPool, comparadas: &Value) -> Value {
    let texto: String = sqlx::query_scalar(
        "SELECT jsonb_build_object( \
             'clientes', (SELECT jsonb_agg(jsonb_build_object('id', id, 'nombre', nombre, 'slug', slug, \
                 'activo', activo, 'permite_viajes_simultaneos', permite_viajes_simultaneos)) FROM clientes), \
             'usuarios', (SELECT jsonb_agg(jsonb_build_object('id', id, 'email', email, 'nombre', nombre, \
                 'role', role, 'activo', activo)) FROM usuarios), \
             'usuario_clientes', (SELECT jsonb_agg(jsonb_build_object('usuario_id', usuario_id, \
                 'cliente_id', cliente_id)) FROM usuario_clientes))::text",
    )
    .fetch_one(pool)
    .await
    .unwrap();
    let mut tablas: Value = serde_json::from_str(&texto).unwrap();
    for (tabla, _) in TABLAS {
        if comparadas.get(tabla).is_none() {
            tablas.as_object_mut().unwrap().remove(tabla);
            continue;
        }
        tablas[tabla]
            .as_array_mut()
            .unwrap()
            .sort_by_key(ToString::to_string);
    }
    tablas
}

/// Vuelve al estado del escenario, con las secuencias del PHP.
async fn restaurar(pool: &PgPool) {
    sql(
        pool,
        "DELETE FROM usuarios WHERE id > 7; DELETE FROM decisiones_rol WHERE usuario_id > 7; \
         DELETE FROM clientes WHERE id > 3; \
         UPDATE clientes c SET nombre = p.nombre, activo = p.activo \
           FROM previo_clientes p WHERE p.id = c.id; \
         UPDATE usuarios u SET nombre = p.nombre, activo = p.activo \
           FROM previo_usuarios p WHERE p.id = u.id; \
         DELETE FROM usuario_clientes; \
         INSERT INTO usuario_clientes SELECT * FROM previo_usuario_clientes; \
         SELECT setval(pg_get_serial_sequence('usuarios', 'id'), 7), \
                setval(pg_get_serial_sequence('clientes', 'id'), 3);",
    )
    .await;
}

async fn repetir(api: &Api, pool: &PgPool, recurso: &str, archivo: &str, n: u32) {
    let php = foto(
        &format!("escrituras/bitacora/src/admin/{recurso}/POST"),
        archivo,
    );
    let caso = php["caso"].as_str().unwrap();
    let t = traducir(recurso, caso, &php["solicitud"]["cuerpo"]);
    restaurar(pool).await;

    let mut version = "0".repeat(64);
    let con = if t.metodo == Method::POST {
        Con::Clave(n)
    } else {
        let (catalogo, id) = t.ruta.rsplit_once('/').unwrap();
        if t.estado == 200 {
            version = ficha(api, catalogo, id.parse().unwrap()).await["version"]
                .as_str()
                .unwrap()
                .to_owned();
        }
        Con::Version(&version)
    };
    let cuerpo = t.cuerpo.to_string();
    let r = match php["solicitud"]["usuario"].as_str() {
        None => api.pedir(t.metodo, &t.ruta, None).await,
        Some("admin") => enviar_crudo(api, ADMIN, t.metodo, &t.ruta, con, cuerpo).await,
        Some("lector-un-cliente") => {
            enviar_crudo(api, LECTOR_BAJIO, t.metodo, &t.ruta, con, cuerpo).await
        }
        Some(otro) => panic!("{recurso} {caso}: usuario {otro}"),
    };
    assert_eq!(r.estado, t.estado, "{recurso} {caso}: {}", r.texto);
    if let Some(codigo) = t.codigo {
        assert_eq!(r.error().0, codigo, "{recurso} {caso}");
    }
    // Lo que el PHP contestó con un error también lo es aquí, y al revés
    // solo en las diferencias declaradas.
    let php_bien = php["respuesta"]["estado"] == 200;
    if !php_bien {
        assert_eq!(php["respuesta"]["estado"], t.estado, "{recurso} {caso}");
    }
    let momento = if t.efecto == Efecto::Igual && php.get("despues").is_some() {
        "despues"
    } else {
        "antes"
    };
    if let Some(tablas) = php.get(momento) {
        let esperado = tablas_del_php(tablas);
        assert_eq!(
            tablas_de_postgres(pool, &esperado).await,
            esperado,
            "{recurso} {caso}"
        );
    }
}

#[sqlx::test(migrator = "tracker_api::db::MIGRATOR")]
async fn r5_r6_r7_r10_r12_las_tres_escrituras_dejan_lo_del_php_o_su_diferencia_declarada(
    pool: PgPool,
) {
    let api = preparar(&pool).await;
    sql(
        &pool,
        "DELETE FROM usuarios WHERE id = 8; \
         CREATE TABLE previo_clientes AS SELECT * FROM clientes; \
         CREATE TABLE previo_usuarios AS SELECT * FROM usuarios; \
         CREATE TABLE previo_usuario_clientes AS SELECT * FROM usuario_clientes;",
    )
    .await;
    let mut n = 0;
    for recurso in ["clientes", "usuarios", "cliente_usuario"] {
        let carpeta = inventario::raiz()
            .join("api/tests/fixtures/escrituras/bitacora/src/admin")
            .join(recurso)
            .join("POST");
        let mut archivos: Vec<String> = std::fs::read_dir(carpeta)
            .unwrap()
            .map(|e| e.unwrap().file_name().into_string().unwrap())
            .collect();
        archivos.sort();
        for archivo in archivos {
            n += 1;
            repetir(&api, &pool, recurso, &archivo, n).await;
        }
    }
    assert_eq!(n, 22, "todos los casos grabados");
}
