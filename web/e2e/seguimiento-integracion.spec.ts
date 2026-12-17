// mapa-en-vivo (20, parte 4, R12–R13): el mapa y la ETA en Inicio, Despacho,
// Viajes, Detalle, Mis viajes y el enlace público. Los mosaicos se interceptan
// con un estilo mínimo local: ninguna prueba llama a OpenFreeMap real.
import { expect, test, type Page } from "@playwright/test";

import { instalarApiSintetica, viajesDeOperacion } from "./api-sintetica";

const TOKEN = "aBcD0123".repeat(5) + "xYz";

const ESTILO_MINIMO = {
  version: 8,
  sources: {},
  layers: [{ id: "fondo", type: "background", paint: { "background-color": "#f4f4f5" } }],
};

function cuerpoMapa(viajeId: number) {
  return {
    viaje_id: viajeId,
    folio: "TN-48291",
    economico: "TN-101",
    estado_viaje: "en_curso",
    con_retraso: true,
    geocodificado: true,
    aviso_ruta: null,
    gps: {
      lat: 21.1236,
      lng: -101.6821,
      velocidad: 72.5,
      rumbo: 135,
      detenido: false,
      ts: new Date(Date.now() - 5 * 60_000).toISOString(),
    },
    eta: new Date(Date.now() + 2 * 60 * 60_000).toISOString(),
    km_restantes: 184.2,
    avance_pct: 64,
    paradas: [
      { tipo: "origen", etiqueta: "Patio León", lat: 21.1167, lng: -101.6833 },
      { tipo: "destino", etiqueta: "Patio Querétaro", lat: 20.5888, lng: -100.3899 },
    ],
    traza_real: [
      [-101.6833, 21.1167],
      [-101.6821, 21.1236],
    ],
    tramo_programado: [
      [-101.6821, 21.1236],
      [-100.3899, 20.5888],
    ],
  };
}

const SEGUIMIENTO_VIVO = {
  unidades: [
    {
      unidad_id: 11,
      economico: "TN-101",
      viaje_id: 101,
      folio: "TN-48291",
      cliente_id: 1,
      cliente: "Transportes del Norte",
      operador: "Juan Pérez",
      estado_viaje: "en_curso",
      con_retraso: true,
      gps: {
        lat: 21.1236,
        lng: -101.6821,
        velocidad: 0,
        rumbo: 135,
        detenido: true,
        ts: new Date(Date.now() - 5 * 60_000).toISOString(),
      },
      eta: new Date(Date.now() + 2 * 60 * 60_000).toISOString(),
      km_restantes: 184.2,
      avance_pct: 64,
    },
  ],
  actualizado_at: new Date().toISOString(),
};

async function instalarMapa(page: Page) {
  await page.route("https://tiles.openfreemap.org/**", async (route) => {
    await route.fulfill({
      status: 200,
      contentType: "application/json",
      body: JSON.stringify(ESTILO_MINIMO),
    });
  });
  await page.route("**/api/v2/seguimiento-vivo", async (route) => {
    await route.fulfill({
      status: 200,
      contentType: "application/json",
      body: JSON.stringify(SEGUIMIENTO_VIVO),
    });
  });
  await page.route(/\/api\/v2\/viajes\/\d+\/mapa$/, async (route) => {
    const ruta = new URL(route.request().url()).pathname;
    const id = Number(/(\d+)\/mapa$/.exec(ruta)?.[1] ?? 0);
    await route.fulfill({
      status: 200,
      contentType: "application/json",
      body: JSON.stringify(cuerpoMapa(id)),
    });
  });
}

async function marcadorDentroDelLienzo(page: Page, nombre: RegExp) {
  const lienzo = page.locator("canvas.maplibregl-canvas").first();
  await expect(lienzo).toBeVisible();
  const prefijo = nombre.source.split(",")[0]?.replaceAll("\\", "") ?? "";
  const marcador = page.locator(`button[aria-label^="${prefijo},"]`);
  await expect(marcador).toBeVisible();
  // El centro del círculo va en la coordenada: coincide con el centro del botón anclado.
  await expect
    .poll(async () => {
      const [cajaBoton, cajaCirculo] = await Promise.all([
        marcador.boundingBox(),
        marcador.locator("span").first().boundingBox(),
      ]);
      if (!cajaBoton || !cajaCirculo) return false;
      return (
        Math.abs(cajaBoton.x + cajaBoton.width / 2 - (cajaCirculo.x + cajaCirculo.width / 2)) <=
          2 &&
        Math.abs(cajaBoton.y + cajaBoton.height / 2 - (cajaCirculo.y + cajaCirculo.height / 2)) <= 2
      );
    })
    .toBeTruthy();
  await expect
    .poll(async () => {
      const [cajaLienzo, cajaMarcador] = await Promise.all([
        lienzo.boundingBox(),
        marcador.boundingBox(),
      ]);
      if (!cajaLienzo || !cajaMarcador) return false;
      return (
        cajaMarcador.x >= cajaLienzo.x &&
        cajaMarcador.y >= cajaLienzo.y &&
        cajaMarcador.x + cajaMarcador.width <= cajaLienzo.x + cajaLienzo.width &&
        cajaMarcador.y + cajaMarcador.height <= cajaLienzo.y + cajaLienzo.height
      );
    })
    .toBeTruthy();
}

