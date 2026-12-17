// grabar-fixtures.mjs — El grabador de fotografías del PHP legacy
// (specs/migracion-inventario-legacy, R15–R25). Se llama desde
// scripts/grabar-fixtures, que valida las opciones antes (R16).
//
// Solo usa módulos integrados de Node (fetch, node:fs, node:crypto,
// node:child_process). Habla con Docker únicamente con
// `docker compose -f compose.fixtures.yml …` y con un entorno sin variables
// de conexión: no hay forma de apuntarlo a otra base.

import { spawnSync } from "node:child_process";
import { createHash, randomUUID } from "node:crypto";
import {
  existsSync,
  mkdirSync,
  mkdtempSync,
  readdirSync,
  readFileSync,
  rmSync,
  statSync,
  writeFileSync,
} from "node:fs";
import { tmpdir } from "node:os";
import { dirname, join, relative, resolve } from "node:path";
import { fileURLToPath } from "node:url";

const RAIZ = resolve(dirname(fileURLToPath(import.meta.url)), "..");
const COMPOSE = join(RAIZ, "compose.fixtures.yml");
const PARIDAD = join(RAIZ, "api/tests/fixtures/paridad");
const ESCRITURAS = join(RAIZ, "api/tests/fixtures/escrituras");
const SERVICIOS = ["legacy-db-fixtures", "bitacora-fixtures", "planificador-fixtures"];
const BASE = "bitacora_fixtures";
/** 2026-12-11 12:00:00 -06:00, la fecha ancla (R15). */
const FECHA_ANCLA = 1797012000;
const APPS = {
  bitacora: "http://127.0.0.1:8083",
  planificador: "http://127.0.0.1:8084",
};
/** Archivos del escenario, en el orden en que se cargan (R15). */
const ESCENARIO = [
  ["01_schema.sql", "legacy/bitacora/docker/db/01_schema.sql"],
  ["02_seed.sql", "legacy/bitacora/docker/db/02_seed.sql"],
  ["planificador.sql", "api/tests/fixtures/importador/planificador.sql"],
  ["escenario.sql", "api/tests/fixtures/paridad/escenario.sql"],
];
/**
 * Contraseñas de desarrollo de los usuarios del seed y del escenario
 * (documentadas en la cabecera de 02_seed.sql y de escenario.sql). No van en
 * casos.json ni en las fotografías.
 */
const CLAVES = {
  "admin@bitacora.local": "admin123",
  "editor@bitacora.local": "editor123",
  "lector@bitacora.local": "lector123",
  "lector.bajio@bitacora.local": "lector123",
  "editor.bajio@bitacora.local": "editor123",
  "sin.clientes@bitacora.local": "lector123",
  "inactivo@bitacora.local": "lector123",
};
/** Credenciales de los casos de un login que no son de un usuario de casos.json. */
const CREDENCIALES_EXTRA = {
  "clave-incorrecta": { correo: "admin@bitacora.local", clave: "no-es-la-clave" },
  "usuario-inactivo": { correo: "inactivo@bitacora.local", clave: "lector123" },
};
const HORA_PHP = new Set(["expires_at", "exp", "iat", "nbf"]);
const JWT = /eyJ[\w-]+\.[\w-]+\.[\w-]+/g;
/** Un hash de contraseña (bcrypt o argon2) nunca llega a una fotografía. */
const HASH = /\$2[abxy]\$\d\d\$|\$argon2/;
/** Las altas de cuentas del PHP: las únicas que fotografían `usuarios`. */
const ADMIN = "src/admin/";

// ── Normalización (R19): función pura ──────────────────────────────────

/** Pasos de una ruta JSON (`$.a[*].b`, `$.a[0]`): claves, índices o `*`. */
function pasos(ruta) {
  if (!ruta.startsWith("$")) throw new Error(`ruta JSON inválida: ${ruta}`);
  const resto = ruta.slice(1);
  const patron = /\.([A-Za-z0-9_]+)|\[(\*|\d+)\]/gy;
  const lista = [];
  let m;
  while (patron.lastIndex < resto.length && (m = patron.exec(resto))) {
    lista.push(m[1] !== undefined ? m[1] : m[2] === "*" ? "*" : Number(m[2]));
  }
  if (patron.lastIndex !== resto.length && resto.length > 0) {
    throw new Error(`ruta JSON inválida: ${ruta}`);
  }
  return lista;
}

function rutaHija(ruta, paso) {
  return typeof paso === "number" ? `${ruta}[${paso}]` : `${ruta}.${paso}`;
}

/** Aplica `cambiar(valor) → valor` en cada ruta concreta que coincide. */
function enRuta(valor, lista, ruta, cambiar, rutas) {
  if (lista.length === 0) {
    rutas.push(ruta);
    return cambiar(valor);
  }
  const [paso, ...resto] = lista;
  if (paso === "*") {
    if (!Array.isArray(valor)) return valor;
    return valor.map((v, i) => enRuta(v, resto, `${ruta}[${i}]`, cambiar, rutas));
  }
  if (typeof paso === "number") {
    if (!Array.isArray(valor) || paso >= valor.length) return valor;
    const copia = [...valor];
    copia[paso] = enRuta(valor[paso], resto, `${ruta}[${paso}]`, cambiar, rutas);
    return copia;
  }
  if (valor === null || typeof valor !== "object" || Array.isArray(valor) || !(paso in valor)) {
    return valor;
  }
  return { ...valor, [paso]: enRuta(valor[paso], resto, rutaHija(ruta, paso), cambiar, rutas) };
}

function quitarTokens(texto) {
  return texto.replace(JWT, "<token>");
}

