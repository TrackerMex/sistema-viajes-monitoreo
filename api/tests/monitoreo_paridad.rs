//! R43 de migracion-escritura-monitoreo (design §9): las cuatro lecturas de
//! la 13 contra sus fotografías actuales (4 + 7 + 4 + 4), con las
//! diferencias aprobadas aplicadas de forma explícita. Las expectativas
//! vienen de las fotos PHP y del escenario, nunca de las tablas.
//!
//! Mapeo y diferencias aprobadas (design §2, §3 y R26/R33):
//!
//! - **Contar** (`contar_solicitudes_edicion`, PHP-B) no tiene ruta propia
//!   en v2: su total es `resumen.por_atender` de la bandeja sin filtros.
//!   Los 403 del PHP («requiere rol administrador» / «sin permisos») son
//!   `sin_permiso` y el 401 es `sin_sesion` en la API nueva.
//! - **Bandeja** (`listar_solicitudes_edicion`, PHP-B, solo admin): la foto
//!   trae `campos[]` por campo; v2 lo reparte en `campos_solicitados`
//!   (= `valor_solicitado`), `valores_actuales` (= `valor_al_solicitar`),
//!   `valores_vigentes` (= `valor_actual`, solo admin) y `valores_aplicados`
//!   (= `valor_aplicado` no nulo, o `null` si ninguno). La foto omite los
//!   campos fuera de la configuración de la solicitud 2
//!   (`campo_desconocido`). V2 rechaza aplicarlos y solo presenta los diez
//!   campos conocidos. El
//!   orden *pendientes* es `FIELD(estado,'pendiente','en_revision'),
//!   created_at ASC` y el de *atendidas* es
//!   `COALESCE(applied_at, reviewed_at, created_at) DESC`, ambos con
//!   desempate estable por id de la API nueva (en el escenario no hay
//!   empates). `por_pagina` del PHP (10, recortada a 5..50) pasa a
//!   `limite` (por omisión 50); una página fuera de rango sale vacía. Si el
//!   despacho está en la papelera (solicitud 4), la foto pone folio,
//!   cliente y unidad en `null` y `tramo_numero` en 0, y el solicitante
//!   borrado se nombra «Usuario eliminado». V2 conserva la referencia del
//!   despacho en papelera del escenario y marca el vínculo como conflictivo.
//! - **Propias** (`listar_solicitudes_edicion`, PHP-P): solo las del propio
//!   usuario con rol cliente. El admin usa su bandeja conjunta (R26).
//!   La lista de cliente omite los campos que solo ve admin
//!   (`despacho_id`, `cliente_id`, `solicitado_por`, `revisado_por`,
//!   `valores_vigentes`, `tiene_conflicto`, `version`: R33 prohíbe ids
//!   internos a los roles cliente). El `[]` de `valores_aplicados` sin
//!   aplicar pasa a `null`. Orden `created_at DESC`.
//! - **Papelera** (`obtener_papelera`, PHP-B): en v2 también la lee el
//!   monitorista (antes solo admin) y lista además los tramos en papelera
//!   dentro de un viaje vigente, agrupados por operación con
//!   `puede_restaurar`/`bloqueo`, paginada; sin correos ni datos de la
//!   unidad más allá del económico. Para los roles cliente la foto y la
//!   API coinciden en 403 `sin_permiso`.
//!
//! Fechas: la foto guarda `AAAA-MM-DD HH:MM:SS` y v2 responde RFC 3339 con
//! el desfase `-06:00` de la importación.

#![allow(clippy::expect_used, clippy::unwrap_used)]

mod comun;

use axum::http::Method;
use comun::inventario;
use comun::lectura::{ADMIN, Api, EDITOR_BAJIO, LECTOR_BAJIO, MONITORISTA, escenario};
use serde_json::{Value, json};
use sqlx::PgPool;

const CONTAR: &str = "POST bitacora:src/api/viajes.php?action=contar_solicitudes_edicion";
const LISTAR_B: &str = "POST bitacora:src/api/viajes.php?action=listar_solicitudes_edicion";
const LISTAR_P: &str = "GET planificador:src/api/viajes.php?action=listar_solicitudes_edicion";
const PAPELERA: &str = "GET bitacora:src/despachos/obtener_papelera.php";

const BANDEJA: &str = "/api/v2/solicitudes-edicion";
const PROPIAS: &str = "/api/v2/solicitudes-edicion/propias";
const LISTA_PAPELERA: &str = "/api/v2/papelera";