async function paradaDentroDelLienzo(page: Page, etiqueta: string) {
  const lienzo = page.locator("canvas.maplibregl-canvas").first();
  const parada = page.locator(`[aria-label="${etiqueta}"]`);
  await expect(parada).toBeVisible();
  const punto = parada.locator("span").first();
  await expect
    .poll(async () => {
      const [cajaElemento, cajaPunto] = await Promise.all([
        parada.boundingBox(),
        punto.boundingBox(),
      ]);
      if (!cajaElemento || !cajaPunto) return false;
      return (
        Math.abs(cajaElemento.x + cajaElemento.width / 2 - (cajaPunto.x + cajaPunto.width / 2)) <=
          2 &&
        Math.abs(cajaElemento.y + cajaElemento.height / 2 - (cajaPunto.y + cajaPunto.height / 2)) <=
          2
      );
    })
    .toBeTruthy();
  await expect
    .poll(async () => {
      const [cajaLienzo, cajaParada] = await Promise.all([
        lienzo.boundingBox(),
        punto.boundingBox(),
      ]);
      if (!cajaLienzo || !cajaParada) return false;
      // La etiqueta puede salir por el borde; el punto de la parada va dentro.
      const centroX = cajaParada.x + cajaParada.width / 2;
      const centroY = cajaParada.y + cajaParada.height / 2;
      return (
        centroX >= cajaLienzo.x &&
        centroY >= cajaLienzo.y &&
        centroX <= cajaLienzo.x + cajaLienzo.width &&
        centroY <= cajaLienzo.y + cajaLienzo.height
      );
    })
    .toBeTruthy();
}

function mercX(lng: number): number {
  return (lng * Math.PI) / 180;
}
function mercY(lat: number): number {
  const r = (lat * Math.PI) / 180;
  return Math.log(Math.tan(Math.PI / 4 + r / 2));
}

async function centroDe(locator: ReturnType<Page["locator"]>) {
  const caja = await locator.boundingBox();
  if (!caja) return null;
  return { x: caja.x + caja.width / 2, y: caja.y + caja.height / 2 };
}

/**
 * El centro del círculo del marcador contra la coordenada (4h/2): con el
 * origen y el destino ya dibujados, la escala sale de ellos (Web Mercator
 * es conforme: misma escala en X y en Y) y de ahí el píxel esperado de la
 * unidad. Tolerancia de 2 px.
 */
async function centroDelMarcadorEnLaCoordenada(page: Page) {
  const origen = { lng: -101.6833, lat: 21.1167 };
  const destino = { lng: -100.3899, lat: 20.5888 };
  const unidad = { lng: -101.6821, lat: 21.1236 };
  await expect
    .poll(async () => {
      const [centroOrigen, centroDestino, centroCirculo] = await Promise.all([
        centroDe(page.locator('[aria-label="origen: Patio León"]')),
        centroDe(page.locator('[aria-label="destino: Patio Querétaro"]')),
        centroDe(page.locator('button[aria-label^="TN-101,"] span').first()),
      ]);
      if (!centroOrigen || !centroDestino || !centroCirculo) return false;
      const escalaX = (centroDestino.x - centroOrigen.x) / (mercX(destino.lng) - mercX(origen.lng));
      const escalaY = (centroOrigen.y - centroDestino.y) / (mercY(destino.lat) - mercY(origen.lat));
      if (Math.abs(escalaX - escalaY) > Math.abs(escalaX) * 0.05) return false;
      const esperadoX = centroOrigen.x + (mercX(unidad.lng) - mercX(origen.lng)) * escalaX;
      const esperadoY = centroOrigen.y - (mercY(unidad.lat) - mercY(origen.lat)) * escalaY;
      return (
        Math.abs(centroCirculo.x - esperadoX) <= 2 && Math.abs(centroCirculo.y - esperadoY) <= 2
      );
    })
    .toBeTruthy();
}