function recorrer(valor, ruta, notas) {
  if (typeof valor === "string") {
    const limpio = quitarTokens(valor);
    if (limpio !== valor) notas.push({ ruta, regla: "token" });
    return limpio;
  }
  if (Array.isArray(valor)) return valor.map((v, i) => recorrer(v, `${ruta}[${i}]`, notas));
  if (valor !== null && typeof valor === "object") {
    const salida = {};
    for (const [clave, hijo] of Object.entries(valor)) {
      const rutaClave = rutaHija(ruta, clave);
      if (HORA_PHP.has(clave) && (typeof hijo === "number" || typeof hijo === "string")) {
        salida[clave] = "<hora-php>";
        notas.push({ ruta: rutaClave, regla: "hora-php" });
      } else {
        salida[clave] = recorrer(hijo, rutaClave, notas);
      }
    }
    return salida;
  }
  return valor;
}

/**
 * Normaliza una respuesta cruda `{estado, tipo_contenido, cors, texto}` con
 * las reglas cerradas de R19: BOM, JWT, hora de PHP y lo declarado en
 * casos.json (`[{ruta, motivo}]`). Devuelve la respuesta como se guarda y
 * la lista de reemplazos `[{ruta, regla[, motivo]}]`.
 */
export function normalizar(respuesta, declaradas = []) {
  const notas = [];
  let texto = respuesta.texto ?? "";
  if (texto.startsWith("\uFEFF")) {
    texto = texto.slice(1);
    notas.push({ ruta: "$", regla: "bom" });
  }
  let cuerpo = null;
  let cuerpoTexto = null;
  try {
    cuerpo = texto.trim() === "" ? null : JSON.parse(texto);
    if (cuerpo === null) cuerpoTexto = texto;
  } catch {
    cuerpoTexto = texto;
  }
  if (cuerpo !== null) {
    cuerpo = recorrer(cuerpo, "$", notas);
    for (const { ruta, motivo } of declaradas) {
      const rutas = [];
      cuerpo = enRuta(cuerpo, pasos(ruta), "$", () => "<normalizado>", rutas);
      for (const concreta of rutas) notas.push({ ruta: concreta, regla: "declarada", motivo });
    }
  } else {
    const limpio = quitarTokens(cuerpoTexto);
    if (limpio !== cuerpoTexto) notas.push({ ruta: "$", regla: "token" });
    cuerpoTexto = limpio;
  }
  return {
    respuesta: {
      estado: respuesta.estado,
      tipo_contenido: respuesta.tipo_contenido ?? null,
      cors: respuesta.cors ?? null,
      cuerpo,
      cuerpo_texto: cuerpoTexto,
    },
    normalizado: notas,
  };
}

// ── IDs y rutas ─────────────────────────────────────────────────────────

/** Interpreta un ID del inventario (design.md, «ID de un endpoint»). */
export function interpretarId(id) {
  const formato = new RegExp(
    "^(GET|POST|PUT|DELETE) (bitacora|planificador):([A-Za-z0-9_./-]+\\.php)" +
      "(?:\\?([^#]+))?(?:#(\\w+)=(\\w+))?$",
  );
  const m = formato.exec(id);
  if (!m) throw new Error(`ID fuera del formato: ${id}`);
  const consulta = [];
  for (const par of (m[4] ?? "").split("&").filter(Boolean)) {
    const [clave, valor] = par.split("=");
    consulta.push([clave, valor]);
  }
  return {
    metodo: m[1],
    app: m[2],
    ruta: m[3],
    consulta,
    cuerpo: m[5] ? [m[5], m[6]] : null,
  };
}

/** Carpeta de las fotografías de un endpoint, relativa a la salida. */
export function carpeta(id) {
  const partes = interpretarId(id);
  let nombre = partes.metodo;
  for (const [clave, valor] of partes.consulta) nombre += `_${clave}-${valor}`;
  if (partes.cuerpo) nombre += `_cuerpo-${partes.cuerpo[0]}-${partes.cuerpo[1]}`;
  return join(partes.app, partes.ruta.replace(/\.php$/, ""), nombre);
}

function sha256(ruta) {
  return createHash("sha256").update(readFileSync(ruta)).digest("hex");
}

/** Archivos (relativos a legacy/) que un PHP incluye con `__DIR__ . '…'`. */
function inclusionesDirectas(archivo) {
  const texto = readFileSync(join(RAIZ, "legacy", archivo), "utf8");
  const patron =
    /\b(?:require|include)(?:_once)?\b\s*\(?\s*__DIR__\s*\.\s*(?:'([^']+)'|"([^"]+)")/g;
  const incluidos = new Set();
  for (const m of texto.matchAll(patron)) {
    const destino = join(dirname(archivo), m[1] ?? m[2]);
    incluidos.add(destino.split("\\").join("/"));
  }
  return [...incluidos].sort();
}

function huellas(id) {
  const { app, ruta } = interpretarId(id);
  const archivo = `${app}/${ruta}`;
  const php = {};
  for (const a of [archivo, ...inclusionesDirectas(archivo)]) {
    php[a] = sha256(join(RAIZ, "legacy", a));
  }
  const escenario = {};
  for (const [nombre, ruta] of ESCENARIO) escenario[nombre] = sha256(join(RAIZ, ruta));
  return { escenario, php };
}

// ── Docker ──────────────────────────────────────────────────────────────

/** El entorno de docker, sin variables de conexión ni de compose (R16). */
function entornoDocker() {
  const entorno = {};
  for (const [clave, valor] of Object.entries(process.env)) {
    if (/^(DB_|LEGACY_|DATABASE_URL$|COMPOSE_|MARIADB_|MYSQL_)/.test(clave)) continue;
    entorno[clave] = valor;
  }
  return entorno;
}

