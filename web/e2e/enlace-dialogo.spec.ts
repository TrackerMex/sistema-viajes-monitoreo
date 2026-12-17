// enlace-publico-seguimiento (19, parte 3, R11–R16 del diálogo): el diálogo
// «Compartir seguimiento» desde Mis viajes, con la API sintética compartida
// (sin editarla) y las rutas del enlace respondidas aquí (`page.route`).
// Playwright: E2E_PUERTO=4179, a 1440/1024/768/390 px con axe completo
// sobre el contenido y el diálogo, y capturas en 1440 y 390.
import AxeBuilder from "@axe-core/playwright";
import { expect, test, type Page } from "@playwright/test";

import type { components } from "../src/lib/api/tipos";
import { instalarApiSintetica, viajesDeOperacion } from "./api-sintetica";

const TOKEN = "token-de-prueba-0123456789-abcdefghij";

/** Respuesta simulada con la forma exacta del contrato (`EnlaceDelViaje`). */
const ENLACE_SIMULADO: components["schemas"]["EnlaceDelViaje"] = {
  url: `/s/${TOKEN}`,
  mostrar_mapa: true,
  mostrar_horarios: true,
  mostrar_operador: false,
  vence_el: "2026-12-23T12:00:00-06:00",
};

const respuestaSimulada = (
  enlace: components["schemas"]["EnlaceDelViaje"],
): components["schemas"]["RespuestaDeEnlace"] => ({ enlace });

async function instalarEnlace(
  page: Page,
  opciones: { rol?: "cliente_editor" | "cliente_lector" | "monitorista" } = {},
) {
  const peticiones: Array<{ metodo: string; cuerpo: string; cabeceras: Record<string, string> }> =
    [];
  let creado = false;
  await instalarApiSintetica(page, {
    rol: opciones.rol ?? "cliente_editor",
    viajes: [...viajesDeOperacion()],
  });
  await page.route("**/api/v2/fase", async (route) => {
    await route.fulfill({
      status: 200,
      contentType: "application/json",
      body: JSON.stringify({
        escritura_nativa: true,
        solo_lectura: false,
        ultimo_refresco: new Date().toISOString(),
        atrasado: false,
      }),
    });
  });
  await page.route("**/api/v2/viajes/*/enlaces", async (route) => {
    const peticion = route.request();
    peticiones.push({
      metodo: peticion.method(),
      cuerpo: peticion.postData() ?? "",
      cabeceras: peticion.headers(),
    });
    const responder = (estado: number, cuerpo: unknown) =>
      route.fulfill({
        status: estado,
        contentType: "application/json",
        body: JSON.stringify(cuerpo),
      });
    if (peticion.method() === "GET") {
      if (!creado) {
        await responder(404, {
          error: { code: "no_encontrado", message: "No encontramos ese enlace." },
        });
        return;
      }
      await responder(200, respuestaSimulada(ENLACE_SIMULADO));
      return;
    }
    if (peticion.method() === "POST") {
      creado = true;
      const cuerpo = (JSON.parse(peticion.postData() ?? "{}") ??
        {}) as components["schemas"]["EnlaceNuevo"];
      await responder(
        201,
        respuestaSimulada({
          ...ENLACE_SIMULADO,
          mostrar_mapa: cuerpo.mostrar_mapa ?? ENLACE_SIMULADO.mostrar_mapa,
          mostrar_horarios: cuerpo.mostrar_horarios ?? ENLACE_SIMULADO.mostrar_horarios,
          mostrar_operador: cuerpo.mostrar_operador ?? ENLACE_SIMULADO.mostrar_operador,
        }),
      );
      return;
    }
    if (peticion.method() === "PATCH") {
      const cuerpo = (JSON.parse(peticion.postData() ?? "{}") ??
        {}) as components["schemas"]["CambioDeEnlace"];
      await responder(
        200,
        respuestaSimulada({
          ...ENLACE_SIMULADO,
          mostrar_mapa: cuerpo.mostrar_mapa ?? ENLACE_SIMULADO.mostrar_mapa,
          mostrar_horarios: cuerpo.mostrar_horarios ?? ENLACE_SIMULADO.mostrar_horarios,
          mostrar_operador: cuerpo.mostrar_operador ?? ENLACE_SIMULADO.mostrar_operador,
        }),
      );
      return;
    }
    await responder(204, {});
  });
  return peticiones;
}

