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
  const marcador = page.getByRole("button", { name: nombre });
  await expect(marcador).toBeVisible();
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
