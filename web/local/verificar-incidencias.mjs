// Migración de monitoreo, R18–R21, R31, R32, R34, R38 y R39.
// Con la instancia de escritura sintética en marcha, desde la raíz:
// pnpm --dir web exec node local/verificar-incidencias.mjs
import assert from "node:assert/strict";
import { randomUUID } from "node:crypto";
import { chromium, expect } from "@playwright/test";

// api/tests/fixtures/paridad/escenario.sql:80,107–121.
const origen = "http://127.0.0.1:5175";
const folio = "LB-0202";
const detalle = "/api/v2/viajes/5";
const altaIncidencia = detalle + "/tramos/12/incidencias";
const marca = randomUUID();
const tipo = "Retraso " + marca.slice(0, 8);
const nota = "Incidencia local " + marca;

function hoyEnCdmx() {
  return new Intl.DateTimeFormat("en-CA", {
    timeZone: "America/Mexico_City",
    year: "numeric",
    month: "2-digit",
    day: "2-digit",
  }).format(new Date());
}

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
const respuestaDe = (ruta, metodo = "GET", conEstado) =>
  pagina.waitForResponse((r) => {
    const url = new URL(r.url());
    return (
      url.pathname === ruta &&
      (ruta !== "/api/v2/incidencias" || url.searchParams.get("limite") === "50") &&
      r.request().method() === metodo &&
      (!conEstado || url.searchParams.get("estado") === conEstado)
    );
  });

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
  const tramo = viaje.tramos.find((t) => t.id === 12);
  assert.equal(tramo?.tramo_numero, 1);
  await expect(pagina.getByRole("heading", { name: "Viaje " + folio, exact: true })).toBeVisible();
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

  paso = "abrir el viaje 5 y levantar una incidencia única en el tramo 12";
  await pagina.getByRole("link", { name: "Viajes", exact: true }).click();
  const enlace = region("Listado de viajes").getByRole("link", { name: folio, exact: true });
  const inicial = await leerDetalle(() => enlace.click());

  await boton("Registrar incidencia").click();
  const dialogo = pagina.getByRole("dialog", { name: "Registrar incidencia" });
  await expect(dialogo).toContainText(folio);
  await expect(dialogo).toContainText("Tramo 1");
  await dialogo.getByRole("textbox", { name: /^Tipo de incidencia/ }).fill(tipo);
  await dialogo.getByLabel("Fecha del hecho").fill(hoyEnCdmx());
  await dialogo.getByLabel("Hora del hecho").fill("10:30");
  await dialogo.getByRole("combobox", { name: "Severidad", exact: true }).selectOption("alta");
  await dialogo.getByRole("textbox", { name: "Notas", exact: true }).fill(nota);

  const alta = await guardar(
    "POST",
    altaIncidencia,
    dialogo.getByRole("button", { name: "Guardar incidencia", exact: true }),
    201,
  );
  await expect(dialogo).toBeHidden();
  const incidenciaId = alta.id;
  assert.ok(Number.isInteger(incidenciaId));
  const rutaEstado = `/api/v2/incidencias/viaje/${incidenciaId}/estado`;

  paso = "verificar la incidencia en /incidencias filtrando de forma determinista";
  const [respActivas] = await Promise.all([
    respuestaDe("/api/v2/incidencias", "GET", "activas"),
    pagina.getByRole("link", { name: /^Incidencias, \d+ activas?$/ }).click(),
  ]);
  assert.equal(respActivas.status(), 200);
  const dtoActivas = await respActivas.json();
  const activasInicial = dtoActivas.activas;
  assert.ok(activasInicial >= 1);

  const [respAbiertas] = await Promise.all([
    respuestaDe("/api/v2/incidencias", "GET", "abiertas"),
    boton("Abiertas").click(),
  ]);
  assert.equal(respAbiertas.status(), 200);
  const dtoAbiertas = await respAbiertas.json();
  assert.ok(dtoAbiertas.incidencias.some((i) => i.id === incidenciaId && i.estado === "abierta"));

  const tarjeta = pagina.getByRole("listitem").filter({ hasText: nota });
  await expect(tarjeta).toHaveCount(1);
  await expect(tarjeta).toContainText("Abierta");

  paso = "pasar la incidencia a en_seguimiento sin tocar otras filas";
  const [cambioSeg, respSeg] = await Promise.all([
    guardar("PUT", rutaEstado, tarjeta.getByRole("button", { name: "Dar seguimiento" }), 200),
    respuestaDe("/api/v2/incidencias"),
  ]);
  assert.equal(respSeg.status(), 200);
  assert.ok(cambioSeg.version);
  await expect(tarjeta).toHaveCount(0);

  const [respEnSeg] = await Promise.all([
    respuestaDe("/api/v2/incidencias", "GET", "en_seguimiento"),
    boton("En seguimiento").click(),
  ]);
  assert.equal(respEnSeg.status(), 200);
  const dtoEnSeg = await respEnSeg.json();
  assert.ok(
    dtoEnSeg.incidencias.some((i) => i.id === incidenciaId && i.estado === "en_seguimiento"),
  );
  await expect(tarjeta).toHaveCount(1);
  await expect(tarjeta).toContainText("En seguimiento");

  paso = "resolver la incidencia y verificar el contador de activas";
  const [cambioRes, respPostRes] = await Promise.all([
    guardar("PUT", rutaEstado, tarjeta.getByRole("button", { name: "Resolver" }), 200),
    respuestaDe("/api/v2/incidencias"),
  ]);
  assert.equal(respPostRes.status(), 200);
  const dtoPostRes = await respPostRes.json();
  assert.equal(dtoPostRes.activas, activasInicial - 1);
  assert.notEqual(cambioRes.version, cambioSeg.version);
  await expect(tarjeta).toHaveCount(0);

  const [respResueltas] = await Promise.all([
    respuestaDe("/api/v2/incidencias", "GET", "resueltas"),
    boton("Resueltas").click(),
  ]);
  assert.equal(respResueltas.status(), 200);
  const dtoResueltas = await respResueltas.json();
  assert.ok(dtoResueltas.incidencias.some((i) => i.id === incidenciaId && i.estado === "resuelta"));
  await expect(tarjeta).toHaveCount(1);
  await expect(tarjeta).toContainText("Resuelta");

  paso = "comprobar autor, estado y eventos en el detalle del viaje 5";
  const { viaje, tramo } = await leerDetalle(() => pagina.goto("/viajes/5"));
  assert.ok(viaje.eventos.total >= inicial.viaje.eventos.total + 3);
  assert.ok(
    viaje.eventos.eventos.some(
      (e) =>
        e.entidad === "incidencia" &&
        e.accion === "registrar_incidencia" &&
        e.despues?.tipo === tipo &&
        e.despues?.notas === nota &&
        e.actor_nombre === usuario.nombre,
    ),
  );
  assert.ok(
    tramo.incidencias.some(
      (i) =>
        i.id === incidenciaId && i.estado === "resuelta" && i.tipo === tipo && i.notas === nota,
    ),
  );

  await boton("Menú de la cuenta").click();
  await pagina.getByRole("menuitem", { name: "Cerrar sesión" }).click();
  await expect(boton("Entrar como cliente")).toBeVisible();

  return ["POST " + altaIncidencia, "PUT " + rutaEstado, "PUT " + rutaEstado];
}

