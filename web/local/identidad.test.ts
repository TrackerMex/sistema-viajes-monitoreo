import assert from "node:assert/strict";
import { createPublicKey, verify } from "node:crypto";
import { Readable } from "node:stream";
import { test } from "node:test";

import { identidadLocal } from "./identidad.ts";

const host = "127.0.0.1:5174";
const origen = "http://" + host;
const jwks = "/.well-known/jwks.json";
const emitir = "/__local/token";
const cabeceras = { host, origin: origen, "content-type": "application/json" };

// Se instala el hook de Vite con un transporte en memoria, sin abrir puertos.
function iniciar(puerto: 5174 | 5175 = 5174) {
  const plugin = identidadLocal(puerto);
  assert.equal(plugin.apply, "serve");
  const instalar = plugin.configureServer;
  if (typeof instalar !== "function") throw new Error("Falta el middleware de identidad");
  let atender: (req: unknown, res: unknown, next: () => void) => void;
  Reflect.apply(instalar, {}, [
    {
      middlewares: {
        use: (fn: typeof atender) => {
          atender = fn;
        },
      },
    },
  ]);

  return async function pedir(
    url: string,
    method: string,
    headers: Record<string, string>,
    cuerpo = "",
  ) {
    const req = Object.assign(Readable.from([Buffer.from(cuerpo)]), { url, method, headers });
    let paso = false;
    let texto = "";
    const salida = new Headers();
    const res = {
      statusCode: 200,
      setHeader(nombre: string, valor: string) {
        salida.set(nombre, valor);
      },
      end(valor = "") {
        texto = valor;
      },
    };
    await atender(req, res, () => {
      paso = true;
    });
    assert.equal(salida.has("Access-Control-Allow-Origin"), false);
    if (!paso) assert.equal(salida.get("Cache-Control"), "no-store");
    return { estado: res.statusCode, texto, paso, salida };
  };
}

const pedir = iniciar();

test("R30 el JWKS solo publica la parte pública y cambia al reiniciar Vite", async () => {
  const respuesta = await pedir(jwks, "GET", { host });
  assert.equal(respuesta.estado, 200);
  assert.match(respuesta.salida.get("Content-Type") ?? "", /^application\/json/);
  const { keys } = JSON.parse(respuesta.texto);
  assert.equal(keys.length, 1);
  assert.deepEqual(Object.keys(keys[0]).sort(), ["alg", "e", "kid", "kty", "n", "use"]);
  assert.equal(keys[0].use, "sig");
  assert.equal(keys[0].alg, "RS256");
  assert.equal(keys[0].kty, "RSA");
  const siguiente = JSON.parse((await iniciar()(jwks, "GET", { host })).texto).keys[0];
  assert.notEqual(siguiente.kid, keys[0].kid);
  assert.notEqual(siguiente.n, keys[0].n);
});

for (const [perfil, usuario] of [
  ["monitoreo", "user_escenario2"],
  ["cliente", "user_escenario4"],
]) {
  test(
    "R30 verifica con el JWKS la firma, el segundo factor y los cinco minutos de " + perfil,
    async () => {
      const [publica] = JSON.parse((await pedir(jwks, "GET", { host })).texto).keys;
      const inicio = Math.floor(Date.now() / 1000);
      const respuesta = await pedir(emitir, "POST", cabeceras, JSON.stringify({ perfil }));
      assert.equal(respuesta.estado, 200);
      assert.match(respuesta.salida.get("Content-Type") ?? "", /^application\/json/);
      const datos = JSON.parse(respuesta.texto);
      assert.deepEqual(Object.keys(datos), ["token"]);
      const partes: string[] = datos.token.split(".");
      const [encabezado, carga, firma] = partes;
      assert.ok(partes.length === 3 && encabezado && carga && firma);
      assert.ok(
        verify(
          "RSA-SHA256",
          Buffer.from(encabezado + "." + carga),
          createPublicKey({ format: "jwk", key: publica }),
          Buffer.from(firma, "base64url"),
        ),
      );
      const header = JSON.parse(Buffer.from(encabezado, "base64url").toString());
      assert.equal(header.alg, "RS256");
      assert.equal(header.kid, publica.kid);
      const jwt = JSON.parse(Buffer.from(carga, "base64url").toString());
      assert.equal(jwt.sub, usuario);
      assert.equal(jwt.iss, origen);
      assert.equal(jwt.azp, origen);
      assert.equal(jwt.v, 2);
      assert.equal(jwt.sts, "active");
      assert.deepEqual(jwt.fva, [3, 3]);
      assert.match(jwt.sid, /^sess_.+/);
      assert.ok(jwt.jti);
      assert.ok(jwt.iat >= inicio && jwt.iat <= Math.floor(Date.now() / 1000));
      assert.equal(jwt.exp - jwt.iat, 300);
      assert.ok(jwt.nbf <= jwt.iat);
      assert.equal("rol" in jwt || "clientes" in jwt, false);
    },
  );
}

