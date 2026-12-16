// Solicitudes de edición del cliente (migracion-escritura-monitoreo,
// R25-R26 y R33) contra la instancia local de escritura en 127.0.0.1:5175.
// Flujo real de navegador, acotado al despacho LB-0701 del escenario local
// (db/dev/monitoreo-local.sql): el editor (`cliente_editor`) propone cambiar
// su destino con un motivo único, la solicitud aparece en su lista propia y
// el administrador la aplica en la bandeja; al final se comprueba el nuevo
// destino en el detalle del viaje. Ejecutar con la instancia sintética
// en marcha, desde la raíz.
// pnpm --dir web exec node local/verificar-solicitudes.mjs
import assert from "node:assert/strict";
import { randomUUID } from "node:crypto";
import { chromium, expect } from "@playwright/test";

const origen = "http://127.0.0.1:5175";
assert.equal(new URL(origen).hostname, "127.0.0.1", "solo loopback");
const folio = "LB-0701";
const clienteDelEscenario = 2;
const motivo = "Verificación local de solicitudes " + randomUUID();

const navegador = await chromium.launch();
const contexto = await navegador.newContext({
  baseURL: origen,
  viewport: { width: 1440, height: 900 },
  serviceWorkers: "block",
});
const pagina = await contexto.newPage();
pagina.setDefaultTimeout(15_000);
let paso = "abrir la instancia local de escritura";
const fallos = new Set();
const escrituras = [];
const esperadas = [];

function permitir(operacion) {
  permitida = operacion;
  esperadas.push(operacion);
}

// Sin llamadas externas ni respuestas simuladas: solo se permiten las dos
// escrituras previstas (proponer y aplicar), una vez cada una y en orden.
let permitida;
await contexto.route("**/*", (ruta) => {
  const peticion = ruta.request();
  const url = new URL(peticion.url());
  if (url.origin !== origen) {
    fallos.add("Solicitud externa bloqueada");
    return ruta.abort();
  }
  if (url.pathname.startsWith("/api/") && !["GET", "HEAD"].includes(peticion.method())) {
    const operacion = peticion.method() + " " + url.pathname;
    if (operacion !== permitida) {
      fallos.add("Escritura inesperada o repetida");
      return ruta.abort();
    }
    escrituras.push(operacion);
    permitida = undefined;
  }
  return ruta.continue();
});
pagina.on("pageerror", () => fallos.add("Error de JavaScript"));
pagina.on("response", (respuesta) => {
  const ruta = new URL(respuesta.url()).pathname;
  if (
    respuesta.status() >= 500 ||
    ((ruta.startsWith("/api/") || ruta === "/__local/token") && !respuesta.ok())
  ) {
    fallos.add(`HTTP ${respuesta.status()} en ${ruta}`);
  }
});

const boton = (name) => pagina.getByRole("button", { name, exact: true });
const respuestaDe = (ruta, metodo = "GET") =>
  pagina.waitForResponse(
    (r) => new URL(r.url()).pathname === ruta && r.request().method() === metodo,
  );

async function entrar(textoBoton, rolEsperado) {
  paso = "entrar con «" + textoBoton + "» y verificar la fase";
  const [sesion, fase] = await Promise.all([
    respuestaDe("/api/v2/auth/yo"),
    respuestaDe("/api/v2/fase"),
    boton(textoBoton).click(),
  ]);
  assert.equal(sesion.status(), 200);
  assert.equal(fase.status(), 200);
  const estado = await fase.json();
  assert.equal(estado.escritura_nativa, true);
  assert.equal(estado.solo_lectura, false);
  const { usuario } = await sesion.json();
  assert.equal(usuario.rol, rolEsperado);
  return usuario;
}

async function salir() {
  paso = "cerrar la sesión de la pestaña";
  await boton("Menú de la cuenta").click();
  await pagina.getByRole("menuitem", { name: "Cerrar sesión" }).click();
  await expect(boton("Entrar como editor de cliente")).toBeVisible();
}

