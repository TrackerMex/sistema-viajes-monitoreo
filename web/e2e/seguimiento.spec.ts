// mapa-en-vivo (20), R7–R11: Seguimiento en vivo en navegador real con MapLibre
// dibujando sobre estilo mínimo local, marcadores dentro del lienzo, leyenda y
// atribución visibles, modos Segmentado (Mapa · Mixta · Lista), lista lateral,
// FichaUnidad, axe AA, objetivos 44×44 y capturas en 1440 y 390 px.
import AxeBuilder from "@axe-core/playwright";
import { expect, test, type Page } from "@playwright/test";

import { instalarApiSintetica } from "./api-sintetica";

const ESTILO_LOCAL_MINIMO = {
  version: 8,
  sources: {},
  layers: [
    {
      id: "fondo",
      type: "background",
      paint: { "background-color": "#f4f4f5" },
    },
  ],
};

function crearDatosSeguimiento() {
  const ahora = Date.now();
  return {
    unidades: [
      {
        unidad_id: 11,
        economico: "TN-101",
        viaje_id: 420,
        folio: "TR-2026-0420",
        cliente_id: 1,
        cliente: "Tepotzotlán → Querétaro",
        operador: "Juan Pérez",
        estado_viaje: "en_transito",
        con_retraso: false,
        gps: {
          lat: 21.1236,
          lng: -101.6821,
          velocidad: 72,
          rumbo: 140,
          detenido: false,
          ts: new Date(ahora - 2 * 60_000).toISOString(),
        },
        eta: new Date(ahora + 90 * 60_000).toISOString(),
        km_restantes: 118,
        avance_pct: 64,
      },
      {
        unidad_id: 12,
        economico: "TN-102",
        viaje_id: 421,
        folio: "TR-2026-0421",
        cliente_id: 1,
        cliente: "León → Celaya",
        operador: "Carlos Ruiz",
        estado_viaje: "en_transito",
        con_retraso: true,
        gps: {
          lat: 20.5888,
          lng: -100.3899,
          velocidad: 48,
          rumbo: 90,
          detenido: false,
          ts: new Date(ahora - 5 * 60_000).toISOString(),
        },
        eta: new Date(ahora + 120 * 60_000).toISOString(),
        km_restantes: 85,
        avance_pct: 71,
      },
      {
        unidad_id: 13,
        economico: "TN-103",
        viaje_id: null,
        folio: null,
        cliente_id: 2,
        cliente: "San Luis Potosí",
        operador: "Mario López",
        estado_viaje: null,
        con_retraso: false,
        gps: {
          lat: 22.1565,
          lng: -100.9855,
          velocidad: 0,
          rumbo: 0,
          detenido: true,
          ts: new Date(ahora - 8 * 60_000).toISOString(),
        },
        eta: null,
        km_restantes: null,
        avance_pct: null,
      },
    ],
    actualizado_at: new Date(ahora - 30_000).toISOString(),
  };
}

async function prepararRutasMapa(page: Page) {
  const peticionesEstilo: string[] = [];
  page.on("console", (msg) => {
    if (msg.type() === "error") console.log("[browser error]", msg.text());
  });
  page.on("pageerror", (err) => console.log("[pageerror]", err.message));
  await instalarApiSintetica(page);

  await page.route("https://tiles.openfreemap.org/**", async (route) => {
    const url = route.request().url();
    peticionesEstilo.push(url);
    await route.fulfill({
      status: 200,
      contentType: "application/json",
      body: JSON.stringify(ESTILO_LOCAL_MINIMO),
    });
  });

  await page.route("**/api/v2/seguimiento-vivo", async (route) => {
    await route.fulfill({
      status: 200,
      contentType: "application/json",
      body: JSON.stringify(crearDatosSeguimiento()),
    });
  });

  return peticionesEstilo;
}