test("R30 limita Host, Origin, método y tipo sin habilitar CORS ni pasar a la SPA", async () => {
  for (const [ruta, metodo, headers] of [
    [jwks, "GET", { host: "localhost:5174" }],
    [jwks, "POST", cabeceras],
    [emitir, "GET", cabeceras],
    [emitir, "OPTIONS", cabeceras],
    [emitir, "POST", { ...cabeceras, host: "127.0.0.1:5173" }],
    [emitir, "POST", { ...cabeceras, origin: origen + ".otro" }],
    [emitir, "POST", { host, "content-type": "application/json" }],
    [emitir, "POST", { host, origin: origen }],
    [emitir, "POST", { ...cabeceras, "content-type": "text/plain" }],
    [emitir, "POST", { ...cabeceras, "content-type": "application/jsonp" }],
  ] as const) {
    const r = await pedir(ruta, metodo, headers, '{"perfil":"cliente"}');
    assert.equal(r.paso, false);
    assert.ok(r.estado >= 400 && r.estado < 500);
    assert.ok(!r.texto.includes("token"));
  }
  assert.ok((await pedir("/api/v2/fase", "GET", { host })).paso);
});

test("R30 rechaza cuerpos inválidos, perfiles inventados, campos extra y exceso de tamaño", async () => {
  for (const cuerpo of [
    "",
    "{",
    "null",
    "[]",
    "{}",
    '{"perfil":"admin"}',
    '{"perfil":"administracion"}',
    '{"perfil":"edicion"}',
    '{"perfil":["cliente"]}',
    '{"perfil":"cliente","sub":"user_escenario2"}',
    " ".repeat(8192) + '{"perfil":"cliente"}',
  ]) {
    const r = await pedir(emitir, "POST", cabeceras, cuerpo);
    assert.ok(r.estado === 400 || r.estado === 413);
    assert.ok(!r.texto.includes("token"));
  }
});

test("R1 R2 en monitoreo local el host y el emisor aíslan las sesiones de lectura", async () => {
  const escribir = iniciar(5175);
  const hostEscritura = "127.0.0.1:5175";
  const origenEscritura = "http://" + hostEscritura;
  const propias = { ...cabeceras, host: hostEscritura, origin: origenEscritura };
  const cuerpo = JSON.stringify({ perfil: "monitoreo" });
  assert.equal((await escribir(jwks, "GET", { host })).estado, 403);
  assert.equal((await pedir(jwks, "GET", { host: hostEscritura })).estado, 403);
  assert.equal(
    (await escribir(emitir, "POST", { ...propias, origin: origen }, cuerpo)).estado,
    403,
  );
  assert.equal(
    (await pedir(emitir, "POST", { ...cabeceras, origin: origenEscritura }, cuerpo)).estado,
    403,
  );
  const llaves = await escribir(jwks, "GET", { host: hostEscritura });
  assert.equal(llaves.estado, 200);
  const [publica] = JSON.parse(llaves.texto).keys;
  const [otra] = JSON.parse((await pedir(jwks, "GET", { host })).texto).keys;
  for (const [perfil, usuario] of [
    ["monitoreo", "user_escenario2"],
    ["cliente", "user_escenario4"],
    ["administracion", "user_escenario1"],
    ["edicion", "user_escenario5"],
  ]) {
    const respuesta = await escribir(emitir, "POST", propias, JSON.stringify({ perfil }));
    assert.equal(respuesta.estado, 200);
    const { token } = JSON.parse(respuesta.texto);
    const [cabecera, datos, firma] = token.split(".");
    const jwt = JSON.parse(Buffer.from(datos, "base64url").toString());
    assert.equal(jwt.sub, usuario);
    assert.equal(jwt.iss, origenEscritura);
    assert.equal(jwt.azp, origenEscritura);
    assert.deepEqual(jwt.fva, [3, 3]);
    assert.equal("rol" in jwt || "clientes" in jwt, false);
    const verificar = (key: JsonWebKey) =>
      verify(
        "RSA-SHA256",
        Buffer.from(cabecera + "." + datos),
        createPublicKey({ format: "jwk", key }),
        Buffer.from(firma, "base64url"),
      );
    assert.ok(verificar(publica));
    assert.ok(!verificar(otra));
  }
  assert.equal((await escribir(emitir, "POST", propias, '{"perfil":"admin"}')).estado, 400);
});

test("R1 R2 Vite local separa los puertos, el proxy y la caché de cada modo", async () => {
  const { default: configurar } = await import("./vite.config.ts");
  if (typeof configurar !== "function") throw new Error("Falta la configuración local de Vite");
  const lectura = await configurar({ command: "serve", mode: "development" });
  const escritura = await configurar({ command: "serve", mode: "monitoreo" });
  for (const [config, puerto, api] of [
    [lectura, 5174, 8181],
    [escritura, 5175, 8182],
  ] as const) {
    assert.equal(config.server?.host, "127.0.0.1");
    assert.equal(config.server?.port, puerto);
    assert.equal(config.server?.strictPort, true);
    assert.equal(config.server?.cors, false);
    assert.equal(config.envDir, false);
    assert.equal(config.server?.proxy?.["/api/v2"], "http://127.0.0.1:" + api);
  }
  assert.notEqual(lectura.cacheDir, escritura.cacheDir);
  assert.throws(() => configurar({ command: "build", mode: "monitoreo" }), /no genera artefactos/);
});
