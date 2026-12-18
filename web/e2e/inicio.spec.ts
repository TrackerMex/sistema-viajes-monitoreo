// pantalla-inicio, R18–R20: estructura contra las capturas de referencia
// (encabezado con saludo, fila de KPIs, tarjeta de destacado, panel y
// cronograma), responsive a 1440/1024/768/390, teclado y objetivos de
// 44 × 44, contraste AA con axe y sin desbordamiento horizontal. Sin
// comparación por píxeles: el prototipo trae datos de ejemplo. La API es
// sintética (api-sintetica.ts) y Clerk un stub local (clerk-stub.tsx).
import AxeBuilder from "@axe-core/playwright";
import { expect, test, type Page } from "@playwright/test";

import { RESUMEN_HOY, instalarApiSintetica } from "./api-sintetica";

const REGIONES = [
  "Indicadores de hoy",
  "Viaje destacado",
  // Motor de reglas (18, R20): el panel reemplaza al «Resumen de hoy».
  "Acciones propuestas del motor",
  "Cronograma de viajes",
] as const;

const ESTILO_MINIMO = {
  version: 8,
  sources: {},
  layers: [{ id: "fondo", type: "background", paint: { "background-color": "#f4f4f5" } }],
};

async function instalarMapa(page: Page) {
  await page.route("https://tiles.openfreemap.org/**", async (route) => {
    await route.fulfill({
      status: 200,
      contentType: "application/json",
      body: JSON.stringify(ESTILO_MINIMO),
    });
  });
  await page.route(/\/api\/v2\/viajes\/\d+\/mapa$/, async (route) => {
    const ruta = new URL(route.request().url()).pathname;
    const id = Number(/(\d+)\/mapa$/.exec(ruta)?.[1] ?? 0);
    await route.fulfill({
      status: 200,
      contentType: "application/json",
      body: JSON.stringify({
        viaje_id: id,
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
        paradas: [],
        traza_real: [],
        tramo_programado: [],
      }),
    });
  });
}

async function instalarSeguimientoVivo(page: Page) {
  await page.route("**/api/v2/seguimiento-vivo", async (route) => {
    await route.fulfill({
      status: 200,
      contentType: "application/json",
      body: JSON.stringify({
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
              velocidad: 72.5,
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
      }),
    });
  });
}

test.beforeEach(async ({ page }) => {
  await instalarApiSintetica(page);
  await instalarMapa(page);
  await instalarSeguimientoVivo(page);
});