test.describe("R7–R11: Seguimiento en vivo", () => {
  test("dibuja MapLibre con estilo positron, marcadores dentro, leyenda, atribución y capturas", async ({
    page,
  }, testInfo) => {
    const peticionesEstilo = await prepararRutasMapa(page);
    await page.goto("/seguimiento");

    await expect(page.getByText("OPERACIÓN / SEGUIMIENTO EN VIVO")).toBeVisible();
    await expect(
      page.getByRole("heading", { name: "Seguimiento en vivo", level: 1 }),
    ).toBeVisible();

    const listaLateral = page.getByRole("complementary", { name: "Lista de unidades" });
    await expect(listaLateral).toBeVisible();
    await expect(listaLateral).toContainText("Unidades 3");

    const lienzoContenedor = page.getByTestId("lienzo-mapa");
    await expect(lienzoContenedor).toBeVisible();
    const canvas = lienzoContenedor.locator("canvas");
    await expect(canvas).toBeVisible();

    const cajaLienzo = await lienzoContenedor.boundingBox();
    expect(cajaLienzo).not.toBeNull();
    expect(cajaLienzo!.width).toBeGreaterThan(200);
    expect(cajaLienzo!.height).toBeGreaterThanOrEqual(500);

    const leyenda = page.getByRole("list", { name: "Leyenda del mapa" });
    const atribucion = page.getByLabel("Atribución del mapa");
    await expect(leyenda).toBeVisible();
    await expect(atribucion).toContainText("OpenStreetMap");

    const cajaLeyenda = await leyenda.boundingBox();
    const cajaAtrib = await atribucion.boundingBox();
    expect(cajaLeyenda).not.toBeNull();
    expect(cajaAtrib).not.toBeNull();
    // Sin desborde fuera del lienzo
    expect(cajaLeyenda!.x).toBeGreaterThanOrEqual(cajaLienzo!.x);
    expect(cajaLeyenda!.x + cajaLeyenda!.width).toBeLessThanOrEqual(
      cajaLienzo!.x + cajaLienzo!.width + 1,
    );
    // Leyenda y atribución nunca se enciman
    const seEnciman =
      cajaLeyenda!.x < cajaAtrib!.x + cajaAtrib!.width &&
      cajaLeyenda!.x + cajaLeyenda!.width > cajaAtrib!.x &&
      cajaLeyenda!.y < cajaAtrib!.y + cajaAtrib!.height &&
      cajaLeyenda!.y + cajaLeyenda!.height > cajaAtrib!.y;
    expect(seEnciman).toBe(false);

    const marcador1 = page.getByRole("button", { name: "TN-101, En tiempo" });
    await expect(marcador1).toBeVisible();
    const cajaMarcador = await marcador1.boundingBox();
    expect(cajaMarcador).not.toBeNull();
    expect(cajaMarcador!.x).toBeGreaterThanOrEqual(cajaLienzo!.x - 2);
    expect(cajaMarcador!.y).toBeGreaterThanOrEqual(cajaLienzo!.y - 2);
    expect(cajaMarcador!.x + cajaMarcador!.width).toBeLessThanOrEqual(
      cajaLienzo!.x + cajaLienzo!.width + 2,
    );
    expect(cajaMarcador!.y + cajaMarcador!.height).toBeLessThanOrEqual(
      cajaLienzo!.y + cajaLienzo!.height + 2,
    );

    expect(peticionesEstilo).toContain("https://tiles.openfreemap.org/styles/positron");

    // Elegir unidad TN-101 desde la lista lateral
    await listaLateral.getByRole("button", { name: /TN-101/ }).click();
    const ficha = page.getByRole("region", { name: "Ficha de unidad TN-101" });
    await expect(ficha).toBeVisible();
    await expect(ficha).toContainText("64 %");

    if (testInfo.project.name === "1440" || testInfo.project.name === "390") {
      await page.screenshot({
        path: `../progress/mapa-en-vivo/seguimiento-${testInfo.project.name}.png`,
        fullPage: true,
      });
    }

    // Cerrar ficha con Esc
    await page.keyboard.press("Escape");
    await expect(ficha).toBeHidden();

    // Modo Lista con Segmentado
    await page.getByRole("button", { name: "Lista" }).click();
    const tabla = page.getByRole("table", { name: "Unidades en seguimiento" });
    await expect(tabla).toBeVisible();
    await expect(tabla).toContainText("TN-101");

    if (testInfo.project.name === "1440") {
      await page.screenshot({
        path: "../progress/mapa-en-vivo/seguimiento-lista-1440.png",
        fullPage: true,
      });
    }

    // Filtro Alertas y búsqueda
    await page.getByRole("button", { name: "Alertas" }).click();
    await expect(tabla).not.toContainText("TN-101");
    await expect(tabla).toContainText("TN-102");

    await page.getByRole("button", { name: "Todas" }).click();
    const buscador = page.getByLabel("Buscar unidad, folio u operador");
    await buscador.fill("Juan");
    await expect(tabla).toContainText("TN-101");
    await expect(tabla).not.toContainText("TN-102");
  });

  test("accesibilidad axe AA, objetivos táctiles 44×44 y sin desborde horizontal", async ({
    page,
  }) => {
    await prepararRutasMapa(page);
    await page.goto("/seguimiento");
    await expect(
      page.getByRole("heading", { name: "Seguimiento en vivo", level: 1 }),
    ).toBeVisible();
    await expect(page.getByRole("button", { name: "TN-101, En tiempo" })).toBeVisible();

    const sinDesborde = await page.evaluate(
      () => document.documentElement.scrollWidth <= window.innerWidth + 1,
    );
    expect(sinDesborde).toBe(true);

    const objetivosPequenos = await page.evaluate(() => {
      const controles = Array.from(
        document.querySelectorAll<HTMLElement>(
          "main button, main a[href], main input, main [role='button']",
        ),
      );
      return controles
        .filter((el) => {
          const r = el.getBoundingClientRect();
          return r.width > 0 && r.height > 0 && (r.width < 43.5 || r.height < 43.5);
        })
        .map((el) => ({
          texto: (el.textContent ?? "").trim() || el.getAttribute("aria-label") || el.tagName,
          w: Math.round(el.getBoundingClientRect().width),
          h: Math.round(el.getBoundingClientRect().height),
        }));
    });
    expect(objetivosPequenos).toEqual([]);

    const resultadosAxe = await new AxeBuilder({ page }).withTags(["wcag2a", "wcag2aa"]).analyze();
    expect(resultadosAxe.violations).toEqual([]);
  });
});

