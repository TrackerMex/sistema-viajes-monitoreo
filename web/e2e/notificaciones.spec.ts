import AxeBuilder from "@axe-core/playwright";
import { expect, test } from "@playwright/test";

import { hoyEnCdmx, instalarApiSintetica } from "./api-sintetica";

test.describe("R13–R15: campana y panel de notificaciones", () => {
  test("R13/R14: abre el panel sin desbordar ni quedar bajo la barra, pasa axe y guarda capturas 1440/390", async ({
    page,
  }, testInfo) => {
    await instalarApiSintetica(page, { notificaciones: { soloLectura: false } });
    await page.goto("/inicio");

    const campana = page.getByRole("button", {
      name: "Planificaciones registradas por clientes: 1 sin leer",
    });
    await expect(campana).toBeVisible();

    const cajaCampana = await campana.boundingBox();
    expect(cajaCampana).not.toBeNull();
    expect(cajaCampana!.width).toBeGreaterThanOrEqual(44);
    expect(cajaCampana!.height).toBeGreaterThanOrEqual(44);

    await campana.click();

    const panel = page.getByRole("dialog", { name: /Planificaciones/i });
    await expect(panel).toBeVisible();
    await expect(panel).toContainText("Transportes del Norte");
    await expect(panel).toContainText("2 nuevos");

    // Sin desbordamiento horizontal en el documento ni en el panel.
    const sinDesborde = await page.evaluate(
      () => document.documentElement.scrollWidth <= window.innerWidth,
    );
    expect(sinDesborde).toBe(true);

    const cajaPanel = await panel.boundingBox();
    expect(cajaPanel).not.toBeNull();
    const anchoViewport = page.viewportSize()!.width;
    expect(cajaPanel!.x).toBeGreaterThanOrEqual(0);
    expect(cajaPanel!.x + cajaPanel!.width).toBeLessThanOrEqual(anchoViewport);

    // En celular (debajo de 768 px), el panel no queda debajo de la barra inferior.
    if (anchoViewport < 768) {
      const nav = page.getByRole("navigation", { name: "Navegación principal" });
      const cajaNav = await nav.boundingBox();
      expect(cajaNav).not.toBeNull();
      expect(cajaPanel!.y + cajaPanel!.height).toBeLessThanOrEqual(cajaNav!.y);
    }

    // Axe completo en el panel abierto y en toda la página (excepto
    // label-content-name-mismatch preexistente en MenuCuenta/FilaKpis).
    const axePanel = await new AxeBuilder({ page }).include('[role="dialog"]').analyze();
    expect(axePanel.violations).toEqual([]);

    const axePagina = await new AxeBuilder({ page })
      .disableRules(["label-content-name-mismatch"])
      .analyze();
    expect(axePagina.violations).toEqual([]);

    if (testInfo.project.name === "1440" || testInfo.project.name === "390") {
      await page.screenshot({
        path: `../progress/migracion-notificaciones/campana-${testInfo.project.name}.png`,
        fullPage: false,
      });
    }
  });

  test("R15: en post-corte marca leído y navega a /despacho con filtros", async ({ page }) => {
    const hoy = hoyEnCdmx();
    let marcoLeida = false;
    await instalarApiSintetica(page, { notificaciones: { soloLectura: false } });
    page.on("request", (req) => {
      if (req.url().includes("/api/v2/notificaciones/planificaciones/marcar-leida")) {
        marcoLeida = true;
      }
    });

    await page.goto("/inicio");
    await page
      .getByRole("button", { name: "Planificaciones registradas por clientes: 1 sin leer" })
      .click();

    const panel = page.getByRole("dialog", { name: /Planificaciones/i });
    await panel.getByRole("button", { name: /Transportes del Norte/i }).click();

    await expect(page).toHaveURL(new RegExp(`/despacho\\?cliente_id=1&desde=${hoy}&hasta=${hoy}`));
    expect(marcoLeida).toBe(true);
  });

  test("R15: en solo_lectura navega a /despacho sin llamar a marcar-leida", async ({ page }) => {
    const hoy = hoyEnCdmx();
    let marcoLeida = false;
    await instalarApiSintetica(page, { notificaciones: { soloLectura: true } });
    page.on("request", (req) => {
      if (req.url().includes("/api/v2/notificaciones/planificaciones/marcar-leida")) {
        marcoLeida = true;
      }
    });

    await page.goto("/inicio");
    await page
      .getByRole("button", { name: "Planificaciones registradas por clientes: 1 sin leer" })
      .click();

    const panel = page.getByRole("dialog", { name: /Planificaciones/i });
    await expect(
      panel.getByText(
        "Modo solo lectura: las notificaciones se actualizan con la sincronización y aún no se pueden marcar como leídas.",
      ),
    ).toBeVisible();
    await expect(panel.getByRole("button", { name: "Marcar todas" })).toBeDisabled();

    await panel.getByRole("button", { name: /Transportes del Norte/i }).click();
    await expect(page).toHaveURL(new RegExp(`/despacho\\?cliente_id=1&desde=${hoy}&hasta=${hoy}`));
    expect(marcoLeida).toBe(false);
  });

  test("R13: con rol cliente no muestra campana ni consulta notificaciones", async ({ page }) => {
    let pidioNotificaciones = false;
    await instalarApiSintetica(page, { rol: "cliente_editor" });
    page.on("request", (req) => {
      if (req.url().includes("/api/v2/notificaciones/")) {
        pidioNotificaciones = true;
      }
    });

    await page.goto("/mis-viajes");
    await expect(page.getByRole("heading", { name: /Mis viajes/i })).toBeVisible();
    await expect(
      page.getByRole("button", { name: /Planificaciones registradas por clientes/i }),
    ).toHaveCount(0);
    expect(pidioNotificaciones).toBe(false);
  });
});