function docker(argumentos, entrada) {
  const r = spawnSync("docker", ["compose", "-f", COMPOSE, ...argumentos], {
    cwd: RAIZ,
    env: entornoDocker(),
    input: entrada,
    encoding: "utf8",
    maxBuffer: 64 * 1024 * 1024,
  });
  if (r.error) throw new Error(`no se pudo ejecutar docker: ${r.error.message}`);
  if (r.status !== 0) {
    throw new Error(`docker compose ${argumentos[0]} terminó con ${r.status}:\n${r.stderr}`);
  }
  return r.stdout ?? "";
}

/** SQL como root dentro de legacy-db-fixtures (sin puerto publicado). */
function sql(consulta, base = "", cuenta = ["root", "root"]) {
  const [usuario, clave] = cuenta;
  const argumentos = ["exec", "-T", "legacy-db-fixtures", "mariadb", `-u${usuario}`, `-p${clave}`];
  argumentos.push("--default-character-set=utf8mb4", "-N", "-B");
  if (base) argumentos.push(base);
  return docker(argumentos, consulta);
}

export function levantar(servicios = SERVICIOS) {
  docker(["up", "-d", "--wait", ...servicios]);
}

/** SQL con la cuenta `bitacora`, la que usa el PHP (R15). */
export function sqlComoPhp(consulta) {
  return sql(consulta, BASE, ["bitacora", "bitacora"]);
}

export function apagar() {
  try {
    docker(["down", "--remove-orphans"]);
  } catch (error) {
    console.error(`grabar-fixtures: no se pudo apagar: ${error.message}`);
  }
}

/** Base nueva con los cuatro archivos del escenario y la fecha ancla (R15). */
export function restaurar() {
  const fuentes = ESCENARIO.map(([nombre]) => `SOURCE /escenario/${nombre};`).join("\n");
  sql(
    [
      `DROP DATABASE IF EXISTS ${BASE};`,
      `CREATE DATABASE ${BASE} CHARACTER SET utf8mb4 COLLATE utf8mb4_unicode_ci;`,
      `GRANT ALL PRIVILEGES ON ${BASE}.* TO 'bitacora'@'%';`,
      `USE ${BASE};`,
      "SET time_zone = '-06:00';",
      `SET timestamp = ${FECHA_ANCLA};`,
      fuentes,
    ].join("\n"),
  );
}

/** `CHECKSUM TABLE` de todas las tablas de la base (R20). */
function sumas() {
  const tablas = sql(
    `SELECT table_name FROM information_schema.tables WHERE table_schema = '${BASE}' ` +
      "AND table_type = 'BASE TABLE' ORDER BY table_name;",
  )
    .split("\n")
    .map((t) => t.trim())
    .filter(Boolean);
  if (tablas.length === 0) return {};
  const salida = sql(`CHECKSUM TABLE ${tablas.map((t) => `\`${t}\``).join(", ")};`, BASE);
  const resultado = {};
  for (const linea of salida.split("\n").filter(Boolean)) {
    const [tabla, suma] = linea.split("\t");
    resultado[tabla.replace(`${BASE}.`, "")] = suma;
  }
  return resultado;
}

function cambiadas(antes, despues) {
  const tablas = new Set([...Object.keys(antes), ...Object.keys(despues)]);
  return [...tablas].filter((t) => antes[t] !== despues[t]).sort();
}

// R43. Solo tablas del escenario sintético. Nunca expresiones SQL, filtros de
// filas ni nombres de columna aportados por el caso. `usuarios` solo la pueden
// pedir las escrituras de src/admin/, y sin leer las columnas de SECRETAS.
const SECRETAS = { usuarios: ["password_hash"] };
const TABLAS = new Set([
  "clientes",
  "usuarios",
  "unidades",
  "operadores",
  "usuario_clientes",
  "usuario_tabs",
  "viajes",
  "viaje_tramos",
  "viaje_incidencias",
  "viaje_reaperturas",
  "despachos",
  "despacho_lectores",
  "seguimiento_despacho",
  "seguimiento_incidencias",
  "despacho_origen_destino",
  "solicitudes_edicion_tramo",
  "tramos_catalogo",
  "import_plantillas_excel",
  "import_lotes",
  "import_lote_errores",
  "informes_guardados",
  "directorio_monitoreo",
  "contactos",
  "numeros_emergencia_estado",
  "notificaciones",
  "notificacion_viajes",
  "notificacion_lecturas",
  "notificaciones_estado",
]);

function validarTablas(tablas) {
  if (
    !Array.isArray(tablas) ||
    !tablas.length ||
    new Set(tablas).size !== tablas.length ||
    tablas.some((tabla) => !TABLAS.has(tabla))
  ) {
    throw new Error("R43: se requieren tablas del escenario sin repetir");
  }
}

/** JSON_OBJECT conserva tipos y NULL. HEX evita el segundo escape del cliente
 * en modo batch, incluso si un campo trae saltos de línea o JSON como texto. */
export function filas(tablas, consultar = sql) {
  validarTablas(tablas);
  const resultado = {};
  for (const tabla of tablas) {
    const campos = consultar(`SHOW COLUMNS FROM \`${tabla}\`;`, BASE)
      .split("\n")
      .filter(Boolean)
      .map((linea) => linea.split("\t"))
      .filter(([nombre]) => !SECRETAS[tabla]?.includes(nombre));
    const claves = campos.filter((c) => c[3] === "PRI").map(([nombre]) => `\`${nombre}\``);
    if (!claves.length || campos.some(([nombre]) => !/^[a-zA-Z0-9_]+$/.test(nombre))) {
      throw new Error(`R43: columnas o clave primaria no válidas en ${tabla}`);
    }
    const pares = campos.map(([nombre]) => `'${nombre}', \`${nombre}\``);
    const datos = consultar(
      "SET time_zone = '-06:00';\n" +
        `SELECT HEX(JSON_OBJECT(${pares.join(", ")})) FROM \`${tabla}\` ORDER BY ${claves.join(", ")};`,
      BASE,
    );
    resultado[tabla] = datos
      .split("\n")
      .filter(Boolean)
      .map((hex) => JSON.parse(Buffer.from(hex, "hex").toString("utf8")));
  }
  return resultado;
}