fn leer(archivo: &str) -> Value {
    let ruta = inventario::raiz()
        .join("api/tests/fixtures/paridad")
        .join(archivo);
    serde_json::from_slice(&std::fs::read(&ruta).unwrap_or_else(|e| panic!("{archivo}: {e}")))
        .unwrap()
}

fn foto(id: &str, caso: &str) -> Value {
    let carpeta = inventario::id(id).unwrap().carpeta();
    let f = leer(&format!("{carpeta}/{caso}.json"));
    assert_eq!(f["endpoint"], id);
    assert_eq!(f["caso"], caso);
    f
}

/// `"2026-12-11 08:00:00"` del PHP a RFC 3339 `-06:00` de la API nueva.
fn fecha(valor: &Value) -> Value {
    match valor.as_str() {
        Some(s) => json!(format!("{}-06:00", s.replace(' ', "T"))),
        None => Value::Null,
    }
}

/// Primera diferencia con ruta de JSON, sin volcar toda la página.
fn diferencia(contexto: &str, real: &Value, esperado: &Value) -> Option<String> {
    if real == esperado {
        return None;
    }
    match (real, esperado) {
        (Value::Array(a), Value::Array(b)) => {
            if a.len() != b.len() {
                return Some(format!(
                    "{contexto}: {} elementos, se esperaban {}",
                    a.len(),
                    b.len()
                ));
            }
            a.iter()
                .zip(b)
                .enumerate()
                .find_map(|(i, (x, y))| diferencia(&format!("{contexto}[{i}]"), x, y))
        }
        (Value::Object(a), Value::Object(b)) => {
            let reales: std::collections::BTreeSet<_> = a.keys().collect();
            let esperadas: std::collections::BTreeSet<_> = b.keys().collect();
            if reales != esperadas {
                return Some(format!(
                    "{contexto}: sobran {:?}, faltan {:?}",
                    &reales - &esperadas,
                    &esperadas - &reales
                ));
            }
            b.iter()
                .find_map(|(k, v)| diferencia(&format!("{contexto}.{k}"), &a[k], v))
        }
        _ => Some(format!("{contexto}: {real}, se esperaba {esperado}")),
    }
}

fn usuario_de(nombre: &Value) -> (Option<i64>, bool) {
    match nombre.as_str() {
        None => (None, false),
        Some("admin") => (Some(ADMIN), true),
        Some("editor-un-cliente") => (Some(EDITOR_BAJIO), false),
        Some("lector-un-cliente") => (Some(LECTOR_BAJIO), false),
        otro => panic!("Falta preparar al usuario de la foto: {otro:?}"),
    }
}

fn valor_programado(clave: &str, dato: &Value) -> Value {
    if matches!(
        clave,
        "salida_patio_programada"
            | "cita_carga"
            | "salida_carga_programada"
            | "descarga_programada"
    ) {
        fecha(dato)
    } else {
        dato.clone()
    }
}