test("R12 (4f/2): a 1440 el mapa ocupa al menos el 40 % útil y lista, mapa y ficha llenan el renglón sin encimarse; a 1024 nunca baja de 320 px", async ({
  page,
}, testInfo) => {
  test.skip(
    testInfo.project.name !== "1440" && testInfo.project.name !== "1024",
    "solo 1440 y 1024",
  );
  await prepararRutasMapa(page);
  await page.goto("/seguimiento");

  const lista = page.getByRole("complementary", { name: "Lista de unidades" });
  await expect(lista).toBeVisible();
  await page.getByRole("button", { name: /Juan Pérez/ }).click();
  await expect(page.getByRole("region", { name: "Ficha de unidad TN-101" })).toBeVisible();

  const lienzo = page.getByTestId("lienzo-mapa");
  await expect(lienzo).toBeVisible();
  const cajaLista = await lista.boundingBox();
  const cajaLienzo = await lienzo.boundingBox();
  const cajaFicha = await page
    .getByRole("region", { name: "Ficha de unidad TN-101" })
    .boundingBox();
  expect(cajaLista).toBeTruthy();
  expect(cajaLienzo).toBeTruthy();
  expect(cajaFicha).toBeTruthy();

  const anchoUtil = cajaFicha!.x + cajaFicha!.width - cajaLista!.x;
  if (testInfo.project.name === "1440") {
    expect(cajaLienzo!.width).toBeGreaterThanOrEqual(anchoUtil * 0.4);
  } else {
    expect(cajaLienzo!.width).toBeGreaterThanOrEqual(320);
  }
  // A 1440: lista → mapa → ficha en el mismo renglón, sin encimarse. A 1024 la
  // ficha va debajo del mapa y solo se cuida el ancho mínimo (arriba).
  if (testInfo.project.name === "1440") {
    const cajaMapa = await page
      .getByRole("region", { name: "Mapa de seguimiento en vivo" })
      .boundingBox();
    expect(cajaMapa).toBeTruthy();
    expect(cajaLista!.x + cajaLista!.width).toBeLessThanOrEqual(cajaMapa!.x + 1);
    expect(cajaMapa!.x + cajaMapa!.width).toBeLessThanOrEqual(cajaFicha!.x + 1);
    expect(Math.abs(cajaLista!.y - cajaMapa!.y)).toBeLessThanOrEqual(2);
    expect(Math.abs(cajaMapa!.y - cajaFicha!.y)).toBeLessThanOrEqual(2);
  }
});