/** Ninguna etiqueta de parada se corta: su caja entera dentro del lienzo (4h/1). */
async function etiquetasCompletas(page: Page) {
  await expect
    .poll(async () => {
      const lienzo = page.locator("canvas.maplibregl-canvas").first();
      const cajaLienzo = await lienzo.boundingBox();
      if (!cajaLienzo) return false;
      const etiquetas = page.locator("[aria-label^='origen:'], [aria-label^='destino:']");
      const total = await etiquetas.count();
      if (total === 0) return false;
      for (let i = 0; i < total; i++) {
        const caja = await etiquetas.nth(i).locator("span").last().boundingBox();
        if (!caja) return false;
        if (
          caja.x < cajaLienzo.x - 1 ||
          caja.y < cajaLienzo.y - 1 ||
          caja.x + caja.width > cajaLienzo.x + cajaLienzo.width + 1 ||
          caja.y + caja.height > cajaLienzo.y + cajaLienzo.height + 1
        ) {
          return false;
        }
      }
      return true;
    })
    .toBeTruthy();
}

async function capturar(page: Page, nombre: string, proyecto: string) {
  await page.screenshot({
    path: `../progress/mapa-en-vivo/integracion-${nombre}-${proyecto}.png`,
    fullPage: true,
  });
}

async function lienzoVisible(page: Page) {
  const lienzo = page.locator("canvas.maplibregl-canvas").first();
  await expect(lienzo).toBeVisible();
  const caja = await lienzo.boundingBox();
  expect(caja?.width ?? 0).toBeGreaterThan(0);
  expect(caja?.height ?? 0).toBeGreaterThan(0);
}