// ── HTTP ────────────────────────────────────────────────────────────────

async function pedir({ metodo, app, ruta, consulta, cuerpo, token }) {
  const url = new URL(`${APPS[app]}/${ruta}`);
  for (const [clave, valor] of Object.entries(consulta ?? {})) {
    url.searchParams.set(clave, String(valor));
  }
  // Cada restauración ejecuta varias consultas síncronas. Abrir una conexión
  // HTTP propia evita reutilizar la que Apache ya cerró entre dos casos.
  const encabezados = { Connection: "close" };
  if (token) encabezados.Authorization = `Bearer ${token}`;
  let cuerpoTexto;
  if (cuerpo !== null && cuerpo !== undefined) {
    if (metodo === "GET") throw new Error(`un GET no lleva cuerpo: ${ruta}`);
    encabezados["Content-Type"] = "application/json";
    cuerpoTexto = JSON.stringify(cuerpo);
  }
  const r = await fetch(url, {
    method: metodo,
    headers: encabezados,
    body: cuerpoTexto,
    redirect: "manual",
  }).catch((error) => {
    throw new Error(
      `${metodo} ${app}:${ruta} sin respuesta (${error.cause?.code ?? "error de red"})`,
    );
  });
  const bytes = Buffer.from(await r.arrayBuffer());
  return {
    estado: r.status,
    tipo_contenido: r.headers.get("content-type"),
    cors: r.headers.get("access-control-allow-origin"),
    texto: bytes.toString("utf8"),
  };
}

const LOGINS = {
  bitacora: { ruta: "src/usuarios/login.php", consulta: {} },
  planificador: { ruta: "src/api/planificador.php", consulta: { action: "login" } },
};

async function iniciarSesion(usuarios, nombre) {
  const { correo, login } = usuarios[nombre];
  const clave = CLAVES[correo];
  if (!clave) throw new Error(`sin contraseña de desarrollo para ${correo}`);
  const { ruta, consulta } = LOGINS[login];
  const r = await pedir({
    metodo: "POST",
    app: login,
    ruta,
    consulta,
    cuerpo: { username: correo, password: clave },
  });
  let token;
  try {
    token = JSON.parse(r.texto.replace(/^\uFEFF/, "")).token;
  } catch {
    token = undefined;
  }
  if (r.estado !== 200 || typeof token !== "string") {
    throw new Error(`no se pudo iniciar sesión como ${nombre} en ${login} (estado ${r.estado})`);
  }
  return token;
}

// ── Grabación ───────────────────────────────────────────────────────────

function credenciales(usuarios, nombre) {
  if (CREDENCIALES_EXTRA[nombre]) return CREDENCIALES_EXTRA[nombre];
  const usuario = usuarios[nombre];
  if (!usuario) throw new Error(`credenciales desconocidas: ${nombre}`);
  return { correo: usuario.correo, clave: CLAVES[usuario.correo] };
}

/**
 * El cuerpo de un alta de src/admin/ con una clave temporal al azar, y el que
 * se guarda en la fotografía, sin ella (`clave_temporal` en casos.json).
 */
export function conClaveTemporal(cuerpo) {
  return {
    enviado: { ...cuerpo, passwordTemporal: randomUUID() },
    registrado: { ...cuerpo, passwordTemporal: "<clave>" },
  };
}

async function grabarCaso(endpoint, caso, contexto) {
  const partes = interpretarId(endpoint.id);
  const consulta = Object.fromEntries(partes.consulta);
  Object.assign(consulta, caso.consulta ?? {});
  let cuerpo = caso.cuerpo === undefined ? null : structuredClone(caso.cuerpo);
  let cuerpoRegistrado = cuerpo === null ? null : structuredClone(cuerpo);
  if (partes.cuerpo) {
    cuerpo = { ...(cuerpo ?? {}), [partes.cuerpo[0]]: partes.cuerpo[1] };
    cuerpoRegistrado = { ...(cuerpoRegistrado ?? {}), [partes.cuerpo[0]]: partes.cuerpo[1] };
  }
  if (caso.credenciales) {
    const campos = endpoint.campos_credenciales ?? { correo: "username", clave: "password" };
    const { correo, clave } = credenciales(contexto.usuarios, caso.credenciales);
    cuerpo = { ...(cuerpo ?? {}), [campos.correo]: correo, [campos.clave]: clave };
    cuerpoRegistrado = {
      ...(cuerpoRegistrado ?? {}),
      [campos.correo]: correo,
      [campos.clave]: "<clave>",
    };
  }
  if (caso.clave_temporal) {
    ({ enviado: cuerpo, registrado: cuerpoRegistrado } = conClaveTemporal(cuerpo ?? {}));
  }
  const usuario = caso.usuario ?? null;
  const token = usuario ? contexto.tokens[usuario] : undefined;
  if (usuario && !token)
    throw new Error(`${endpoint.id} ${caso.caso}: usuario sin sesión ${usuario}`);
  const cruda = await pedir({
    metodo: partes.metodo,
    app: partes.app,
    ruta: partes.ruta,
    consulta,
    cuerpo,
    token,
  });
  const { respuesta, normalizado } = normalizar(cruda, caso.normalizar ?? []);
  return {
    endpoint: endpoint.id,
    caso: caso.caso,
    solicitud: {
      metodo: partes.metodo,
      ruta: `/${partes.ruta}`,
      consulta,
      cuerpo: cuerpoRegistrado,
      usuario,
    },
    respuesta,
    normalizado,
    orden_libre: caso.orden_libre ?? [],
    efectos: [],
    huellas: huellas(endpoint.id),
  };
}

