// R30. Con scripts/tracker-local en marcha, ejecutar desde la raíz con
// pnpm --dir web exec node local/verificar.mjs. Sin interceptar respuestas:
// tanto la sesión de Tracker como los viajes pasan por Axum y PostgreSQL.
import assert from "node:assert/strict";
import { chromium, expect } from "@playwright/test";

const origen = "http://127.0.0.1:5174";
const navegador = await chromium.launch();
const contexto = await navegador.newContext({
  baseURL: origen,
  serviceWorkers: "block",
});
const pagina = await contexto.newPage();
pagina.setDefaultTimeout(10_000);

const fallos = new Set();
let paso = "arrancar con bash scripts/tracker-local";

await contexto.route("**/*", (ruta) => {
  if (new URL(ruta.request().url()).origin === origen) return ruta.continue();
  fallos.add("solicitud externa bloqueada");
  return ruta.abort();
});
pagina.on("pageerror", () => fallos.add("error de JavaScript"));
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
const enlace = (name) => pagina.getByRole("link", { name, exact: true });
const boton = (name) => pagina.getByRole("button", { name, exact: true });
const respuestaDe = (ruta) =>
  pagina.waitForResponse((respuesta) => new URL(respuesta.url()).pathname === ruta);

async function entrar(perfil) {
  paso = `entrar como ${perfil} y consultar la fase de lectura`;
  const [sesion, fase] = await Promise.all([
    respuestaDe("/api/v2/auth/yo"),
    respuestaDe("/api/v2/fase"),
    boton(`Entrar como ${perfil}`).click(),
  ]);
  assert.equal(sesion.status(), 200);
  assert.equal(fase.status(), 200);
  const estado = await fase.json();
  assert.equal(estado.escritura_nativa, false);
  assert.equal(estado.solo_lectura, true);
  assert.ok(estado.ultimo_refresco);
  return (await sesion.json()).usuario;
}

async function salir() {
  paso = "cerrar sesión y volver al selector de perfiles";
  await boton("Menú de la cuenta").click();
  await pagina.getByRole("menuitem", { name: "Cerrar sesión" }).click();
  await expect(boton("Entrar como cliente")).toBeVisible();
  await expect(pagina.locator("body")).not.toContainText("LB-0202");
}

async function verificarMonitoreo() {
  const usuario = await entrar("monitorista");
  assert.equal(usuario.rol, "monitorista");
  paso = "consultar Inicio y Despacho";
  await expect(region("Indicadores de hoy")).toBeVisible();
  await enlace("Despacho").click();
  await expect(region("Cola de viajes")).toContainText("LB-0202");
  paso = "abrir el detalle desde Viajes";
  await enlace("Viajes").click();
  const lista = region("Listado de viajes");
  await expect(lista).toContainText("TN-0104");
  const [detalle] = await Promise.all([
    respuestaDe("/api/v2/viajes/5"),
    lista.getByRole("link", { name: "LB-0202" }).click(),
  ]);
  assert.equal(detalle.status(), 200);
  const { viaje } = await detalle.json();
  assert.equal(viaje.tramos[0].operador_monitoreo, "GEO-02");
  await expect(pagina.getByRole("heading", { name: "Viaje LB-0202" })).toBeVisible();
  await expect(region("Programado vs. real")).toBeVisible();
  await salir();
}

async function verificarCliente() {
  const [usuario, listado] = await Promise.all([entrar("cliente"), respuestaDe("/api/v2/viajes")]);
  paso = "comprobar la empresa y los viajes de Mis viajes";
  assert.equal(usuario.rol, "cliente_lector");
  assert.deepEqual(
    usuario.clientes.map((cliente) => cliente.id),
    [2],
  );
  assert.equal(listado.status(), 200);
  const { viajes } = await listado.json();
  assert.ok(viajes.every((viaje) => viaje.cliente_id === 2));
  const viaje = viajes.find((v) => v.id === 5);
  assert.ok(viaje?.tramos?.length);
  for (const tramo of viaje.tramos) {
    assert.ok(!Object.hasOwn(tramo, "operador_monitoreo"));
    for (const incidencia of tramo.incidencias ?? [])
      assert.ok(!Object.hasOwn(incidencia, "notas"));
  }
  await region("Viajes de la empresa").getByRole("button").filter({ hasText: "LB-0202" }).click();
  await expect(region("Resumen del viaje")).toContainText("LB-0202");
  await expect(region("Programado vs. real")).toBeVisible();
  await expect(pagina.locator("body")).not.toContainText(/TN-0104|GEO-02|Cambio de llanta/);
  await expect(enlace("Despacho")).toHaveCount(0);
  paso = "cambiar de perfil desde Mi cuenta sin conservar la ruta del grupo anterior";
  await boton("Menú de la cuenta").click();
  await pagina.getByRole("menuitem", { name: "Mi cuenta" }).click();
  await boton("Entrar como monitorista").click();
  await expect(region("Indicadores de hoy")).toBeVisible();
  await boton("Menú de la cuenta").click();
  await pagina.getByRole("menuitem", { name: "Mi cuenta" }).click();
  await boton("Entrar como cliente").click();
  await expect(region("Viajes de la empresa")).toBeVisible();
  await expect(enlace("Despacho")).toHaveCount(0);
  await salir();
}

try {
  for (const [width, height] of [
    [1440, 900],
    [390, 844],
  ]) {
    await pagina.setViewportSize({ width, height });
    await pagina.goto("/");
    await verificarMonitoreo();
    await verificarCliente();
  }
  paso = "avisar si el navegador bloquea el almacenamiento de la pestaña";
  await pagina.addInitScript(() => {
    Object.defineProperty(window, "sessionStorage", {
      get() {
        throw new DOMException("Bloqueado", "SecurityError");
      },
    });
  });
  await pagina.goto("/");
  await boton("Entrar como cliente").click();
  await expect(pagina.getByRole("alert")).toContainText("almacenamiento");
  paso = "verificar el tráfico y la ejecución del navegador";
  assert.equal(fallos.size, 0);
  process.stdout.write(
    "R30 OK · Inicio, Despacho, Viajes, detalle y Mis viajes con dos perfiles a 1440 y 390 px.\n",
  );
} catch (error) {
  // No registrar cuerpos de respuesta, cabeceras, tokens ni datos de usuario.
  process.stderr.write(`R30 falló al ${paso} (${error.name}).\n`);
  for (const fallo of fallos) process.stderr.write(`${fallo}\n`);
  process.exitCode = 1;
} finally {
  await navegador.close();
}
