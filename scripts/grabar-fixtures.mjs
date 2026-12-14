// grabar-fixtures.mjs — El grabador de fotografías del PHP legacy
// (specs/migracion-inventario-legacy, R15–R25). Se llama desde
// scripts/grabar-fixtures, que valida las opciones antes (R16).
//
// Solo usa módulos integrados de Node (fetch, node:fs, node:crypto,
// node:child_process). Habla con Docker únicamente con
// `docker compose -f compose.fixtures.yml …` y con un entorno sin variables
// de conexión: no hay forma de apuntarlo a otra base.

import { spawnSync } from "node:child_process";
import { mkdirSync, readFileSync, writeFileSync } from "node:fs";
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
  };
}

function escribir(salida, relativa, datos, escritos) {
  const ruta = join(salida, relativa);
  mkdirSync(dirname(ruta), { recursive: true });
  writeFileSync(ruta, `${JSON.stringify(datos, null, 2)}\n`);
  escritos.push(ruta);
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
      for (const caso of endpoint.casos) {
        const foto = await grabarCaso(endpoint, caso, contexto);
        escribir(salida, join(dir, `${caso.caso}.json`), foto, escritos);
      }
    }
  } finally {
    apagar();
  }
  return escritos;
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
  if (o.verificar) throw new Error("--verificar todavía no está disponible");
  const escritos = await grabar({ casos, salida: o.salida, solo: o.solo });
  if (escritos.length > 0) {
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