function comprobarSumas(sumas, tablas) {
  if (
    tablas.some((tabla) => !Object.hasOwn(sumas, tabla)) ||
    Object.values(sumas).some((suma) => !suma || suma === "NULL")
  ) {
    throw new Error("R43: CHECKSUM TABLE incompleto, no se pueden comprobar los efectos");
  }
  return sumas;
}

// R19/R43. Solo P usa date() cuando no recibe una hora. La respuesta y la
// fila deben coincidir antes de sustituir las dos copias del mismo instante.
function normalizarHoraGps(id, cuerpo, foto) {
  if (
    id !== "PUT planificador:src/api/viajes.php?action=guardar_gps" ||
    foto.respuesta.estado !== 200 ||
    foto.respuesta.cuerpo?.ok !== true
  )
    return;
  const explicita = cuerpo?.gps_timestamp;
  if (explicita && explicita !== "0") return;

  const tramo = foto.respuesta.cuerpo.tramo;
  const numero = Number(cuerpo?.tramo_id);
  const filas = foto.despues.viaje_tramos ?? [];
  const indice = filas.findIndex((fila) => fila.id === numero);
  const hora = tramo?.gps_timestamp;
  if (
    tramo?.id !== numero ||
    indice < 0 ||
    filas[indice].gps_timestamp !== hora ||
    typeof hora !== "string" ||
    !/^\d{4}-\d\d-\d\d \d\d:\d\d:\d\d$/.test(hora) ||
    foto.antes.viaje_tramos?.some((fila) => fila.id === numero && fila.gps_timestamp === hora)
  ) {
    throw new Error("R43: gps_timestamp inválido, sin actualizar o distinto al persistido");
  }

  tramo.gps_timestamp = "<hora-php>";
  filas[indice].gps_timestamp = "<hora-php>";
  foto.normalizado.push(
    { ruta: "$.tramo.gps_timestamp", regla: "hora-php" },
    { ruta: `$.despues.viaje_tramos[${indice}].gps_timestamp`, regla: "hora-php" },
  );
}

// R45 del portal. `actualizar_despacho` solo corrige lo capturado «hoy» según
// el reloj de PHP, que no es la fecha ancla. El caso nombra el despacho que se
// marca como capturado hoy antes de la primera imagen, sin tocar otra columna.
export function marcarCapturadoHoy(despacho, ahora = new Date(), ejecutar = sql) {
  const hoy = new Intl.DateTimeFormat("en-CA", { timeZone: "America/Mexico_City" }).format(ahora);
  ejecutar(
    `UPDATE despachos SET planificador_creado_at = '${hoy} 10:00:00', updated_at = updated_at ` +
      `WHERE id = ${Number(despacho)};`,
    BASE,
  );
}

// R45 del portal. La marca anterior cambia cada día: se sustituye en las dos
// imágenes, y solo en ese despacho.
function normalizarCapturadoHoy(despacho, foto) {
  if (despacho === undefined) return;
  for (const imagen of ["antes", "despues"]) {
    const indice = foto[imagen].despachos.findIndex((fila) => fila.id === despacho);
    if (indice < 0) throw new Error(`R45: no existe el despacho ${despacho} de capturado_hoy`);
    foto[imagen].despachos[indice].planificador_creado_at = "<hora-php>";
    foto.normalizado.push({
      ruta: `$.${imagen}.despachos[${indice}].planificador_creado_at`,
      regla: "hora-php",
    });
  }
}

// R45 del portal. Al ocultar una ruta que no está en el catálogo, PHP agrega
// uniqid() a la etiqueta: es distinto en cada grabación.
function normalizarEtiquetaOculta(id, foto) {
  if (!id.endsWith("?action=ocultar_ruta_historial")) return;
  const previas = new Set((foto.antes.tramos_catalogo ?? []).map((fila) => fila.id));
  for (const [indice, fila] of (foto.despues.tramos_catalogo ?? []).entries()) {
    if (previas.has(fila.id)) continue;
    const limpia = fila.etiqueta.replace(/ \(oculta [0-9a-f]{13}\)$/, " (oculta <uniqid>)");
    if (limpia === fila.etiqueta) throw new Error("R45: etiqueta oculta sin uniqid()");
    fila.etiqueta = limpia;
    foto.normalizado.push({
      ruta: `$.despues.tramos_catalogo[${indice}].etiqueta`,
      regla: "uniqid",
    });
  }
}

// R43. Iniciar la sesión también forma parte de la preparación: ni su token
// ni sus posibles efectos se heredan de la acción anterior o se le atribuyen.
export async function grabarEscritura(
  endpoint,
  caso,
  usuarios,
  db = { restaurar, marcarCapturadoHoy, iniciarSesion, sumas, filas, grabarCaso },
) {
  db.restaurar();
  if (caso.capturado_hoy !== undefined) db.marcarCapturadoHoy(caso.capturado_hoy);
  const tokens = {};
  if (caso.usuario) tokens[caso.usuario] = await db.iniciarSesion(usuarios, caso.usuario);
  const inicial = comprobarSumas(db.sumas(), caso.tablas);
  const antes = db.filas(caso.tablas);
  const foto = await db.grabarCaso(endpoint, caso, { usuarios, tokens });
  const despues = db.filas(caso.tablas);
  const efectos = cambiadas(inicial, comprobarSumas(db.sumas(), Object.keys(inicial)));
  const faltan = efectos.filter((t) => !caso.tablas.includes(t));
  if (faltan.length) {
    throw new Error(
      `R43: ${endpoint.id} ${caso.caso}: faltan tablas modificadas: ${faltan.join(", ")}`,
    );
  }
  const resultado = { ...foto, efectos, antes, despues };
  normalizarHoraGps(endpoint.id, caso.cuerpo, resultado);
  normalizarCapturadoHoy(caso.capturado_hoy, resultado);
  normalizarEtiquetaOculta(endpoint.id, resultado);
  const texto = JSON.stringify(resultado);
  if (texto.match(JWT)) {
    throw new Error(`R43: ${endpoint.id} ${caso.caso}: token en la fotografía`);
  }
  if (HASH.test(texto)) {
    throw new Error(`R43: ${endpoint.id} ${caso.caso}: hash de contraseña en la fotografía`);
  }
  return resultado;
}

