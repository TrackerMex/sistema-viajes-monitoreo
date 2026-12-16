// Migración de monitoreo, R1–R3, R6–R9, R12, R30, R31, R38 y R39.
// Con la instancia de escritura sintética en marcha, desde la raíz:
// pnpm --dir web exec node local/verificar-monitoreo.mjs
import assert from "node:assert/strict";
import { randomUUID } from "node:crypto";
import { chromium, expect } from "@playwright/test";

// api/tests/fixtures/paridad/escenario.sql:80,107–121. El lector de Bajío
// puede consultar este mismo viaje, pero nunca su bitácora ni la captura.
const origen = "http://127.0.0.1:5175";
const folio = "LB-0202";
const detalle = "/api/v2/viajes/5";
const notas = detalle + "/notas";
const gps = detalle + "/tramos/12/gps";
const nota = "Prueba local de monitoreo " + randomUUID();

const navegador = await chromium.launch();
const contexto = await navegador.newContext({
  baseURL: origen,
  viewport: { width: 1440, height: 900 },
  serviceWorkers: "block",
});
const pagina = await contexto.newPage();
pagina.setDefaultTimeout(10_000);
let paso = "abrir la instancia local de escritura";
const fallos = new Set();
const escrituras = [];

// Sin respuestas simuladas. Además del emisor local solo se permiten las
// dos escrituras previstas, una vez cada una y después de validar la sesión.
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

const region = (name) => pagina.getByRole("region", { name, exact: true });
const boton = (name) => pagina.getByRole("button", { name, exact: true });
const bitacora = region("Bitácora del viaje");
const captura = region("Captura de seguimiento");
const ubicacion = captura.getByRole("combobox", { name: "Ubicación correcta", exact: true });
const respuestaDe = (ruta, metodo = "GET") =>
  pagina.waitForResponse(
    (r) => new URL(r.url()).pathname === ruta && r.request().method() === metodo,
  );

async function entrar(perfil) {
  paso = "entrar como " + perfil + " y verificar la fase";
  const [sesion, fase] = await Promise.all([
    respuestaDe("/api/v2/auth/yo"),
    respuestaDe("/api/v2/fase"),
    boton("Entrar como " + perfil).click(),
  ]);
  assert.equal(sesion.status(), 200);
  assert.equal(fase.status(), 200);
  const estado = await fase.json();
  assert.equal(estado.escritura_nativa, true);
  assert.equal(estado.solo_lectura, false);
  const { usuario } = await sesion.json();
  assert.equal(usuario.rol, perfil === "monitorista" ? "monitorista" : "cliente_lector");
  return usuario;
}

async function leerDetalle(navegar) {
  const [respuesta] = await Promise.all([respuestaDe(detalle), navegar()]);
  assert.equal(respuesta.status(), 200);
  const { viaje } = await respuesta.json();
  assert.equal(viaje.id, 5);
  assert.equal(viaje.folio, folio);
  assert.equal(viaje.cliente_id, 2);
  assert.equal(viaje.estado, "en_curso");
  const tramo = viaje.tramos.find((t) => t.id === 12);
  assert.equal(tramo?.tramo_numero, 1);
  assert.equal(tramo.estado, "en_curso");
  await expect(pagina.getByRole("heading", { name: "Viaje " + folio, exact: true })).toBeVisible();
  await expect(captura).toContainText(folio + " · Tramo 1");
  await expect(bitacora).toBeVisible();
  return { viaje, tramo };
}

async function guardar(metodo, ruta, control, codigo) {
  permitida = metodo + " " + ruta;
  const [respuesta] = await Promise.all([respuestaDe(ruta, metodo), control.click()]);
  assert.equal(respuesta.status(), codigo);
  return respuesta.json();
}