/// Una fila de la bandeja v2 (admin) desde la fila `campos[]` de la foto PHP-B.
fn fila_bandeja(php: &Value) -> Value {
    let mut solicitados = json!({});
    let mut actuales = json!({});
    let mut vigentes = json!({});
    let mut aplicados = json!({});
    for campo in php["campos"].as_array().unwrap() {
        let clave = campo["campo"].as_str().unwrap();
        solicitados[clave] = valor_programado(clave, &campo["valor_solicitado"]);
        actuales[clave] = valor_programado(clave, &campo["valor_al_solicitar"]);
        vigentes[clave] = valor_programado(clave, &campo["valor_actual"]);
        if !campo["valor_aplicado"].is_null() {
            aplicados[clave] = valor_programado(clave, &campo["valor_aplicado"]);
        }
    }
    // La solicitud 4 apunta al despacho 17 del viaje en papelera 7.
    // La 9 se canceló 70 horas antes del ancla en escenario.sql.
    let en_papelera = php["id"] == 4;
    let cancelada = php["id"] == 9;
    let mut resultado = json!({
        "id": php["id"],
        "despacho_id": php["despacho_id"],
        "cliente_id": php["cliente_id"],
        "estado": php["estado"],
        "motivo": php["motivo"],
        "comentario_admin": php["comentario_admin"],
        "created_at": fecha(&php["created_at"]),
        "reviewed_at": fecha(&php["reviewed_at"]),
        "applied_at": fecha(&php["applied_at"]),
        "solicitado_por": php["solicitado_por"],
        "revisado_por": php["revisado_por"],
        "folio": php["folio"],
        "tramo_numero": php["tramo_numero"],
        "unidad": php["unidad"],
        "cliente": php["cliente"],
        "campos_solicitados": solicitados,
        "valores_actuales": actuales,
        "valores_vigentes": vigentes,
        "valores_aplicados": if aplicados.as_object().unwrap().is_empty() {
            Value::Null
        } else {
            aplicados
        },
        "tiene_conflicto": php["tiene_conflicto"],
        "cancelled_at":if cancelada {json!("2026-12-08T14:00:00-06:00")}else{Value::Null},
    });
    if en_papelera {
        resultado["folio"] = json!("LB-0290");
        resultado["cliente"] = json!("Logística Bajío");
        resultado["unidad"] = json!("LB-201");
        resultado["tramo_numero"] = json!(1);
        resultado["solicitado_por"] = Value::Null;
        resultado["valores_vigentes"] = Value::Null;
        resultado["tiene_conflicto"] = json!(true);
    }
    // Viaje 3 y primer tramo del 2 completados en 02_seed.sql.
    // R25 y R28 impiden aplicar una
    // solicitud abierta sobre un tramo terminal aunque el dato coincida.
    if php["id"] == 1 || php["id"] == 3 {
        resultado["tiene_conflicto"] = json!(true);
    }
    resultado
}

/// Una fila de «propias» v2 desde la foto PHP-P: sin campos de admin; el
/// `[]` sin aplicar pasa a `null` y las fechas a RFC 3339.
fn fila_propia(php: &Value) -> Value {
    let mut fila = php.clone();
    let objeto = fila.as_object_mut().unwrap();
    objeto.remove("despacho_id");
    objeto.insert("cancelled_at".to_string(), Value::Null);
    for campo in [
        "campos_solicitados",
        "valores_actuales",
        "valores_aplicados",
    ] {
        if let Some(m) = objeto.get_mut(campo).and_then(Value::as_object_mut) {
            m.remove("campo_desconocido");
            for (clave, dato) in m {
                *dato = valor_programado(clave, dato);
            }
        }
    }
    for clave in ["created_at", "reviewed_at", "applied_at"] {
        let valor = objeto.get(clave).cloned().unwrap_or(Value::Null);
        objeto.insert(clave.to_string(), fecha(&valor));
    }
    if objeto.get("valores_aplicados") == Some(&json!([])) {
        objeto.insert("valores_aplicados".to_string(), Value::Null);
    }
    fila
}

fn quitar_version(filas: &mut [Value]) {
    for fila in filas {
        let version = fila
            .as_object_mut()
            .unwrap()
            .remove("version")
            .unwrap_or_else(|| panic!("La fila de admin no trae version: {fila}"));
        let s = version.as_str().unwrap();
        assert!(
            s.len() == 64 && s.bytes().all(|b| b.is_ascii_hexdigit()),
            "version no opaca de 64 hex: {s}"
        );
    }
}

#[sqlx::test(migrator = "tracker_api::db::MIGRATOR")]
async fn r43_contar_solicitudes_contra_cuatro_fotos_via_resumen(pool: PgPool) {
    escenario(&pool).await;
    let api = Api::nueva(pool).await;
    for caso in [
        "sin-sesion",
        "admin",
        "lector-un-cliente",
        "editor-un-cliente",
    ] {
        let f = foto(CONTAR, caso);
        let (actor, _) = usuario_de(&f["solicitud"]["usuario"]);
        let token = actor.map(|u| api.token_de(u, true));
        // Contar no tiene ruta: su total es el resumen de la bandeja.
        let r = api.pedir(Method::GET, BANDEJA, token.as_deref()).await;
        let contexto = format!("contar / {caso}");
        let (estado, codigo) = match caso {
            "sin-sesion" => (401, "sin_sesion"),
            "admin" => (200, ""),
            _ => (403, "sin_permiso"),
        };
        assert_eq!(r.estado.as_u16(), estado, "{contexto}: {}", r.texto);
        if caso == "admin" {
            let cuerpo = r.json();
            assert_eq!(
                cuerpo["resumen"]["por_atender"], f["respuesta"]["cuerpo"]["total"],
                "{contexto}"
            );
            assert_eq!(
                cuerpo["resumen"]["atendidas"],
                foto(LISTAR_B, "admin")["respuesta"]["cuerpo"]["resumen"]["atendidas"],
                "{contexto}"
            );
        } else {
            assert_eq!(r.error().0, codigo, "{contexto}");
        }
    }
}