function escribir(salida, relativa, datos, escritos) {
  const ruta = join(salida, relativa);
  mkdirSync(dirname(ruta), { recursive: true });
  writeFileSync(ruta, `${JSON.stringify(datos, null, 2)}\n`);
  escritos.push(ruta);
}

function tieneJsonOHtml(texto) {
  const limpio = texto.replace(/^\uFEFF/, "").trim();
  if (limpio === "") return false;
  try {
    const valor = JSON.parse(limpio);
    if (valor !== null && typeof valor === "object") return true;
  } catch {
    // no es JSON
  }
  return /<\s*(!doctype|html|head|body|div|p|h1|title)\b/i.test(limpio);
}

/** Pide sin sesión cada archivo que no es endpoint (R25). */
async function noEndpoints(lista) {
  const archivos = [];
  const errores = [];
  for (const { archivo, clase } of lista) {
    const [app, ...resto] = archivo.split("/");
    const r = await pedir({ metodo: "GET", app, ruta: resto.join("/"), consulta: {} });
    const conCuerpo = r.texto.trim() !== "";
    archivos.push({ archivo, clase, estado: r.estado, con_cuerpo: conCuerpo });
    if (clase === "consola" && r.estado !== 403 && r.estado !== 404) {
      errores.push(`${archivo}: es consola y respondió ${r.estado}`);
    }
    if ((clase === "biblioteca" || clase === "sin-uso") && tieneJsonOHtml(r.texto)) {
      errores.push(`${archivo}: es ${clase} y respondió un cuerpo con JSON o HTML`);
    }
  }
  return { archivos, errores };
}

async function grabar({ lecturas, escrituras, noEndpoints: archivosSueltos, usuarios }, destinos) {
  const escritos = [];
  const salida = destinos.lecturas;
  try {
    levantar();
    if (lecturas.length || archivosSueltos) restaurar();
    const tokens = {};
    if (lecturas.length) {
      for (const nombre of Object.keys(usuarios)) {
        tokens[nombre] = await iniciarSesion(usuarios, nombre);
      }
    }
    const contexto = { usuarios, tokens };
    for (const endpoint of lecturas) {
      const dir = carpeta(endpoint.id);
      if (endpoint.tipo === "lectura") {
        const antes = sumas();
        for (const caso of endpoint.casos) {
          const foto = await grabarCaso(endpoint, caso, contexto);
          escribir(salida, join(dir, `${caso.caso}.json`), foto, escritos);
        }
        const tablas = cambiadas(antes, sumas());
        if (tablas.length > 0) {
          throw new Error(
            `R20: ${endpoint.id} es de Tipo lectura y cambió las tablas ${tablas.join(", ")}; ` +
              "debe ser lectura-con-escritura",
          );
        }
      } else if (endpoint.tipo === "lectura-con-escritura") {
        for (const caso of endpoint.casos) {
          restaurar();
          const antes = sumas();
          const foto = await grabarCaso(endpoint, caso, contexto);
          foto.efectos = cambiadas(antes, sumas());
          escribir(salida, join(dir, `${caso.caso}.json`), foto, escritos);
        }
        restaurar();
      } else {
        throw new Error(`${endpoint.id}: tipo ${endpoint.tipo} no se graba`);
      }
    }
    if (archivosSueltos) {
      const { archivos, errores } = await noEndpoints(archivosSueltos);
      escribir(salida, "no-endpoints.json", { archivos }, escritos);
      if (errores.length > 0) throw new Error(`R25:\n  - ${errores.join("\n  - ")}`);
    }
    for (const endpoint of escrituras) {
      const dir = carpeta(endpoint.id);
      for (const caso of endpoint.casos) {
        const foto = await grabarEscritura(endpoint, caso, usuarios);
        escribir(destinos.escrituras, join(dir, `${caso.caso}.json`), foto, escritos);
      }
    }
  } finally {
    apagar();
  }
  return escritos;
}

// ── Verificación (R23) ──────────────────────────────────────────────────

function canonico(valor) {
  if (Array.isArray(valor)) return `[${valor.map(canonico).join(",")}]`;
  if (valor !== null && typeof valor === "object") {
    const claves = Object.keys(valor).sort();
    return `{${claves.map((c) => `${JSON.stringify(c)}:${canonico(valor[c])}`).join(",")}}`;
  }
  return JSON.stringify(valor);
}

/** ¿La ruta concreta (`$.data[3]`) coincide con un patrón (`$.data`, `$.a[*].b`)? */
function coincide(ruta, patron) {
  const a = pasos(ruta);
  const b = pasos(patron);
  return a.length === b.length && a.every((p, i) => b[i] === "*" || b[i] === p);
}

/** Primera ruta en que difieren dos valores JSON, o null si son iguales. */
export function primeraDiferencia(a, b, ruta, libres) {
  if (Array.isArray(a) && Array.isArray(b)) {
    if (libres.some((patron) => coincide(ruta, patron))) {
      const ordenar = (lista) => lista.map(canonico).sort();
      const [x, y] = [ordenar(a), ordenar(b)];
      return x.length === y.length && x.every((v, i) => v === y[i]) ? null : ruta;
    }
    if (a.length !== b.length) return ruta;
    for (let i = 0; i < a.length; i++) {
      const d = primeraDiferencia(a[i], b[i], `${ruta}[${i}]`, libres);
      if (d) return d;
    }
    return null;
  }
  const objeto = (v) => v !== null && typeof v === "object" && !Array.isArray(v);
  if (objeto(a) && objeto(b)) {
    const claves = [...new Set([...Object.keys(a), ...Object.keys(b)])].sort();
    for (const clave of claves) {
      if (!(clave in a) || !(clave in b)) return rutaHija(ruta, clave);
      const d = primeraDiferencia(a[clave], b[clave], rutaHija(ruta, clave), libres);
      if (d) return d;
    }
    return null;
  }
  return canonico(a) === canonico(b) ? null : ruta;
}