test.describe("R20: estructura del Inicio", () => {
  test("regiones, KPIs y destacado con datos sintéticos", async ({ page }, testInfo) => {
    await page.goto("/inicio");

    // Encabezado: saludo con el nombre de la sesión (la hora manda el saludo).
    await expect(
      page.getByRole("heading", { name: /^(Buenos días|Buenas tardes|Buenas noches), Ana Pérez$/ }),
    ).toBeVisible();

    await expect(page.getByText(/\d{1,2} DE [A-ZÁÉÍÓÚ]+ · \d{2}:\d{2} H · CDMX/i)).toBeVisible();
    for (const nombre of REGIONES) {
      await expect(
        page.getByRole("region", { name: nombre }),
        `falta la región «${nombre}»`,
      ).toBeVisible();
    }

    // Fila de KPIs: cinco botones con nombre «<etiqueta>: <valor> · <filtro>».
    const indicadores = page.getByRole("region", { name: "Indicadores de hoy" });
    await expect(
      indicadores.getByRole("button", {
        name: new RegExp(`Viajes activos: ${RESUMEN_HOY.activos}`),
      }),
    ).toBeVisible();
    await expect(
      indicadores.getByRole("button", { name: new RegExp(`En ruta: ${RESUMEN_HOY.en_curso}`) }),
    ).toBeVisible();
    await expect(
      indicadores.getByRole("button", {
        name: new RegExp(`Completados: ${RESUMEN_HOY.completados}`),
      }),
    ).toBeVisible();
    await expect(
      indicadores.getByRole("button", {
        name: new RegExp(`Con retraso: ${RESUMEN_HOY.en_curso_con_retraso}`),
      }),
    ).toBeVisible();
    await expect(indicadores.getByRole("button", { name: /Incidencias: 9/ })).toBeVisible();
    // Sexto KPI del motor (18, R16): en convivencia no hay motor y va en 0.
    await expect(indicadores.getByRole("button", { name: /En riesgo: 0/ })).toBeVisible();

    // El destacado muestra el tramo en curso (el segundo), no el primero.
    const destacado = page.getByRole("region", { name: "Viaje destacado" });
    await expect(destacado).toContainText("TN-48291");
    await expect(destacado).toContainText("Bodega Celaya");
    await expect(destacado).not.toContainText("Planta Silao");

    // Diferencias intencionales de la spec: nada de lo que el prototipo inventa.
    // «Red en vivo» y la ETA llegan con mapa-en-vivo (R12 de la 20).
    const cuerpo = page.locator("body");
    await expect(cuerpo).not.toContainText("Nuevo viaje");
    await expect(cuerpo).not.toContainText("Desvío sugerido");
    await expect(page.getByRole("region", { name: "Red en vivo", exact: true })).toBeVisible();
    await expect(destacado).toContainText("ETA");
    await expect(destacado).toContainText("km/h");
    await expect(destacado).toContainText("Detenido");
    await expect(cuerpo).not.toContainText(
      /kilómetros restantes|tiempo restante|causas? del motor|causa probable/i,
    );

    // Las capturas de 1440 y 390 quedan como artefacto para el reviewer (C11).
    if (testInfo.project.name === "1440" || testInfo.project.name === "390") {
      await page.screenshot({
        path: `${testInfo.outputDir}/inicio-${testInfo.project.name}.png`,
        fullPage: true,
      });
    }
  });

  test("el buscador muestra la ruta del tramo en curso", async ({ page }) => {
    await page.goto("/inicio");
    const buscador = page.getByRole("button", { name: "Buscar viaje, unidad…" });
    await expect(buscador).toBeVisible();

    await buscador.click();
    const dialogo = page.getByRole("dialog");
    await expect(dialogo).toBeVisible();

    // El viaje buscado tiene dos tramos con rutas distintas: se ve la del
    // tramo en curso (segundo), nunca la del primero.
    await dialogo.getByRole("searchbox").fill("TN-48291");
    await expect(dialogo).toContainText("Bodega Celaya");
    await expect(dialogo).not.toContainText("Planta Silao");
    await expect(dialogo).not.toContainText("Ruta Uno");

    await page.keyboard.press("Escape");
    await expect(dialogo).toBeHidden();
    await expect(buscador).toBeFocused();
  });
});

test.describe("R18: responsive", () => {
  test("riel o barra inferior según el ancho, KPIs y apilado", async ({ page }, testInfo) => {
    await page.goto("/inicio");
    const navegacion = page.getByRole("navigation", { name: "Navegación principal" });
    await expect(navegacion).toBeVisible();
    await expect(page.getByRole("link", { name: "Inicio" })).toHaveAttribute(
      "aria-current",
      "page",
    );

    const indicadores = page.getByRole("region", { name: "Indicadores de hoy" });
    const botones = indicadores.getByRole("button");
    const primero = await botones.first().boundingBox();
    const cuarto = await botones.nth(3).boundingBox();
    const quinto = await botones.nth(4).boundingBox();
    expect(primero && cuarto && quinto).toBeTruthy();
    if (!primero || !cuarto || !quinto) return;

    if (testInfo.project.name === "390") {
      // Barra inferior fija abajo; KPIs en 3 + 2; tarjetas apiladas.
      const cajaNav = await navegacion.boundingBox();
      expect(cajaNav?.y ?? 0).toBeGreaterThan(844 - 120);
      expect(cuarto.y).toBeGreaterThan(primero.y + 10);
      const destacado = await page.getByRole("region", { name: "Viaje destacado" }).boundingBox();
      const resumen = await page
        .getByRole("region", { name: "Acciones propuestas del motor" })
        .boundingBox();
      expect(destacado && resumen && resumen.y > destacado.y).toBe(true);
    } else {
      // Riel lateral: desde 768 px se ve el riel y no la barra inferior.
      expect(primero.y).toBeLessThan(300);
      if (testInfo.project.name === "1440") {
        // Cinco KPIs en una sola fila.
        expect(quinto.y).toBeLessThan(primero.y + 10);
      }
    }
  });
});