async function verificarConEditor() {
  const usuario = await entrar("Entrar como editor de cliente", "cliente_editor");
  assert.deepEqual(
    usuario.clientes.map((cliente) => cliente.id),
    [clienteDelEscenario],
  );

  paso = "abrir Mis solicitudes y localizar el despacho LB-0701";
  const [propias, despachosRespuesta] = await Promise.all([
    respuestaDe("/api/v2/solicitudes-edicion/propias"),
    respuestaDe("/api/v2/despachos"),
    pagina.goto("/mis-solicitudes"),
  ]);
  assert.equal(propias.status(), 200);
  assert.equal(despachosRespuesta.status(), 200);
  const { despachos } = await despachosRespuesta.json();
  const candidatos = despachos.filter((despacho) => despacho.folio === folio);
  assert.equal(candidatos.length, 1, "un solo despacho LB-0701 para el editor");
  const despacho = candidatos[0];
  assert.equal(despacho.cliente_id, clienteDelEscenario);
  assert.equal(
    despacho.puede_solicitar_edicion,
    true,
    "El despacho de prueba debe estar disponible",
  );
  assert.ok(despacho.campos_solicitables.includes("destino"));
  assert.equal(typeof despacho.version, "string");
  assert.ok(despacho.version.length > 0);
  // Alternar entre dos destinos: la verificación se puede repetir sin que
  // el segundo intento pida un cambio vacío.
  const nuevoDestino =
    despacho.destino === "Patio Guadalajara" ? "Patio Querétaro" : "Patio Guadalajara";
  assert.notEqual(despacho.destino, nuevoDestino);

  paso = "elegir el despacho y proponer el destino nuevo";
  await pagina.getByLabel("Despacho", { exact: true }).selectOption(String(despacho.id));
  await expect(boton("Proponer cambio")).toBeEnabled();
  await boton("Proponer cambio").click();
  const dialogo = pagina.getByRole("dialog", { name: "Solicitar cambio de programación" });
  await expect(dialogo).toContainText(folio);
  const destino = dialogo.getByLabel("Destino", { exact: true });
  await expect(destino).toHaveValue(despacho.destino ?? "");
  await destino.fill(nuevoDestino);
  await dialogo.getByLabel(/Motivo/).fill(motivo);

  paso = "enviar la solicitud y comprobarla en la lista propia";
  permitir("POST /api/v2/despachos/" + despacho.id + "/solicitudes-edicion");
  const [alta] = await Promise.all([
    pagina.waitForResponse(
      (r) =>
        new URL(r.url()).pathname === "/api/v2/despachos/" + despacho.id + "/solicitudes-edicion" &&
        r.request().method() === "POST",
    ),
    dialogo.getByRole("button", { name: "Enviar solicitud", exact: true }).click(),
  ]);
  assert.equal(alta.status(), 201);
  const creada = await alta.json();
  assert.equal(creada.estado, "pendiente");
  assert.equal(typeof creada.id, "number");
  await expect(dialogo).toBeHidden();

  const region = pagina.getByRole("region", { name: "Mis solicitudes", exact: true });
  await expect(region).toContainText(motivo);
  await expect(region).toContainText(nuevoDestino);
  await expect(region).toContainText("Pendiente");

  await salir();
  return { solicitudId: creada.id, nuevoDestino, despachoId: despacho.id };
}

async function verificarConAdministracion(solicitudId, nuevoDestino) {
  await entrar("Entrar como administrador", "admin");

  paso = "abrir la bandeja y localizar la solicitud por su motivo único";
  const [bandeja] = await Promise.all([
    respuestaDe("/api/v2/solicitudes-edicion"),
    pagina.goto("/solicitudes-edicion"),
  ]);
  assert.equal(bandeja.status(), 200);
  const { solicitudes } = await bandeja.json();
  const encontrada = solicitudes.find((solicitud) => solicitud.id === solicitudId);
  assert.ok(encontrada, "la solicitud creada está por atender en la bandeja");
  assert.equal(encontrada.estado, "pendiente");
  assert.equal(encontrada.folio, folio);

  paso = "aplicar la solicitud desde su tarjeta";
  const tarjeta = pagina.getByRole("listitem").filter({ hasText: motivo });
  await expect(tarjeta).toHaveCount(1);
  permitir("POST /api/v2/solicitudes-edicion/" + solicitudId + "/aplicaciones");
  await tarjeta.getByRole("button", { name: "Aplicar", exact: true }).click();
  const dialogo = pagina.getByRole("dialog", { name: "Aplicar solicitud" });
  await dialogo
    .getByLabel("Comentario", { exact: true })
    .fill("Verificación local de solicitudes.");
  const [aplicada] = await Promise.all([
    pagina.waitForResponse(
      (r) =>
        new URL(r.url()).pathname ===
          "/api/v2/solicitudes-edicion/" + solicitudId + "/aplicaciones" &&
        r.request().method() === "POST",
    ),
    dialogo.getByRole("button", { name: "Confirmar aplicación", exact: true }).click(),
  ]);
  assert.equal(aplicada.status(), 200);
  const resultado = await aplicada.json();
  assert.equal(resultado.id, solicitudId);
  assert.equal(resultado.estado, "aplicada");
  await expect(dialogo).toBeHidden();

  paso = "comprobar el destino aplicado en el detalle del viaje";
  await pagina.goto("/viajes");
  const buscador = pagina.getByLabel("Buscar en viajes", { exact: true });
  await buscador.fill(folio);
  const enlace = pagina
    .getByRole("region", { name: "Listado de viajes", exact: true })
    .getByRole("link", { name: folio, exact: true });
  await expect(enlace).toBeVisible();
  const [detalleRespuesta] = await Promise.all([
    pagina.waitForResponse((r) => /^\/api\/v2\/viajes\/\d+$/.test(new URL(r.url()).pathname)),
    enlace.click(),
  ]);
  assert.equal(detalleRespuesta.status(), 200);
  const { viaje } = await detalleRespuesta.json();
  assert.equal(viaje.folio, folio);
  const tramo = viaje.tramos.find((t) => t.tramo_numero === encontrada.tramo_numero);
  assert.equal(tramo.destino, nuevoDestino);
  await expect(pagina.getByRole("heading", { name: "Viaje " + folio, exact: true })).toBeVisible();
  await expect(pagina.locator("body")).toContainText(nuevoDestino);
}

try {
  await pagina.goto("/");
  const { solicitudId, nuevoDestino } = await verificarConEditor();
  await verificarConAdministracion(solicitudId, nuevoDestino);
  paso = "validar las peticiones del recorrido";
  assert.deepEqual(escrituras, esperadas);
  assert.equal(fallos.size, 0);
  process.stdout.write(
    "Solicitudes OK · Editor propuso el destino, administración aplicó y el detalle lo muestra.\n",
  );
} catch (error) {
  // Nunca imprimir respuestas, cabeceras, tokens ni el motivo con su uuid.
  process.stderr.write(`Solicitudes falló al ${paso} (${error.name}).\n`);
  for (const fallo of fallos) process.stderr.write(fallo + "\n");
  process.exitCode = 1;
} finally {
  await navegador.close();
}