function jsonDe(dir, { solo, caso }) {
  const archivos = [];
  const recorrer = (actual) => {
    for (const nombre of readdirSync(actual)) {
      if (actual === dir && nombre === "escrituras") continue;
      const ruta = join(actual, nombre);
      if (statSync(ruta).isDirectory()) recorrer(ruta);
      else if (nombre.endsWith(".json") && relative(dir, ruta) !== "casos.json") {
        archivos.push(relative(dir, ruta));
      }
    }
  };
  const inicio = solo ? join(dir, carpeta(solo)) : dir;
  if (caso) {
    const ruta = join(inicio, `${caso}.json`);
    if (existsSync(ruta)) archivos.push(relative(dir, ruta));
  } else if (existsSync(inicio)) recorrer(inicio);
  return archivos.sort();
}

export function comparar(versionada, nueva, seleccion = {}) {
  const diferencias = [];
  const a = jsonDe(versionada, seleccion);
  const b = new Set(jsonDe(nueva, seleccion));
  for (const archivo of a) {
    if (!b.has(archivo)) {
      diferencias.push(`${archivo}: no se regrabó`);
      continue;
    }
    const x = JSON.parse(readFileSync(join(versionada, archivo), "utf8"));
    const y = JSON.parse(readFileSync(join(nueva, archivo), "utf8"));
    // orden_libre son rutas dentro del cuerpo de la respuesta.
    const libres = (x.orden_libre ?? []).map((r) => `$.respuesta.cuerpo${r.slice(1)}`);
    const diferencia = primeraDiferencia(x, y, "$", libres);
    if (diferencia) diferencias.push(`${archivo}: primera diferencia en ${diferencia}`);
    b.delete(archivo);
  }
  for (const archivo of b) diferencias.push(`${archivo}: no está versionada`);
  return diferencias;
}

// ── Principal ───────────────────────────────────────────────────────────

function opciones(argumentos) {
  const o = { casos: join(PARIDAD, "casos.json") };
  for (let i = 0; i < argumentos.length; i++) {
    const a = argumentos[i];
    if (a === "--solo") o.solo = argumentos[++i];
    else if (a === "--caso") o.caso = argumentos[++i];
    else if (a === "--lecturas" || a === "--escrituras") {
      if (o.modo) throw new Error("elige solo uno de --lecturas y --escrituras");
      o.modo = a.slice(2);
    } else if (a === "--casos") o.casos = resolve(argumentos[++i]);
    else if (a === "--salida") o.salida = resolve(argumentos[++i]);
    else if (a === "--verificar") o.verificar = true;
    else if (a === "--validar") o.validar = true;
    else throw new Error(`opción desconocida: ${a}`);
  }
  if (o.verificar && o.validar) throw new Error("--validar y --verificar son excluyentes");
  return o;
}

