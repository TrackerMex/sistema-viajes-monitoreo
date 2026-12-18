// motor-reglas (18, R20–R24): el panel del motor y su diálogo en Inicio, y
// la sección Reglas de Administración. Respuestas propias con `page.route`,
// sin tocar la API sintética compartida.
// Playwright: E2E_PUERTO=4183, a 1440/1024/768/390 px con axe y capturas.
import AxeBuilder from "@axe-core/playwright";
import { expect, test, type Page } from "@playwright/test";

import { instalarApiSintetica, viajesDeOperacion } from "./api-sintetica";

const ACCION = {
  id: 7,
  alerta_id: 3,
  regla: "salida_tarde",
  viaje_id: 102,
  folio: "TN-48305",
  tramo_numero: 1,
  tipo: "abrir_incidencia",
  parametros: {
    tipo: "Salida de carga tardía",
    severidad: "media",
    notas: "La salida de carga fue 38 min después de lo programado.",
  },
  estado: "pendiente",
  decidido_por: null,
  decidido_en: null,
  motivo_descarte: null,
  version: 1,
  creada_en: "2026-12-16T12:00:00-06:00",
};

const REGLA = {
  clave: "salida_tarde",
  nombre: "Salida de carga tardía",
  descripcion: "Un tramo en curso cuya salida de carga llegó tarde.",
  condicion: "Salida de carga real − salida de carga programada > umbral",
  umbral: 30,
  unidad: "min",
  activa: true,
  severidad: "media",
};

async function instalarMotor(
  page: Page,
  opciones: { rol?: "monitorista" | "admin"; lectura?: boolean } = {},
) {
  await instalarApiSintetica(page, {
    rol: opciones.rol ?? "monitorista",
    viajes: [...viajesDeOperacion()],
  });
  // La fase sintética compartida es de solo lectura; aquí el motor sí corre.
  await page.route("**/api/v2/fase", async (route) => {
    await route.fulfill({
      status: 200,
      contentType: "application/json",
      body: JSON.stringify({
        escritura_nativa: !(opciones.lectura ?? false),
        solo_lectura: opciones.lectura ?? false,
        ultimo_refresco: new Date().toISOString(),
        atrasado: false,
      }),
    });
  });
  await page.route("**/api/v2/eventos", async (route) => {
    await route.fulfill({ status: 200, contentType: "text/event-stream", body: "" });
  });
  await page.route("**/api/v2/acciones**", async (route) => {
    const peticion = route.request();
    if (peticion.method() === "POST") {
      await route.fulfill({
        status: 200,
        contentType: "application/json",
        body: JSON.stringify({ ...ACCION, estado: "aprobada", version: 2 }),
      });
      return;
    }
    if (peticion.method() === "PATCH") {
      await route.fulfill({
        status: 200,
        contentType: "application/json",
        body: JSON.stringify({ ...ACCION, version: 2 }),
      });
      return;
    }
    await route.fulfill({
      status: 200,
      contentType: "application/json",
      body: JSON.stringify({ acciones: [ACCION], total: 1 }),
    });
  });
  await page.route("**/api/v2/alertas/resumen**", async (route) => {
    await route.fulfill({
      status: 200,
      contentType: "application/json",
      body: JSON.stringify({ "102": { activas: 1, en_riesgo: true } }),
    });
  });
  await page.route("**/api/v2/reglas**", async (route) => {
    await route.fulfill({
      status: 200,
      contentType: "application/json",
      body: JSON.stringify({ reglas: [REGLA] }),
    });
  });
}

test("R20/R21: el panel muestra la propuesta y el diálogo decide con controles de 44 px, axe y capturas", async ({
  page,
}, testInfo) => {
  await instalarMotor(page);
  await page.goto("/inicio");
  const panel = page.getByRole("region", { name: "Acciones propuestas del motor" });
  await expect(panel).toBeVisible();
  await expect(panel.getByText("Por aprobar · 1")).toBeVisible();

  await panel.getByRole("button", { name: /TN-48305/ }).click();
  const dialogo = page.getByRole("dialog");
  await expect(dialogo).toBeVisible();
  await expect(dialogo.getByText(/MOTOR DE REGLAS · TN-48305/)).toBeVisible();
  await expect(dialogo.getByText(/La decisión quedará guardada en la bitácora/)).toBeVisible();

  const aprobar = dialogo.getByRole("button", { name: "Aprobar" });
  const caja = await aprobar.boundingBox();
  expect(caja?.height).toBeGreaterThanOrEqual(44);

  const resultados = await new AxeBuilder({ page })
    .include('[data-slot="dialog-content"], [role="dialog"]')
    .analyze();
  expect(resultados.violations).toEqual([]);
  expect(
    await page.evaluate(() => document.documentElement.scrollWidth - window.innerWidth),
  ).toBeLessThanOrEqual(1);

  if (testInfo.project.name === "1440" || testInfo.project.name === "390") {
    await dialogo.screenshot({
      path: `../progress/motor-reglas/motor-${testInfo.project.name}.png`,
    });
  }
});

test("R22: Administración muestra Reglas al admin y se las niega a un monitorista", async ({
  page,
}) => {
  await instalarMotor(page, { rol: "admin" });
  await page.goto("/admin/reglas");
  await expect(page.getByRole("link", { name: "Reglas" })).toBeVisible();
  await expect(page.getByText("Salida de carga tardía", { exact: true })).toBeVisible();
  const campo = page.getByLabel("Umbral de Salida de carga tardía");
  await expect(campo).toHaveValue("30");

  const paginaMonitorista = await page.context().newPage();
  await instalarMotor(paginaMonitorista, { rol: "monitorista" });
  await paginaMonitorista.goto("/admin/reglas");
  await expect(
    paginaMonitorista.getByText("Tu rol no tiene permiso para esta sección"),
  ).toBeVisible();
  await expect(paginaMonitorista.getByLabel("Umbral de Salida de carga tardía")).toHaveCount(0);
});
