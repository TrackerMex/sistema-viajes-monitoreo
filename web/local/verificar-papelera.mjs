// Migración de monitoreo, R22–R24, R30, R33, R35 y R38.
// Con la instancia de escritura sintética en marcha, desde la raíz:
// pnpm --dir web exec node local/verificar-papelera.mjs
import assert from "node:assert/strict";
import { randomUUID } from "node:crypto";
import { chromium, expect } from "@playwright/test";

// db/dev/monitoreo-local.sql: viaje LB-0701 con operador Lucía Castillo, unidad LB-701 y 1 tramo.
const origen = "http://127.0.0.1:5175";
const folio = "LB-0701";
const motivo = "Papelera local " + randomUUID();

const navegador = await chromium.launch();
const contexto = await navegador.newContext({
  baseURL: origen,
  viewport: { width: 1440, height: 900 },
  serviceWorkers: "block",
});
const pagina = await contexto.newPage();
pagina.setDefaultTimeout(30_000); // el primer arranque en frío de Vite tarda en compilar rutas
let paso = "abrir la instancia local de escritura";
const fallos = new Set();
const escrituras = [];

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
const respuestaDe = (ruta, metodo = "GET") =>
  pagina.waitForResponse(
    (r) => new URL(r.url()).pathname === ruta && r.request().method() === metodo,
  );

async function entrarMonitorista() {
  paso = "entrar como monitorista y verificar la fase";
  const [sesion, fase] = await Promise.all([
    respuestaDe("/api/v2/auth/yo"),
    respuestaDe("/api/v2/fase"),
    boton("Entrar como monitorista").click(),
  ]);
  assert.equal(sesion.status(), 200);
  assert.equal(fase.status(), 200);
  const estado = await fase.json();
  assert.equal(estado.escritura_nativa, true);
  assert.equal(estado.solo_lectura, false);
  const { usuario } = await sesion.json();
  assert.equal(usuario.rol, "monitorista");
}

async function guardar(metodo, ruta, control) {
  permitida = metodo + " " + ruta;
  const [respuesta] = await Promise.all([respuestaDe(ruta, metodo), control.click()]);
  assert.ok([200, 201].includes(respuesta.status()));
  return respuesta.json();
}

async function leerViajeDesdeViajes() {
  // Directo a la lista filtrada por el folio: el enlace de la tabla solo
  // existe tras cargar la primera página, y «Viajes» de la navegación
  // vuelve a la lista sin filtro (LB-0701 puede quedar fuera de la vista).
  const [listaRespuesta] = await Promise.all([
    respuestaDe("/api/v2/viajes"),
    pagina.goto(`/viajes?q=${folio}`),
  ]);
  assert.equal(listaRespuesta.status(), 200);
  const enlace = region("Listado de viajes").getByRole("link", { name: folio });
  await expect(enlace).toBeVisible();
  const href = await enlace.getAttribute("href");
  assert.ok(href?.startsWith("/viajes/"));
  const rutaDetalle = "/api/v2" + href;

  const [respuesta] = await Promise.all([respuestaDe(rutaDetalle), enlace.click()]);
  assert.equal(respuesta.status(), 200);
  const { viaje } = await respuesta.json();
  assert.equal(viaje.folio, folio);
  assert.equal(viaje.cliente_id, 2);
  assert.equal(viaje.economico, "LB-701");
  assert.equal(viaje.operador, "Lucía Castillo");
  assert.equal(viaje.tramos.length, 1);
  const tramo = viaje.tramos[0];
  assert.equal(tramo.tramo_numero, 1);
  assert.equal(tramo.ruta, "LEO-QRO");
  await expect(pagina.getByRole("heading", { name: "Viaje " + folio, exact: true })).toBeVisible();
  return { viaje, tramo, rutaDetalle };
}