// La lista de acciones se mantiene en un solo lugar. No se aceptan rutas
// arbitrarias, lecturas reclasificadas ni el puente externo a Sheets.
function idsDelInventario() {
  const indice = readFileSync(join(RAIZ, "docs/api-legacy.md"), "utf8");
  const ids = { lecturas: new Set(), escrituras: new Set() };
  for (const [, id, tipo] of indice.matchAll(
    /^\| `([^`]+)` \| [^|]+ \| (escritura|lectura(?:-con-escritura)?) \|/gm,
  )) {
    if (tipo !== "escritura") ids.lecturas.add(id);
    else if (!id.includes("sheets")) ids.escrituras.add(id);
  }
  return ids;
}

function validarEscritura(id, caso, usuarios) {
  const partes = interpretarId(id);
  const error = (motivo) => new Error(`R43: ${id} ${caso.caso}: ${motivo}`);
  if (
    caso.usuario !== null &&
    (typeof caso.usuario !== "string" || !Object.hasOwn(usuarios, caso.usuario))
  ) {
    throw error("usuario desconocido, usa null para una petición sin sesión");
  }
  validarTablas(caso.tablas);
  const capturado = caso.capturado_hoy;
  if (
    capturado !== undefined &&
    (!Number.isSafeInteger(capturado) || capturado < 1 || !caso.tablas.includes("despachos"))
  ) {
    throw error("capturado_hoy necesita el id de un despacho y la tabla despachos");
  }
  const consulta = caso.consulta ?? {};
  if (
    typeof consulta !== "object" ||
    Array.isArray(consulta) ||
    Object.keys(consulta).some(
      (k) => !/^[a-zA-Z0-9_]+$/.test(k) || ["action", "_method", "__proto__"].includes(k),
    ) ||
    partes.consulta.some(([k]) => Object.hasOwn(consulta, k)) ||
    (partes.cuerpo && Object.hasOwn(caso.cuerpo ?? {}, partes.cuerpo[0]))
  ) {
    throw error("consulta inválida o cambio de la acción del inventario");
  }
  const deAdmin = partes.app === "bitacora" && partes.ruta.startsWith(ADMIN);
  if (caso.tablas.includes("usuarios") && !deAdmin) {
    throw error("la tabla usuarios solo se fotografía en src/admin/");
  }
  const datos = JSON.stringify([consulta, caso.cuerpo]);
  if (
    caso.credenciales ||
    (caso.clave_temporal !== undefined && (caso.clave_temporal !== true || !deAdmin)) ||
    datos.match(JWT) ||
    /"(?:token|authorization|password(?:_hash|Temporal)?|clave|contraseña)":/i.test(datos)
  ) {
    throw error("no se permiten credenciales");
  }
  for (const { ruta, motivo } of caso.normalizar ?? []) {
    if (!motivo?.trim()) throw error("normalización sin motivo");
    pasos(ruta);
  }
  for (const ruta of caso.orden_libre ?? []) pasos(ruta);
}

/** Resuelve y valida la selección antes de tocar Docker o la salida. */
export function seleccionar(datos, { solo, caso, modo }) {
  if (caso && !solo) throw new Error("--caso requiere --solo");
  const usuarios = datos.usuarios ?? {};
  const inventario = idsDelInventario();
  const vistos = new Set();
  const filtrar = (lista, grupo) => {
    const resultado = [];
    for (const endpoint of lista) {
      const { id, casos } = endpoint;
      if (solo && id !== solo) continue;
      if (vistos.has(id) || !inventario[grupo].has(id) || !Array.isArray(casos) || !casos.length) {
        throw new Error(`R43: endpoint repetido, no permitido o sin casos: ${id}`);
      }
      vistos.add(id);
      const nombres = new Set();
      for (const c of casos) {
        if (typeof c.caso !== "string" || !/^[a-zA-Z0-9_-]+$/.test(c.caso) || nombres.has(c.caso)) {
          throw new Error(`R43: nombre de caso inválido o repetido en ${id}`);
        }
        nombres.add(c.caso);
        if (grupo === "escrituras") validarEscritura(id, c, usuarios);
        else if (c.consulta?.action !== undefined || c.consulta?._method !== undefined) {
          throw new Error(`R43: la consulta no puede cambiar la acción de ${id}`);
        }
      }
      if (caso && !nombres.has(caso)) throw new Error(`${id}: no existe el caso ${caso}`);
      resultado.push(
        caso ? { ...endpoint, casos: casos.filter((c) => c.caso === caso) } : endpoint,
      );
    }
    return resultado;
  };
  const lecturas = modo === "escrituras" ? [] : filtrar(datos.endpoints ?? [], "lecturas");
  const escrituras = modo === "lecturas" ? [] : filtrar(datos.escrituras ?? [], "escrituras");
  const noEndpoints = !solo && modo !== "escrituras" ? datos.no_endpoints : undefined;
  if (solo && !vistos.size) throw new Error(`${solo} no está en la selección de casos.json`);
  if (modo === "escrituras" && !escrituras.length) throw new Error("casos.json sin escrituras");
  if (!vistos.size && !noEndpoints?.length) throw new Error("selección sin casos");
  return { usuarios, lecturas, escrituras, noEndpoints };
}

function destinos(salida) {
  if (!salida || salida === PARIDAD) return { lecturas: PARIDAD, escrituras: ESCRITURAS };
  return { lecturas: salida, escrituras: join(salida, "escrituras") };
}

async function principal(argumentos) {
  if (argumentos[0] === "normalizar") {
    const entrada = JSON.parse(readFileSync(0, "utf8"));
    const resultado = normalizar(entrada.respuesta, entrada.normalizar ?? []);
    process.stdout.write(`${JSON.stringify(resultado, null, 2)}\n`);
    return 0;
  }
  const o = opciones(argumentos);
  const casos = JSON.parse(readFileSync(o.casos, "utf8"));
  const plan = seleccionar(casos, o);
  const salida = destinos(o.salida);
  if (o.validar) {
    const total = (lista) => lista.reduce((n, e) => n + e.casos.length, 0);
    console.log(
      `Selección válida: ${total(plan.lecturas)} lecturas, ${total(plan.escrituras)} escrituras`,
    );
    return 0;
  }
  if (o.verificar) {
    const temporal = mkdtempSync(join(tmpdir(), "grabar-fixtures-"));
    try {
      const nueva = destinos(temporal);
      await grabar(plan, nueva);
      const diferencias = [];
      if (plan.lecturas.length || plan.noEndpoints) {
        diferencias.push(...comparar(salida.lecturas, nueva.lecturas, o));
      }
      if (plan.escrituras.length) {
        diferencias.push(
          ...comparar(salida.escrituras, nueva.escrituras, o).map((d) => `escrituras/${d}`),
        );
      }
      if (diferencias.length > 0) {
        console.error(
          `grabar-fixtures --verificar: ${diferencias.length} fotografía(s) distinta(s):`,
        );
        for (const d of diferencias) console.error(`  - ${d}`);
        return 1;
      }
      console.log("grabar-fixtures --verificar: todas las fotografías son iguales");
      return 0;
    } finally {
      rmSync(temporal, { recursive: true, force: true });
    }
  }
  const escritos = await grabar(plan, salida);
  // Solo se da formato a lo que queda en el repo (scripts/format no toca
  // archivos de fuera); la comparación de --verificar no depende del formato.
  const enElRepo = !relative(RAIZ, salida.lecturas).startsWith("..");
  if (escritos.length > 0 && enElRepo) {
    const formato = spawnSync("bash", [join(RAIZ, "scripts/format"), ...escritos], {
      cwd: RAIZ,
      encoding: "utf8",
    });
    if (formato.status !== 0) {
      console.error(`grabar-fixtures: el formato falló:\n${formato.stdout}${formato.stderr}`);
      return 1;
    }
  }
  console.log(`grabar-fixtures: ${escritos.length} archivo(s) grabados`);
  return 0;
}

const esPrincipal = process.argv[1] && resolve(process.argv[1]) === fileURLToPath(import.meta.url);
if (esPrincipal) {
  principal(process.argv.slice(2))
    .then((codigo) => process.exit(codigo))
    .catch((error) => {
      console.error(`grabar-fixtures: ${error.message}`);
      process.exit(1);
    });
}