test("R11–R16: el diálogo crea el enlace, lo muestra para copiar y pasa axe", async ({
  page,
}, testInfo) => {
  const peticiones = await instalarEnlace(page);
  await page.goto("/mis-viajes");

  await page.getByRole("button", { name: "Compartir seguimiento" }).click();
  const dialogo = page.getByRole("dialog");
  await expect(dialogo.getByRole("heading", { name: "Compartir seguimiento" })).toBeVisible();
  await expect(dialogo.getByRole("switch", { name: "Mapa de la ruta" })).toBeVisible();
  await expect(
    dialogo.getByRole("switch", { name: "Horarios programados y reales" }),
  ).toBeVisible();
  await expect(dialogo.getByRole("switch", { name: "Nombre del operador" })).toBeVisible();
  await expect(dialogo.getByLabel(/Vigencia del enlace/)).toBeVisible();
  await expect(dialogo).not.toContainText("Destinatarios");

  await dialogo.getByRole("switch", { name: "Nombre del operador" }).click();
  await dialogo.getByRole("button", { name: "Crear enlace" }).click();

  await expect(page.getByText("Enlace creado. Cópialo y compártelo por tu cuenta.")).toBeVisible();
  const campoEnlace = dialogo.getByLabel(/Enlace público/);
  await expect(campoEnlace).toHaveValue(new RegExp(`/s/${TOKEN}$`));
  const alta = peticiones.find((p) => p.metodo === "POST");
  expect(alta).toBeTruthy();
  expect(alta?.cabeceras["idempotency-key"]).toMatch(/^[0-9a-f-]{36}$/);
  expect(alta?.cabeceras["if-match"]).toBeUndefined();
  expect(JSON.parse(alta?.cuerpo ?? "{}")).toMatchObject({ mostrar_operador: true });

  const resultados = await new AxeBuilder({ page })
    .include('[data-slot="dialog-content"]')
    .analyze();
  expect(resultados.violations).toEqual([]);
  expect(
    await page.evaluate(() => document.documentElement.scrollWidth - window.innerWidth),
  ).toBeLessThanOrEqual(1);

  if (testInfo.project.name === "1440" || testInfo.project.name === "390") {
    await dialogo.screenshot({
      path: `../progress/enlace-publico-seguimiento/enlace-dialogo-${testInfo.project.name}.png`,
    });
  }
});

test("R14: cliente_lector no ve el botón de compartir", async ({ page }) => {
  await instalarEnlace(page, { rol: "cliente_lector" });
  await page.goto("/mis-viajes");
  await expect(page.getByRole("button", { name: "Compartir seguimiento" })).toHaveCount(0);
});

test("R11/R14: desde el detalle de monitoreo el botón abre el diálogo con el subtítulo del tramo elegido", async ({
  page,
}) => {
  await instalarEnlace(page, { rol: "monitorista" });
  await page.goto("/viajes/101");
  const boton = page.getByRole("button", { name: "Compartir seguimiento" });
  await expect(boton).toBeVisible();
  await boton.click();
  const dialogo = page.getByRole("dialog");
  await expect(dialogo.getByRole("heading", { name: "Compartir seguimiento" })).toBeVisible();
  await expect(dialogo.getByText("TN-48291 · Patio Querétaro → Bodega Celaya")).toBeVisible();
  await expect(dialogo.getByRole("switch", { name: "Mapa de la ruta" })).toBeVisible();
  await expect(dialogo.getByRole("button", { name: "Crear enlace" })).toBeVisible();
});
