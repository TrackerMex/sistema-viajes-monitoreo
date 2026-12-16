// R31, R40 y R42. Los cuatro anchos se definen en playwright.config.ts.
import { expect, test, type Locator, type Page } from "@playwright/test";
import { hoyEnCdmx, instalarApiSintetica, viajesDeOperacion } from "./api-sintetica";

test.use({ timezoneId: "UTC" });

async function sinDesborde(page: Page, dialogo: Locator) {
  await page.evaluate(async () => {
    await document.fonts.ready;
  });
  expect(
    await page.evaluate(() => document.documentElement.scrollWidth - innerWidth),
    "Desbordamiento horizontal de la página",
  ).toBeLessThanOrEqual(1);
  expect(
    await dialogo.evaluate((el) => el.scrollWidth - el.clientWidth),
    "Desbordamiento horizontal del diálogo",
  ).toBeLessThanOrEqual(1);
}

test("R31 R40 R42: elegir viaje y tramo desde Incidencias con teclado y devolver el foco en cada Escape", async ({
  page,
}, testInfo) => {
  const [norte, bajio, otro] = viajesDeOperacion();
  // El folio coincide entre clientes. Solo el detalle del segundo viaje
  // aporta la versión, su primer tramo está cerrado y el segundo en curso.
  await instalarApiSintetica(page, {
    rol: "monitorista",
    viajes: [{ ...bajio, folio: norte.folio }, norte, otro],
  });
  const ultimo_refresco = `${hoyEnCdmx()}T11:00:00-06:00`;
  await page.route("**/api/v2/fase", (route) =>
    route.fulfill({
      json: { escritura_nativa: true, solo_lectura: false, ultimo_refresco, atrasado: false },
    }),
  );
  await page.route("**/api/v2/incidencias?**", (route) => {
    const limite = Number(new URL(route.request().url()).searchParams.get("limite"));
    return route.fulfill({ json: { incidencias: [], total: 0, activas: 0, pagina: 1, limite } });
  });
  await page.route(`**/api/v2/viajes/${norte.id}`, (route) =>
    route.fulfill({
      json: { viaje: { ...norte, version: "a".repeat(64) } },
    }),
  );

  await page.goto("/incidencias");
  const nueva = page.getByRole("button", { name: "Nueva incidencia", exact: true });
  await expect(nueva).toBeEnabled();
  await nueva.focus();
  await page.keyboard.press("Enter");

  const selector = page.getByRole("dialog", { name: "Elegir viaje y tramo" });
  const buscador = selector.getByRole("searchbox", { name: "Buscar por folio" });
  await expect(buscador).toBeFocused();
  const resultados = selector.getByRole("list", { name: "Viajes activos" });
  await expect(resultados.getByRole("button")).toHaveCount(3);
  await page.keyboard.insertText(norte.folio);
  await expect(resultados.getByRole("button")).toHaveCount(2);
  await sinDesborde(page, selector);

  await page.keyboard.press("Tab");
  await expect(
    resultados.getByRole("button", { name: /TN-48291.*Logística Bajío.*LB-201/ }),
  ).toBeFocused();
  await page.keyboard.press("Tab");
  await expect(
    resultados.getByRole("button", { name: /TN-48291.*Transportes del Norte.*TN-101/ }),
  ).toBeFocused();
  await page.keyboard.press("Enter");

  const tramo = selector.getByRole("combobox", { name: "Tramo" });
  await expect(tramo).toBeVisible();
  await expect(tramo.getByRole("option", { name: /Tramo 1/ })).toHaveCount(0);
  await expect(selector.getByRole("button", { name: "Cambiar viaje" })).toBeFocused();
  await page.keyboard.press("Tab");
  await expect(tramo).toBeFocused();
  await page.keyboard.press("ArrowDown");
  await expect(tramo).toHaveValue("1002");
  await sinDesborde(page, selector);

  const registrar = selector.getByRole("button", { name: "Registrar incidencia" });
  await page.keyboard.press("Tab");
  await expect(registrar).toBeFocused();
  await page.keyboard.press("Enter");
  const formulario = page.getByRole("dialog", { name: "Registrar incidencia" });
  await expect(
    formulario.getByText("TN-48291 · Ruta Dos · Tramo 2", { exact: true }),
  ).toBeVisible();
  await expect(formulario.getByLabel("Tipo de incidencia")).toBeVisible();
  await sinDesborde(page, formulario);
  await page.screenshot({ path: testInfo.outputPath("registrar-desde-incidencias.png") });

  await page.keyboard.press("Escape");
  await expect(formulario).toBeHidden();
  await expect(registrar).toBeFocused();
  await expect(tramo).toHaveValue("1002");
  await page.keyboard.press("Escape");
  await expect(selector).toBeHidden();
  await expect(nueva).toBeFocused();
});