async function verificarMonitoreo() {
  const usuario = await entrar("monitorista");
  paso = "abrir el tramo en curso desde Viajes";
  await expect(region("Indicadores de hoy")).toBeVisible();
  await pagina.getByRole("link", { name: "Viajes", exact: true }).click();
  const enlace = region("Listado de viajes").getByRole("link", { name: folio, exact: true });
  const inicial = await leerDetalle(() => enlace.click());

  paso = "añadir la nota y comprobar su autor en la bitácora";
  // Con la bitácora vacía también hay un botón en el estado vacío.
  await bitacora.getByRole("button", { name: "Añadir nota" }).first().click();
  const dialogo = pagina.getByRole("dialog", { name: "Añadir nota" });
  await expect(dialogo).toContainText(folio);
  await expect(dialogo).toContainText("No podrás editarla ni borrarla");
  await dialogo.getByRole("textbox", { name: "Nota", exact: true }).fill(nota);
  const alta = await guardar(
    "POST",
    notas,
    dialogo.getByRole("button", { name: "Guardar nota" }),
    201,
  );
  await expect(dialogo).toBeHidden();
  const fila = bitacora.getByRole("listitem").filter({ hasText: nota });
  await expect(fila).toHaveCount(1);
  await expect(fila).toContainText(usuario.nombre);

  paso = "cambiar la validación GPS y esperar la actualización del detalle";
  await expect(ubicacion).toBeEnabled();
  // Alternar el valor también ejercita un cambio real si se repite el ensayo.
  const nuevo = (await ubicacion.inputValue()) === "ok" ? "pending" : "ok";
  const camaras = captura.getByLabel("Cámaras", { exact: true });
  await camaras.selectOption("na");
  await ubicacion.selectOption(nuevo);
  const [cambio, actualizado] = await Promise.all([
    guardar("PUT", gps, captura.getByRole("button", { name: "Guardar GPS" }), 200),
    respuestaDe(detalle),
  ]);
  assert.equal(actualizado.status(), 200);
  assert.notEqual(cambio.version, alta.version);

  paso = "recargar y verificar persistencia de la nota y los seis conceptos GPS";
  const { viaje, tramo } = await leerDetalle(() => pagina.reload());
  assert.equal(viaje.version, cambio.version);
  assert.equal(viaje.eventos.total, inicial.viaje.eventos.total + 2);
  const eventos = viaje.eventos.eventos;
  assert.ok(
    eventos.some(
      (e) =>
        e.id === alta.id &&
        e.accion === "nota_agregada" &&
        e.actor_nombre === usuario.nombre &&
        e.despues?.texto === nota,
    ),
  );
  assert.equal(eventos[0].accion, "gps");
  assert.equal(eventos[0].tramo_numero, 1);
  assert.ok(Number.isFinite(Date.parse(tramo.gps_timestamp)));
  const conceptos = JSON.parse(tramo.gps_estado);
  assert.equal(conceptos.length, 6);
  assert.equal(conceptos.find((c) => c.key === "ubicacion_correcta")?.status, nuevo);
  assert.equal(conceptos.find((c) => c.key === "camara")?.status, "na");
  await expect(camaras).toHaveValue("na");
  await expect(ubicacion).toHaveValue(nuevo);
  await expect(captura).toContainText("Última validación");
  await expect(fila).toHaveCount(1);
  await boton("Menú de la cuenta").click();
  await pagina.getByRole("menuitem", { name: "Cerrar sesión" }).click();
  await expect(boton("Entrar como cliente")).toBeVisible();
}

async function verificarCliente() {
  const [usuario, listado] = await Promise.all([entrar("cliente"), respuestaDe("/api/v2/viajes")]);
  paso = "comprobar el aislamiento del mismo viaje en Mis viajes";
  assert.deepEqual(
    usuario.clientes.map((cliente) => cliente.id),
    [2],
  );
  assert.equal(listado.status(), 200);
  const { viajes } = await listado.json();
  const propio = viajes.find((v) => v.id === 5);
  assert.equal(propio?.folio, folio);
  assert.ok(viajes.every((v) => v.cliente_id === 2 && !Object.hasOwn(v, "eventos")));
  assert.ok(!JSON.stringify(viajes).includes(nota));
  await region("Viajes de la empresa").getByRole("button").filter({ hasText: folio }).click();
  await expect(region("Resumen del viaje")).toContainText(folio);
  await expect(region("Programado vs. real")).toBeVisible();
  await expect(pagina.locator("body")).not.toContainText(nota);
  await expect(
    pagina.getByRole("button", { name: /Añadir nota|Guardar GPS|Guardar seguimiento/ }),
  ).toHaveCount(0);
  await expect(bitacora).toHaveCount(0);
  await expect(captura).toHaveCount(0);

  paso = "rechazar el acceso directo del cliente al detalle de monitoreo";
  await pagina.goto("/viajes/5");
  await expect(pagina.getByText(/Sin permiso|No tienes permiso para esta acción/)).toBeVisible();
  await expect(pagina.getByRole("link", { name: "Ir a Mis viajes" })).toBeVisible();
  await expect(bitacora).toHaveCount(0);
  await expect(captura).toHaveCount(0);
  await expect(pagina.locator("body")).not.toContainText(nota);
}

try {
  await pagina.goto("/");
  await verificarMonitoreo();
  await verificarCliente();
  paso = "validar las peticiones del recorrido";
  assert.deepEqual(escrituras, ["POST " + notas, "PUT " + gps]);
  assert.equal(fallos.size, 0);
  process.stdout.write("Monitoreo OK · Nota y GPS persistentes, acceso de cliente restringido.\n");
} catch (error) {
  // Nunca imprimir respuestas, cabeceras, tokens ni contenido de la nota.
  process.stderr.write(`Monitoreo falló al ${paso} (${error.name}).\n`);
  for (const fallo of fallos) process.stderr.write(fallo + "\n");
  process.exitCode = 1;
} finally {
  await navegador.close();
}
