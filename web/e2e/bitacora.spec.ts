// pantalla-bitacora, R5–R13 y R15: estructura de la pantalla Bitácora,
// filtros sincronizados con URL, foco al escribir en Folio, recorrido por
// teclado, navegación solo monitoreo, responsive a 1440/1024/768/390 px,
// objetivos de 44 × 44, axe completo, sin desborde horizontal de página y
// capturas en 1440 y 390 para el reviewer (C11).
import AxeBuilder from "@axe-core/playwright";
import { expect, test } from "@playwright/test";

import { instalarApiSintetica } from "./api-sintetica";

test.beforeEach(async ({ page }) => {
  await instalarApiSintetica(page);
});

test.describe("R5–R8 y R15: estructura de Bitácora", () => {
  test("R5/R6/R15: encabezado, filtros, tabla de eventos y capturas 1440 y 390", async ({
    page,
  }, testInfo) => {
    await page.goto("/bitacora");

    await expect(page.getByText("OPERACIÓN / BITÁCORA")).toBeVisible();
    await expect(page.getByRole("heading", { name: "Bitácora", level: 1 })).toBeVisible();
    await expect(page.getByRole("button", { name: "Buscar viaje, unidad…" })).toBeVisible();

    const navegacion = page.getByRole("navigation", { name: "Navegación principal" });
    if (testInfo.project.name !== "390") {
      await expect(navegacion.getByRole("link", { name: "Bitácora" })).toHaveAttribute(
        "aria-current",
        "page",
      );
    }

    const cuerpo = page.locator("body");
    await expect(cuerpo).not.toContainText("Nuevo viaje");
    await expect(cuerpo).not.toContainText("Añadir nota");

    const tabla = page.getByRole("table", { name: "Tabla de eventos de bitácora" });
    await expect(tabla).toBeVisible();
    await expect(tabla.getByRole("link", { name: "TN-48291" })).toHaveAttribute(
      "href",
      "/viajes/101",
    );
    await expect(tabla).toContainText("Cliente creado");
    await expect(tabla).toContainText("Regla: cita-en-riesgo");
    await expect(page.getByText("3 eventos")).toBeVisible();

    if (testInfo.project.name === "1440" || testInfo.project.name === "390") {
      await page.screenshot({
        path: `../progress/pantalla-bitacora/bitacora-${testInfo.project.name}.png`,
        fullPage: true,
      });
    }
  });

  test("R7 y R11: Folio conserva el foco al escribir, sincroniza URL y limpia filtros", async ({
    page,
  }) => {
    await page.goto("/bitacora");
    const folio = page.getByLabel("Folio");
    await folio.click();
    await folio.pressSequentially("TN-48291", { delay: 25 });
    await expect(folio).toBeFocused();
    await expect(page).toHaveURL(/folio=TN-48291/);
    await expect(page.getByText("1 evento")).toBeVisible();
    await expect(folio).toBeFocused();

    await folio.fill("NO-EXISTE");
    await expect(page.getByText("No hay eventos que coincidan con estos filtros.")).toBeVisible();

    await page.getByRole("button", { name: "Limpiar filtros" }).first().click();
    await expect(page).toHaveURL(/\/bitacora$/);
    await expect(page.getByText("3 eventos")).toBeVisible();
  });
});

