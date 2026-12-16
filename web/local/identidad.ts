// R30: solo se registra en el servidor local. La API resuelve el rol y los
// clientes del usuario sintético exactamente como en una sesión de Clerk.
import { generateKeyPairSync, randomUUID, sign } from "node:crypto";
import type { IncomingMessage, ServerResponse } from "node:http";
import type { Plugin } from "vite";

const jwks = "/.well-known/jwks.json";
const emitir = "/__local/token";

function codificar(valor: object) {
  return Buffer.from(JSON.stringify(valor)).toString("base64url");
}

function crearEmisor(origen: string) {
  const { publicKey, privateKey } = generateKeyPairSync("rsa", { modulusLength: 2048 });
  const kid = randomUUID();
  const cabecera = codificar({ alg: "RS256", typ: "JWT", kid });
  const publica = { ...publicKey.export({ format: "jwk" }), kid, alg: "RS256", use: "sig" };

  function firmar(sub: string) {
    const ahora = Math.floor(Date.now() / 1000);
    const carga = codificar({
      iss: origen,
      azp: origen,
      sub,
      sid: "sess_" + randomUUID(),
      jti: randomUUID(),
      iat: ahora,
      nbf: ahora - 10,
      exp: ahora + 300,
      sts: "active",
      fva: [3, 3],
      v: 2,
    });
    const datos = cabecera + "." + carga;
    return datos + "." + sign("RSA-SHA256", Buffer.from(datos), privateKey).toString("base64url");
  }

  return { publica, firmar };
}

function responder(res: ServerResponse, estado: number, datos: object) {
  res.statusCode = estado;
  res.setHeader("Content-Type", "application/json; charset=utf-8");
  res.setHeader("Cache-Control", "no-store");
  res.end(JSON.stringify(datos));
}

async function leerPerfil(req: IncomingMessage) {
  const partes: Buffer[] = [];
  let bytes = 0;
  // El límite también vale para cuerpos enviados sin Content-Length.
  for await (const parte of req.iterator({ destroyOnReturn: false })) {
    bytes += parte.length;
    if (bytes > 1024) {
      req.resume();
      return;
    }
    partes.push(parte);
  }
  const datos: unknown = JSON.parse(Buffer.concat(partes).toString("utf8"));
  if (datos && typeof datos === "object" && "perfil" in datos && Object.keys(datos).length === 1) {
    return datos.perfil;
  }
}

export function identidadLocal(puerto: 5174 | 5175 = 5174): Plugin {
  const host = "127.0.0.1:" + puerto;
  const origen = "http://" + host;
  return {
    name: "tracker-identidad-local",
    apply: "serve",
    enforce: "pre",
    configureServer(servidor) {
      const emisor = crearEmisor(origen);
      servidor.middlewares.use(async (req, res, siguiente) => {
        if (req.url !== jwks && req.url !== emitir) return siguiente();
        if (req.headers.host !== host) return responder(res, 403, { error: "Host no permitido" });
        if (req.method !== (req.url === jwks ? "GET" : "POST")) {
          return responder(res, 405, { error: "Método no permitido" });
        }
        if (req.url === jwks) return responder(res, 200, { keys: [emisor.publica] });
        if (req.headers.origin !== origen)
          return responder(res, 403, { error: "Origen no permitido" });
        const tipo = req.headers["content-type"]?.split(";", 1)[0]?.trim().toLowerCase();
        if (tipo !== "application/json") return responder(res, 415, { error: "Se requiere JSON" });

        const perfil = await leerPerfil(req).catch(() => undefined);
        let usuario: string;
        if (perfil === "monitoreo") usuario = "user_escenario2";
        else if (perfil === "cliente") usuario = "user_escenario4";
        else if (puerto === 5175 && perfil === "administracion") usuario = "user_escenario1";
        else if (puerto === 5175 && perfil === "edicion") usuario = "user_escenario5";
        else return responder(res, 400, { error: "Perfil inválido" });
        responder(res, 200, { token: emisor.firmar(usuario) });
      });
    },
  };
}
