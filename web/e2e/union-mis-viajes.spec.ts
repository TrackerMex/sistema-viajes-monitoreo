// Unión 15+19 en Mis viajes: un cliente_editor ve en la misma pantalla las
// acciones del portal (Duplicar viaje, Agregar tramo, Corregir programación
// si aplica) y «Compartir seguimiento» de la 19, en ese orden, sin
// desborde a 390 px y con el foco devuelto al cerrar el diálogo del enlace.
// Playwright: E2E_PUERTO=4184, en los cuatro anchos de referencia.
import { expect, test, type Page } from "@playwright/test";

import { instalarApiSintetica, viajesDeOperacion } from "./api-sintetica";

const TOKEN = "token-de-union-0123456789-abcdefghijklmno";

async function instalarUnion(page: Page) {
  await instalarApiSintetica(page, {
    rol: "cliente_editor",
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
    const responder = (estado: number, cuerpo: unknown) =>
      route.fulfill({
        status: estado,
        contentType: "application/json",
        body: JSON.stringify(cuerpo),
      });
    if (peticion.method() === "GET") {
      await responder(404, {
        error: { code: "no_encontrado", message: "No encontramos ese enlace." },
      });
      return;
    }
    await responder(201, {
      enlace: {
        url: `/s/${TOKEN}`,
        mostrar_mapa: true,
        mostrar_horarios: true,
        mostrar_operador: false,
        vence_el: "2026-12-23T12:00:00-06:00",
      },
    });
  });
}

test("union-15+19: en Mis viajes conviven las acciones del portal y «Compartir seguimiento»", async ({
  page,
}) => {
  await instalarUnion(page);
  // Viaje 102: cliente 2, el del editor de la sesión sintética.
  await page.goto("/mis-viajes?viaje=102");

  const compartir = page.getByRole("button", { name: "Compartir seguimiento" });
  const duplicar = page.getByRole("link", { name: "Duplicar viaje" });
  const agregar = page.getByRole("link", { name: "Agregar tramo" });
  const corregir = page.getByRole("link", { name: "Corregir programación" });
  await expect(compartir).toBeVisible();
  await expect(duplicar).toBeVisible();
  await expect(agregar).toBeVisible();

  // Orden en el documento: Compartir (en la tarjeta Resumen) va antes que
  // las acciones del portal; Corregir, si el tramo es corregible hoy, va
  // tras Agregar tramo.
  const orden = await page.evaluate(() => {
    const buscados = [
      "Compartir seguimiento",
      "Duplicar viaje",
      "Agregar tramo",
      "Corregir programación",
    ];
    return [...document.querySelectorAll("a, button")]
      .map((el) => (el.textContent ?? "").trim())
      .filter((texto) => buscados.includes(texto));
  });
  expect(orden.slice(0, 3)).toEqual(["Compartir seguimiento", "Duplicar viaje", "Agregar tramo"]);
  if (orden.length > 3) {
    expect(orden[3]).toBe("Corregir programación");
  }

  // Sin desborde horizontal en ningún ancho (incluido 390 px).
  expect(
    await page.evaluate(() => document.documentElement.scrollWidth - window.innerWidth),
  ).toBeLessThanOrEqual(1);

  // El diálogo del enlace abre, cierra con Esc y devuelve el foco al botón.
  await compartir.click();
  const dialogo = page.getByRole("dialog");
  await expect(dialogo.getByRole("heading", { name: "Compartir seguimiento" })).toBeVisible();
  await page.keyboard.press("Escape");
  await expect(dialogo).toBeHidden();
  await expect(compartir).toBeFocused();

  // La acción del portal lleva a Planificar (agregar tramo) y al volver
  // Mis viajes sigue mostrando ambas cosas en la misma pantalla.
  await agregar.click();
  await expect(page.getByRole("heading", { name: /Planificar/ }).first()).toBeVisible();
  await page.goBack();
  await expect(page.getByRole("heading", { name: "Mis viajes" })).toBeVisible();
  await expect(compartir).toBeVisible();
  await expect(duplicar).toBeVisible();
});