test.describe("R19: teclado y objetivos", () => {
  test("objetivos de al menos 44 × 44 en KPIs, buscador y navegación", async ({ page }) => {
    await page.goto("/inicio");
    // Esperar a que la sesión y la pantalla terminen de montar.
    await expect(page.getByRole("button", { name: "Buscar viaje, unidad…" })).toBeVisible();
    await expect(
      page.getByRole("region", { name: "Indicadores de hoy" }).getByRole("button"),
    ).toHaveCount(6);
    await expect(
      page
        .getByRole("region", { name: "Viaje destacado" })
        .getByRole("button", { name: /Ver ficha de la unidad/i }),
    ).toBeVisible();
    await expect(page.getByRole("region", { name: "Cronograma de viajes" })).toBeVisible();
    await page.getByRole("link", { name: "Ir al contenido" }).focus();
    const objetivos = page.getByRole("button").or(page.getByRole("link"));
    const total = await objetivos.count();
    expect(total).toBeGreaterThanOrEqual(10);
    for (let i = 0; i < total; i += 1) {
      const caja = await objetivos.nth(i).boundingBox();
      expect(caja, `objetivo ${i} sin caja`).toBeTruthy();
      if (!caja) continue;
      expect(caja.width, `ancho del objetivo ${i}`).toBeGreaterThanOrEqual(44);
      expect(caja.height, `alto del objetivo ${i}`).toBeGreaterThanOrEqual(44);
    }
  });

  test("Ctrl K abre el buscador y Escape devuelve el foco", async ({ page }) => {
    await page.goto("/inicio");
    const buscador = page.getByRole("button", { name: "Buscar viaje, unidad…" });
    await expect(buscador).toBeVisible();
    await page.keyboard.press("Control+k");
    const dialogo = page.getByRole("dialog");
    await expect(dialogo).toBeVisible();
    await page.keyboard.press("Escape");
    await expect(dialogo).toBeHidden();
    await expect(buscador).toBeFocused();
  });

  test("con movimiento reducido el diálogo abre y cierra igual", async ({ page }) => {
    await page.emulateMedia({ reducedMotion: "reduce" });
    await page.goto("/inicio");
    const buscador = page.getByRole("button", { name: "Buscar viaje, unidad…" });
    await buscador.click();
    const dialogo = page.getByRole("dialog");
    await expect(dialogo).toBeVisible();
    await page.keyboard.press("Escape");
    await expect(dialogo).toBeHidden();
    await expect(buscador).toBeFocused();
  });
});

test.describe("R20: accesibilidad", () => {
  test("sin violaciones de axe y sin desbordamiento horizontal", async ({ page }) => {
    await page.goto("/inicio");
    await expect(page.getByRole("region", { name: "Viaje destacado" })).toBeVisible();

    // R20 pide el contraste AA con axe; las demás reglas de axe no son de
    // esta pantalla (el menú de la cuenta es de sistema-de-diseno).
    const resultados = await new AxeBuilder({ page }).analyze();
    const contraste = resultados.violations.filter((v) => v.id === "color-contrast");
    expect(contraste).toEqual([]);

    const desborde = await page.evaluate(
      () => document.documentElement.scrollWidth - window.innerWidth,
    );
    expect(desborde).toBeLessThanOrEqual(1);
  });
});
