// R24 de convivencia y R29 de autenticación. La sesión de Clerk se conserva
// cuando el importador cambia los permisos del usuario en la siguiente copia.
import { expect, test, type Page } from "@playwright/test";

import { instalarApiSintetica, viajesDeOperacion } from "./api-sintetica";

async function volverAlPortal(page: Page) {
  const siguiente = page.waitForResponse("**/api/v2/fase");
  await page.evaluate(() => window.dispatchEvent(new Event("visibilitychange")));
  await siguiente;
}

test("R24 R29: la misma sesión pierde el grupo de monitoreo al cambiar de copia", async ({
  page,
}) => {
  await instalarApiSintetica(page, { rol: "admin" });
  await page.goto("/inicio");
  await expect(page.getByRole("region", { name: "Viaje destacado" })).toContainText("TN-48291");

  // El segundo escenario tiene otra marca de importación y un rol de cliente.
  await instalarApiSintetica(page, { rol: "cliente_lector", viajes: [] });
  await volverAlPortal(page);

  await expect(page.getByText("Sin permiso", { exact: true })).toBeVisible();
  await expect(page.locator("body")).not.toContainText("TN-48291");
  await page.getByRole("link", { name: "Ir a Mis viajes" }).click();
  await expect(page.getByRole("heading", { name: "Mis viajes" })).toBeVisible();
  await expect(page.getByText("Logística Bajío").first()).toBeVisible();
});

test("R24: un 403 en la copia nueva retira la lista y el resumen del cliente", async ({ page }) => {
  const cliente = {
    rol: "cliente_lector" as const,
    viajes: viajesDeOperacion().filter((viaje) => viaje.cliente_id === 2),
  };
  await instalarApiSintetica(page, cliente);
  await page.goto("/mis-viajes");
  await expect(page.getByRole("region", { name: "Resumen del viaje" })).toBeVisible();
  await expect(page.getByRole("region", { name: "Viajes de la empresa" })).toContainText(
    "TN-48305",
  );

  await instalarApiSintetica(page, cliente);
  await page.route("**/api/v2/viajes**", (route) =>
    route.fulfill({
      status: 403,
      json: { error: { code: "sin_permiso", message: "Sin permiso." } },
    }),
  );
  const rechazo = page.waitForResponse((respuesta) => respuesta.status() === 403);
  await volverAlPortal(page);
  await rechazo;
  await expect(page.getByRole("region", { name: "Resumen del viaje" })).toHaveCount(0);
  await expect(page.locator("body")).not.toContainText("TN-48305");
});