#[sqlx::test(migrator = "tracker_api::db::MIGRATOR")]
async fn r43_bandeja_admin_contra_siete_fotos(pool: PgPool) {
    escenario(&pool).await;
    let api = Api::nueva(pool).await;
    let casos: [(&str, &str, u64); 7] = [
        ("sin-sesion", "", 401),
        ("admin", "?grupo=pendientes", 200),
        ("admin-atendidas", "?grupo=atendidas", 200),
        ("admin-cliente-2", "?cliente=2&estado=pendiente", 200),
        ("admin-pagina-2", "?grupo=pendientes&limite=5&pagina=2", 200),
        ("lector-un-cliente", "", 403),
        ("editor-un-cliente", "", 403),
    ];
    for (caso, consulta, estado) in casos {
        let f = foto(LISTAR_B, caso);
        let (actor, es_admin) = usuario_de(&f["solicitud"]["usuario"]);
        let token = actor.map(|u| api.token_de(u, true));
        let url = format!("{BANDEJA}{consulta}");
        let r = api.pedir(Method::GET, &url, token.as_deref()).await;
        let contexto = format!("bandeja / {caso} → {url}");
        assert_eq!(
            u64::from(r.estado.as_u16()),
            estado,
            "{contexto}: {}",
            r.texto
        );
        if !es_admin {
            assert_eq!(
                r.error().0,
                if actor.is_none() {
                    "sin_sesion"
                } else {
                    "sin_permiso"
                },
                "{contexto}"
            );
            continue;
        }
        let real = r.json();
        let php = &f["respuesta"]["cuerpo"];
        let mut filas = real["solicitudes"].as_array().unwrap().clone();
        quitar_version(&mut filas);
        let esperado: Vec<Value> = php["solicitudes"]
            .as_array()
            .unwrap()
            .iter()
            .map(fila_bandeja)
            .collect();
        if let Some(falla) = diferencia(&contexto, &json!(filas), &json!(esperado)) {
            panic!("{falla}");
        }
        assert_eq!(real["total"], php["paginacion"]["total"], "{contexto}");
        assert_eq!(real["pagina"], php["paginacion"]["pagina"], "{contexto}");
        assert_eq!(
            real["limite"],
            if caso == "admin-pagina-2" {
                php["paginacion"]["por_pagina"].clone()
            } else {
                json!(50)
            },
            "{contexto}"
        );
        assert_eq!(real["resumen"], php["resumen"], "{contexto}");
    }
    // El monitorista no es admin: tampoco consulta la bandeja (sin foto).
    let r = api.get(BANDEJA, MONITORISTA).await;
    assert_eq!(r.estado.as_u16(), 403, "{}", r.texto);
    assert_eq!(r.error().0, "sin_permiso");
}

#[sqlx::test(migrator = "tracker_api::db::MIGRATOR")]
async fn r43_propias_contra_cuatro_fotos(pool: PgPool) {
    escenario(&pool).await;
    let api = Api::nueva(pool).await;
    for caso in [
        "sin-sesion",
        "admin",
        "lector-un-cliente",
        "editor-un-cliente",
    ] {
        let f = foto(LISTAR_P, caso);
        let (actor, _) = usuario_de(&f["solicitud"]["usuario"]);
        let token = actor.map(|u| api.token_de(u, true));
        let r = api.pedir(Method::GET, PROPIAS, token.as_deref()).await;
        let contexto = format!("propias / {caso}");
        if caso == "admin" {
            assert_eq!(f["respuesta"]["estado"], 200);
            assert_eq!(r.estado.as_u16(), 403);
            assert_eq!(r.error().0, "sin_permiso");
            continue;
        }
        assert_eq!(
            r.estado.as_u16(),
            f["respuesta"]["estado"].as_u64().unwrap() as u16,
            "{contexto}: {}",
            r.texto
        );
        if actor.is_none() {
            assert_eq!(r.error().0, "sin_sesion", "{contexto}");
            continue;
        }
        let real = r.json();
        // Ningún campo reservado a admin en las propias (R33/E4).
        if let Some(filas) = real["solicitudes"].as_array() {
            for fila in filas {
                for privado in [
                    "despacho_id",
                    "cliente_id",
                    "solicitado_por",
                    "revisado_por",
                    "valores_vigentes",
                    "tiene_conflicto",
                    "version",
                ] {
                    assert!(
                        fila.get(privado).is_none(),
                        "{contexto}: incluye {privado}: {fila}"
                    );
                }
            }
        }
        let esperado: Vec<Value> = f["respuesta"]["cuerpo"]["solicitudes"]
            .as_array()
            .unwrap()
            .iter()
            .map(fila_propia)
            .collect();
        if let Some(falla) = diferencia(&contexto, &real["solicitudes"], &json!(esperado)) {
            panic!("{falla}");
        }
        assert_eq!(real["total"], json!(esperado.len()), "{contexto}");
    }
}