try {
  await pagina.goto("/");
  await entrarMonitorista();

  paso = "abrir LB-0701 y enviarlo a papelera con motivo único";
  const { viaje, tramo } = await leerViajeDesdeViajes();
  const rutaPapelera = `/api/v2/viajes/${viaje.id}/papelera`;

  await boton("Enviar viaje a la papelera").click();
  const dialogoEnviar = pagina.getByRole("dialog", { name: "Enviar viaje a la papelera" });
  await expect(dialogoEnviar).toContainText(folio);
  await expect(dialogoEnviar).toContainText("Tramo 1");
  // La etiqueta de Campo incluye «(obligatorio)»: el nombre accesible no es exacto.
  await dialogoEnviar.getByRole("textbox", { name: /Motivo de envío a la papelera/ }).fill(motivo);
  await guardar("POST", rutaPapelera, dialogoEnviar.getByRole("button", { name: "Confirmar" }));
  await pagina.waitForURL(/\/viajes\/?(\?.*)?$/);
  const [respLista] = await Promise.all([
    respuestaDe("/api/v2/papelera"),
    pagina.getByRole("link", { name: "Papelera", exact: true }).click(),
  ]);
  await expect(dialogoEnviar).toBeHidden();
  await expect(pagina.getByRole("heading", { name: "Papelera", exact: true })).toBeVisible();

  paso = "comprobar LB-0701 en /papelera";
  assert.equal(respLista.status(), 200);
  const dtoPapelera = await respLista.json();
  const elemento = dtoPapelera.elementos.find(
    (e) => e.folio === folio && e.viaje_id === viaje.id && e.eliminado_motivo === motivo,
  );
  assert.ok(elemento, "LB-0701 debe aparecer en papelera");
  assert.equal(elemento.puede_restaurar, true);
  assert.ok(elemento.tramos.includes(tramo.id));

  const tarjeta = pagina.locator("article").filter({ hasText: motivo });
  await expect(tarjeta).toHaveCount(1);
  await expect(tarjeta).toContainText(folio);
  await expect(tarjeta).toContainText("LB-701");

  paso = "restaurar LB-0701 desde la papelera";
  const rutaRestaurar = `/api/v2/papelera/${elemento.operacion}/restauraciones`;
  await tarjeta.getByRole("button", { name: "Restaurar", exact: true }).click();
  const dialogoRestaurar = pagina.getByRole("dialog", { name: "Restaurar desde la papelera" });
  await expect(dialogoRestaurar).toContainText(folio);
  // Igual que al enviar: registrar el GET de la lista antes del clic, para
  // no perder la respuesta de la invalidación posterior a la restauración.
  const listaTrasRestaurar = respuestaDe("/api/v2/papelera");
  await guardar(
    "POST",
    rutaRestaurar,
    dialogoRestaurar.getByRole("button", { name: "Confirmar restauración", exact: true }),
  );
  await listaTrasRestaurar;
  await expect(dialogoRestaurar).toBeHidden();
  await expect(tarjeta).toHaveCount(0);

  paso = "verificar LB-0701 visible de nuevo en Viajes con el mismo tramo";
  const restaurado = await leerViajeDesdeViajes();
  assert.equal(restaurado.viaje.id, viaje.id);
  assert.equal(restaurado.tramo.id, tramo.id);
  assert.equal(restaurado.tramo.salida_patio, tramo.salida_patio);
  assert.equal(restaurado.tramo.descarga_programada, tramo.descarga_programada);

  paso = "validar las peticiones del recorrido";
  assert.deepEqual(escrituras, ["POST " + rutaPapelera, "POST " + rutaRestaurar]);
  assert.equal(fallos.size, 0);
  process.stdout.write("Papelera OK · Envío y restauración de LB-0701 verificados.\n");
} catch (error) {
  process.stderr.write(`Papelera falló al ${paso} (${error.name}).\n`);
  for (const fallo of fallos) process.stderr.write(fallo + "\n");
  process.exitCode = 1;
} finally {
  await navegador.close();
}