async function verificarCliente() {
  const [usuario, listado] = await Promise.all([entrar("cliente"), respuestaDe("/api/v2/viajes")]);
  paso = "comprobar rol cliente sin botones de incidencia";
  assert.deepEqual(
    usuario.clientes.map((cliente) => cliente.id),
    [2],
  );
  assert.equal(listado.status(), 200);
  await region("Viajes de la empresa").getByRole("button").filter({ hasText: folio }).click();
  await expect(region("Resumen del viaje")).toContainText(folio);
  await expect(
    pagina.getByRole("button", {
      name: /Registrar incidencia|Dar seguimiento|Resolver|Anular|Añadir nota|Guardar GPS|Guardar seguimiento/,
    }),
  ).toHaveCount(0);
  await expect(pagina.locator("body")).not.toContainText(nota);

  paso = "rechazar acceso directo del cliente a /incidencias";
  await pagina.goto("/incidencias");
  await expect(pagina.getByText(/Sin permiso|No tienes permiso para esta acción/)).toBeVisible();
  await expect(pagina.getByRole("link", { name: "Ir a Mis viajes" })).toBeVisible();
  await expect(
    pagina.getByRole("button", { name: /Registrar incidencia|Dar seguimiento|Resolver|Anular/ }),
  ).toHaveCount(0);
}

try {
  await pagina.goto("/");
  const esperadas = await verificarMonitoreo();
  await verificarCliente();
  paso = "validar las peticiones del recorrido";
  assert.deepEqual(escrituras, esperadas);
  assert.equal(fallos.size, 0);
  process.stdout.write(
    "Incidencias OK · Alta, seguimiento, resolución y aislamiento de cliente.\n",
  );
} catch (error) {
  process.stderr.write(`Incidencias falló al ${paso} (${error.name}).\n`);
  for (const fallo of fallos) process.stderr.write(fallo + "\n");
  process.exitCode = 1;
} finally {
  await navegador.close();
}
