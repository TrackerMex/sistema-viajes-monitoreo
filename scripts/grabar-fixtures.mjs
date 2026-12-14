// grabar-fixtures.mjs — El grabador de fotografías del PHP legacy
// (specs/migracion-inventario-legacy, R15–R25). Se llama desde
// scripts/grabar-fixtures, que valida las opciones antes (R16).
//
// Solo usa módulos integrados de Node (fetch, node:fs, node:crypto,
// node:child_process). Habla con Docker únicamente con
// `docker compose -f compose.fixtures.yml …` y con un entorno sin variables
// de conexión: no hay forma de apuntarlo a otra base.

import { spawnSync } from "node:child_process";
import { createHash } from "node:crypto";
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

// ── HTTP ────────────────────────────────────────────────────────────────

async function pedir({ metodo, app, ruta, consulta, cuerpo, token }) {
  const url = new URL(`${APPS[app]}/${ruta}`);
  for (const [clave, valor] of Object.entries(consulta ?? {})) {
    url.searchParams.set(clave, String(valor));
  }
  const encabezados = {};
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

async function grabar({ casos, salida, solo }) {
  const escritos = [];
  const endpoints = casos.endpoints.filter((e) => !solo || e.id === solo);
  if (solo && endpoints.length === 0) throw new Error(`${solo} no está en casos.json`);
  levantar();
  try {
    restaurar();
    const tokens = {};
    for (const nombre of Object.keys(casos.usuarios)) {
      tokens[nombre] = await iniciarSesion(casos.usuarios, nombre);
    }
    const contexto = { usuarios: casos.usuarios, tokens };
    for (const endpoint of endpoints) {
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
    if (!solo && casos.no_endpoints) {
      const { archivos, errores } = await noEndpoints(casos.no_endpoints);
      escribir(salida, "no-endpoints.json", { archivos }, escritos);
      if (errores.length > 0) throw new Error(`R25:\n  - ${errores.join("\n  - ")}`);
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

function jsonDe(dir) {
  const archivos = [];
  const recorrer = (actual) => {
    for (const nombre of readdirSync(actual)) {
      const ruta = join(actual, nombre);
      if (statSync(ruta).isDirectory()) recorrer(ruta);
      else if (nombre.endsWith(".json") && relative(dir, ruta) !== "casos.json") {
        archivos.push(relative(dir, ruta));
      }
    }
  };
  if (existsSync(dir)) recorrer(dir);
  return archivos.sort();
}

function comparar(versionada, nueva) {
  const diferencias = [];
  const a = jsonDe(versionada);
  const b = new Set(jsonDe(nueva));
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
  const o = { solo: null, casos: join(PARIDAD, "casos.json"), salida: PARIDAD, verificar: false };
  for (let i = 0; i < argumentos.length; i++) {
    const a = argumentos[i];
    if (a === "--solo") o.solo = argumentos[++i];
    else if (a === "--casos") o.casos = resolve(argumentos[++i]);
    else if (a === "--salida") o.salida = resolve(argumentos[++i]);
    else if (a === "--verificar") o.verificar = true;
    else throw new Error(`opción desconocida: ${a}`);
  }
  return o;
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
  if (o.verificar) {
    const temporal = mkdtempSync(join(tmpdir(), "grabar-fixtures-"));
    try {
      await grabar({ casos, salida: temporal, solo: o.solo });
      const diferencias = comparar(o.salida, temporal);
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
  const escritos = await grabar({ casos, salida: o.salida, solo: o.solo });
  // Solo se da formato a lo que queda en el repo (scripts/format no toca
  // archivos de fuera); la comparación de --verificar no depende del formato.
  const enElRepo = !relative(RAIZ, o.salida).startsWith("..");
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
  console.log(
    `grabar-fixtures: ${escritos.length} archivo(s) en ${relative(RAIZ, o.salida) || "."}`,
  );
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