test.describe("R13 y R15: teclado, 44 × 44 px, axe completo y sin desborde horizontal", () => {
  test("R15: recorrido con teclado por los filtros, buscador y objetivos de 44 × 44 px", async ({
    page,
  }) => {
    await page.goto("/bitacora");
    await expect(page.getByRole("table", { name: "Tabla de eventos de bitácora" })).toBeVisible();

    // Recorrido con Tab por los filtros (las fechas tienen subcampos internos en Chromium)
    await page.getByLabel("Desde", { exact: true }).focus();
    await expect(page.getByLabel("Desde", { exact: true })).toBeFocused();
    await page.getByLabel("Hasta", { exact: true }).focus();
    await expect(page.getByLabel("Hasta", { exact: true })).toBeFocused();

    const folio = page.getByLabel("Folio", { exact: true });
    await folio.focus();
    await expect(folio).toBeFocused();
    await page.keyboard.press("Tab");
    await expect(page.getByLabel("Cliente", { exact: true })).toBeFocused();
    await page.keyboard.press("Tab");
    await expect(page.getByLabel("Usuario", { exact: true })).toBeFocused();
    await page.keyboard.press("Tab");
    await expect(page.getByLabel("Tipo", { exact: true })).toBeFocused();

    const buscador = page.getByRole("button", { name: "Buscar viaje, unidad…" });
    await page.keyboard.press("Control+k");
    const dialogo = page.getByRole("dialog");
    await expect(dialogo).toBeVisible();
    await page.keyboard.press("Escape");
    await expect(dialogo).toBeHidden();
    await expect(buscador).toBeFocused();

    await page.getByRole("link", { name: "Ir al contenido" }).focus();
    const objetivos = page.getByRole("button").or(page.getByRole("link"));
    const total = await objetivos.count();
    expect(total).toBeGreaterThanOrEqual(8);
    for (let i = 0; i < total; i += 1) {
      const el = objetivos.nth(i);
      if (!(await el.isVisible())) continue;
      const caja = await el.boundingBox();
      expect(caja, `objetivo ${i} sin caja`).toBeTruthy();
      if (!caja) continue;
      expect(caja.width, `ancho del objetivo ${i}`).toBeGreaterThanOrEqual(44);
      expect(caja.height, `alto del objetivo ${i}`).toBeGreaterThanOrEqual(44);
    }
  });

  test("R13/R15: sin violaciones de axe completo ni desbordamiento horizontal de página", async ({
    page,
  }) => {
    await page.goto("/bitacora");
    await expect(page.getByRole("table", { name: "Tabla de eventos de bitácora" })).toBeVisible();

    const seccion = await new AxeBuilder({ page })
      .include("[aria-label='Registro de eventos']")
      .analyze();
    expect(seccion.violations).toEqual([]);

    const pagina = await new AxeBuilder({ page }).analyze();
    expect(pagina.violations).toEqual([]);

    const desborde = await page.evaluate(
      () => document.documentElement.scrollWidth - window.innerWidth,
    );
    expect(desborde).toBeLessThanOrEqual(1);
  });

  test("B4/N5/R13: el texto largo sin espacios se parte y no ensancha la tabla ni la página", async ({
    page,
  }) => {
    const folioLargo = "TN-" + "X".repeat(120);
    const textoLargo = "palabra" + "l".repeat(380);
    await page.route("**/api/v2/bitacora**", async (route) => {
      await route.fulfill({
        status: 200,
        contentType: "application/json",
        body: JSON.stringify({
          eventos: [
            {
              id: 301,
              instante: "2026-12-16T12:30:00-06:00",
              actor_id: 1,
              actor_nombre: "Ana Pérez",
              accion: "nota_agregada",
              entidad: "viaje",
              entidad_id: 101,
              cliente_id: 1,
              cliente_nombre: "Transportes del Norte",
              viaje_id: 101,
              folio: folioLargo,
              tramo_numero: null,
              antes: null,
              despues: { texto: textoLargo },
              motivo: textoLargo,
              regla_proponente: null,
            },
          ],
          total: 1,
          pagina: 1,
          limite: 50,
          facetas: { clientes: [], usuarios: [], tipos: [] },
        }),
      });
    });
    await page.goto("/bitacora");
    await expect(page.getByRole("link", { name: folioLargo })).toBeVisible();

    const medidas = await page.evaluate(
      ([folio, texto]) => ({
        desbordePagina: document.documentElement.scrollWidth - window.innerWidth,
        elementos: [...document.querySelectorAll("p, a, span")]
          .filter(
            (el) =>
              (el.textContent ?? "").includes(folio) || (el.textContent ?? "").includes(texto),
          )
          .map((el) => ({
            altura: el.getBoundingClientRect().height,
            etiqueta: el.tagName,
            clase: el.className,
          })),
      }),
      [folioLargo, textoLargo],
    );
    expect(medidas.desbordePagina).toBeLessThanOrEqual(1);
    expect(medidas.elementos.length).toBeGreaterThan(0);
    // Partido en varias líneas: el elemento más alto supera con creces una línea.
    const parrafos = medidas.elementos.filter((elemento) => elemento.etiqueta === "P");
    expect(parrafos.length).toBeGreaterThanOrEqual(2);
    for (const parrafo of parrafos) {
      expect(parrafo.altura, "el texto largo debe partirse en varias líneas").toBeGreaterThan(44);
    }
  });

  test("M1/M6/R7/R13: cancelar Folio al navegar antes de 300 ms y no partir «Administrador» a 1440 px", async ({
    page,
  }) => {
    await page.setViewportSize({ width: 1440, height: 900 });
    await page.route("**/api/v2/bitacora**", async (ruta) => {
      await ruta.fulfill({
        status: 200,
        contentType: "application/json",
        body: JSON.stringify({
          eventos: [
            {
              id: 10,
              instante: "2026-12-16T12:00:00-06:00",
              actor_id: 1,
              actor_nombre: "Administrador",
              accion: "usuario_desactivado",
              entidad: "usuario",
              entidad_id: 88,
              entidad_nombre: "Juan Pérez",
              cliente_id: null,
              cliente_nombre: null,
              viaje_id: null,
              folio: null,
              tramo_numero: null,
              antes: { activo: true },
              despues: { activo: false },
              motivo: null,
              regla_proponente: null,
            },
          ],
          total: 1,
          pagina: 1,
          limite: 50,
          facetas: { clientes: [], usuarios: [], tipos: [] },
        }),
      });
    });

    await page.goto("/bitacora?cliente=1");
    const tabla = page.getByRole("table", { name: "Tabla de eventos de bitácora" });
    await expect(tabla).toBeVisible();
    await expect(tabla).toContainText("Usuario desactivado · Juan Pérez");

    const alturaActor = await page.evaluate(() => {
      const el = [...document.querySelectorAll("span")].find(
        (s) => s.textContent?.trim() === "Administrador",
      );
      return el ? el.getBoundingClientRect().height : 999;
    });
    expect(alturaActor).toBeLessThanOrEqual(28);

    const folio = page.getByLabel("Folio", { exact: true });
    await folio.fill("ABC");
    await page
      .getByRole("navigation", { name: "Navegación principal" })
      .getByRole("link", { name: "Bitácora" })
      .click();
    await page.waitForTimeout(400);
    await expect(folio).toHaveValue("");
    expect(page.url()).not.toContain("folio=ABC");

    await folio.fill("XYZ");
    await page.goBack();
    await page.waitForTimeout(400);
    await expect(folio).toHaveValue("");
    expect(page.url()).not.toContain("folio=XYZ");
  });
});