#[sqlx::test(migrator = "tracker_api::db::MIGRATOR")]
async fn r43_obtener_papelera_contra_cuatro_fotos(pool: PgPool) {
    escenario(&pool).await;
    let api = Api::nueva(pool).await;
    for caso in ["sin-sesion", "lector-un-cliente", "editor-un-cliente"] {
        let f = foto(PAPELERA, caso);
        let (actor, _) = usuario_de(&f["solicitud"]["usuario"]);
        let token = actor.map(|u| api.token_de(u, true));
        let r = api
            .pedir(Method::GET, LISTA_PAPELERA, token.as_deref())
            .await;
        let contexto = format!("papelera / {caso}");
        assert_eq!(
            r.estado.as_u16(),
            f["respuesta"]["estado"].as_u64().unwrap() as u16,
            "{contexto}: {}",
            r.texto
        );
        assert_eq!(
            r.error().0,
            if actor.is_none() {
                "sin_sesion"
            } else {
                "sin_permiso"
            },
            "{contexto}"
        );
    }

    let f = foto(PAPELERA, "admin");
    let php = f["respuesta"]["cuerpo"]["data"].as_array().unwrap();
    let pagina = api.ok(LISTA_PAPELERA, ADMIN).await;
    // Diferencia aprobada: el monitorista también la lee, igual que admin.
    assert_eq!(pagina, api.ok(LISTA_PAPELERA, MONITORISTA).await);
    assert!(
        !pagina.to_string().contains('@') && !pagina.to_string().contains("email"),
        "la papelera no lleva correos: {pagina}"
    );
    assert_eq!(pagina["total"], json!(3));
    let filas = pagina["elementos"].as_array().unwrap();
    assert_eq!(filas.len(), 3);
    // Primero el tramo 16 en papelera dentro del viaje 6 (la foto PHP solo
    // trae viajes); después los viajes 8 y 7 de la foto, en su mismo orden.
    assert_eq!(filas[0]["id"], json!(16));
    assert_eq!(filas[0]["entidad"], "tramo");
    assert_eq!(filas[0]["viaje_id"], json!(6));
    assert_eq!(filas[0]["tramo_numero"], json!(3));
    for (v2, php_viaje) in filas[1..].iter().zip(php.iter()) {
        for campo in [
            "id",
            "folio",
            "cliente",
            "eliminado_motivo",
            "estado",
            "total_tramos",
        ] {
            assert_eq!(v2[campo], php_viaje[campo], "{campo}");
        }
        let fecha_php = php_viaje["eliminado_at"]
            .as_str()
            .unwrap()
            .replace(' ', "T");
        assert_eq!(v2["eliminado_at"], format!("{fecha_php}-06:00"));
        assert_eq!(v2["economico"], php_viaje["unidad"]);
        assert_eq!(
            v2["eliminado_por"].as_str().unwrap_or("Desconocido"),
            php_viaje["eliminado_por"]
        );
        assert_eq!(v2["entidad"], "viaje");
        assert_eq!(v2["id"], v2["viaje_id"]);
    }
    for fila in filas {
        assert_eq!(fila["puede_restaurar"], false);
        assert_eq!(fila["bloqueo"], "Requiere revisión");
    }
    let siguiente = api.ok("/api/v2/papelera?pagina=2&limite=1", ADMIN).await;
    assert_eq!(
        siguiente,
        json!({"total": 3, "pagina": 2, "limite": 1, "elementos": [filas[1]]})
    );
}