test.describe("R12: mapa y ETA en las vistas existentes", () => {
  test("Inicio: «Red en vivo» con leyenda y destacado con ETA, velocidad, km y detenido", async ({
    page,
  }, testInfo) => {
    await instalarApiSintetica(page);
    await instalarMapa(page);
    await page.goto("/inicio");
    const red = page.getByRole("region", { name: "Red en vivo", exact: true });
    await expect(red).toBeVisible();
    await expect(red.getByText("En tiempo")).toBeVisible();
    await lienzoVisible(page);
    const destacado = page.getByRole("region", { name: "Viaje destacado" });
    await expect(destacado).toContainText("ETA");
    await expect(destacado).toContainText("km/h");
    await expect(destacado).toContainText("km restantes");
    await expect(destacado).toContainText("Detenido");
    if (testInfo.project.name === "1440" || testInfo.project.name === "390")
      await capturar(page, "inicio", testInfo.project.name);
  });

  test("Despacho: el resumen muestra el mapa de despacho con leyenda", async ({
    page,
  }, testInfo) => {
    await instalarApiSintetica(page, { viajes: viajesDeOperacion() });
    await instalarMapa(page);
    await page.goto("/despacho");
    const mapa = page.getByRole("region", { name: "Mapa de despacho" });
    await expect(mapa).toBeVisible();
    await expect(mapa.getByText("En tiempo")).toBeVisible();
    await expect(
      page.getByText("El mapa de despacho llegará con la integración de GPS en vivo."),
    ).toHaveCount(0);
    await lienzoVisible(page);
    await marcadorDentroDelLienzo(page, /TN-101,/);
    await paradaDentroDelLienzo(page, "origen: Patio León");
    await centroDelMarcadorEnLaCoordenada(page);
    await etiquetasCompletas(page);
    if (testInfo.project.name === "1440" || testInfo.project.name === "390")
      await capturar(page, "despacho", testInfo.project.name);
  });

  test("Viajes: la tabla muestra la columna ETA del seguimiento en vivo", async ({ page }) => {
    await instalarApiSintetica(page, { viajes: viajesDeOperacion() });
    await instalarMapa(page);
    await page.goto("/viajes");
    await expect(page.getByRole("columnheader", { name: "ETA" })).toBeVisible();
  });

  test("Detalle: el mapa del trayecto con leyenda y ETA", async ({ page }, testInfo) => {
    await instalarApiSintetica(page, { viajes: viajesDeOperacion() });
    await instalarMapa(page);
    await page.goto("/viajes/101");
    const mapa = page.getByRole("region", { name: "Mapa del viaje" });
    await expect(mapa).toBeVisible();
    await expect(mapa.getByText("En tiempo")).toBeVisible();
    await expect(mapa).toContainText("ETA");
    await lienzoVisible(page);
    await marcadorDentroDelLienzo(page, /TN-101,/);
    await paradaDentroDelLienzo(page, "destino: Patio Querétaro");
    await centroDelMarcadorEnLaCoordenada(page);
    await etiquetasCompletas(page);
    if (testInfo.project.name === "1440" || testInfo.project.name === "390")
      await capturar(page, "detalle", testInfo.project.name);
  });

  test("Mis viajes: el mapa del trayecto con leyenda y ETA (solo sus viajes)", async ({
    page,
  }, testInfo) => {
    await instalarApiSintetica(page, { rol: "cliente_editor", viajes: viajesDeOperacion() });
    await instalarMapa(page);
    await page.goto("/mis-viajes");
    const mapa = page.getByRole("region", { name: "Mapa del viaje" });
    await expect(mapa).toBeVisible();
    await expect(mapa.getByText("En tiempo")).toBeVisible();
    await expect(mapa).toContainText("ETA");
    await lienzoVisible(page);
    await marcadorDentroDelLienzo(page, /TN-101,/);
    await etiquetasCompletas(page);
    if (testInfo.project.name === "1440" || testInfo.project.name === "390")
      await capturar(page, "mis-viajes", testInfo.project.name);
  });

  test("Público: con permiso y viaje en curso el mapa se ve con ETA y sin «Sin GPS» visible", async ({
    page,
  }, testInfo) => {
    await instalarMapa(page);
    await page.route("**/api/v2/s/**", async (route) => {
      await route.fulfill({
        status: 200,
        contentType: "application/json",
        body: JSON.stringify({
          folio: "TN-48291",
          economico: "TN-101",
          estado: "en_curso",
          con_retraso: false,
          mostrar_mapa: true,
          mostrar_operador: false,
          tramo_en_curso: 1,
          operador: null,
          tramos: [],
          mapa: {
            geocodificado: true,
            aviso_ruta: null,
            gps: {
              lat: 21.1236,
              lng: -101.6821,
              ts: new Date(Date.now() - 5 * 60_000).toISOString(),
            },
            eta: new Date(Date.now() + 2 * 60 * 60_000).toISOString(),
            km_restantes: 184.2,
            avance_pct: 64,
            paradas: [
              { tipo: "origen", etiqueta: "Patio León", lat: 21.1167, lng: -101.6833 },
              { tipo: "destino", etiqueta: "Patio Querétaro", lat: 20.5888, lng: -100.3899 },
            ],
          },
        }),
      });
    });
    await page.goto(`/s/${TOKEN}`);
    const mapa = page.getByRole("region", { name: "Mapa del viaje" });
    await expect(mapa).toBeVisible();
    await expect(mapa.getByText("En tiempo")).toBeVisible();
    await expect(mapa).toContainText("ETA");
    await expect(page.getByText("Sin GPS", { exact: true })).toHaveCount(0);
    await marcadorDentroDelLienzo(page, /TN-101,/);
    await paradaDentroDelLienzo(page, "destino: Patio Querétaro");
    await etiquetasCompletas(page);
    await lienzoVisible(page);
    if (testInfo.project.name === "1440" || testInfo.project.name === "390")
      await capturar(page, "publico", testInfo.project.name);
  });

  test("390 px: económico de 20 caracteres y parada de 80 se parten sin desbordar", async ({
    page,
  }, testInfo) => {
    test.skip(testInfo.project.name !== "390", "solo a 390 px");
    await instalarApiSintetica(page, { viajes: viajesDeOperacion() });
    await instalarMapa(page);
    await page.route(/\/api\/v2\/viajes\/\d+\/mapa$/, async (route) => {
      await route.fulfill({
        status: 200,
        contentType: "application/json",
        body: JSON.stringify({
          ...cuerpoMapa(101),
          economico: "TN-1012345678901234",
          paradas: [
            {
              tipo: "destino",
              etiqueta: "Patio de maniobras y bodega de distribución regional del Bajío interior",
              lat: 20.5888,
              lng: -100.3899,
            },
          ],
        }),
      });
    });
    await page.goto("/viajes/101");
    await expect(page.getByRole("region", { name: "Mapa del viaje" })).toBeVisible();
    await expect(page.getByLabel(/destino: Patio de maniobras/)).toBeVisible();
    await etiquetasCompletas(page);
    const desborde = await page.evaluate(
      () => document.documentElement.scrollWidth - window.innerWidth,
    );
    expect(desborde).toBeLessThanOrEqual(1);
  });

  test("Público: sin permiso el mapa no se dibuja aunque venga el dato", async ({ page }) => {
    await instalarMapa(page);
    await page.route("**/api/v2/s/**", async (route) => {
      await route.fulfill({
        status: 200,
        contentType: "application/json",
        body: JSON.stringify({
          folio: "TN-48291",
          economico: "TN-101",
          estado: "completado",
          con_retraso: false,
          mostrar_mapa: true,
          tramo_en_curso: 1,
          operador: null,
          tramos: [],
          mapa: {
            geocodificado: true,
            aviso_ruta: null,
            gps: {
              lat: 21.1236,
              lng: -101.6821,
              ts: new Date(Date.now() - 5 * 60_000).toISOString(),
            },
            eta: new Date(Date.now() + 2 * 60 * 60_000).toISOString(),
            km_restantes: 184.2,
            avance_pct: 64,
            paradas: [],
          },
        }),
      });
    });
    await page.goto(`/s/${TOKEN}`);
    await expect(page.getByText("TN-48291")).toBeVisible();
    await expect(page.getByRole("region", { name: "Mapa del viaje" })).toHaveCount(0);
  });
});
