// mensajes-viaje (23, parte 3, R12/R13): la campana de mensajes del cliente
// (solo mensajes, sondeo, al abrir navega y la conversación marca al verse)
// y la sección «Mensajes» dentro del panel de monitoreo de la 12.
// Respuestas propias con `page.route`, sin tocar la API sintética compartida.
// Playwright: E2E_PUERTO=4182, a 1440/1024/768/390 px con axe y capturas.
import AxeBuilder from "@axe-core/playwright";
import { expect, test, type Page } from "@playwright/test";

import { instalarApiSintetica, viajesDeOperacion } from "./api-sintetica";

const CONVERSACIONES = [
  {
    viaje_id: 42,
    folio: "TN-48340",
    cliente: "Transportes del Norte",
    ultimo_mensaje: {
      id: 10,
      autor_nombre: "Ana Ruiz",
      origen: "monitorista",
      cuerpo: "Salimos a las ocho desde el patio.",
      created_at: "2026-12-16T10:00:00-06:00",
    },
    no_leidos: 3,
  },
];

interface PeticionMensajes {
  metodo: string;
  ruta: string;
  cuerpo: string;
}

async function instalarMensajes(
  page: Page,
  opciones: {
    rol?: "cliente_editor" | "monitorista";
    conversaciones?: unknown[];
    fallar?: boolean;
  } = {},
) {
  const peticiones: PeticionMensajes[] = [];
  const peticionesApi: string[] = [];
  page.on("request", (peticion) => {
    const url = new URL(peticion.url());
    if (url.pathname.startsWith("/api/v2/"))
      peticionesApi.push(`${peticion.method()} ${url.pathname}`);
  });
  await instalarApiSintetica(page, {
    rol: opciones.rol ?? "cliente_editor",
    viajes: [...viajesDeOperacion()],
  });
  // La fase sintética compartida es de solo lectura y la conversación no
  // marca en solo lectura (R12): aquí las marcas de mensajes sí proceden,
  // como ya dicen las respuestas de notificaciones de abajo.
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
  // R12: el viaje del aviso (42) no está entre los viajes de la operación
  // sintética: Mis viajes lo pide por su id y su conversación marca leída
  // al mostrarse, hasta su último mensaje (id 10, el del aviso).
  await page.route("**/api/v2/viajes/42", async (route) => {
    const base = viajesDeOperacion()[0]!;
    await route.fulfill({
      status: 200,
      contentType: "application/json",
      body: JSON.stringify({
        viaje: { ...base, id: 42, folio: "TN-48340", tramos: base.tramos ?? [] },
      }),
    });
  });
  await page.route("**/api/v2/viajes/*/mensajes**", async (route) => {
    const ruta = new URL(route.request().url()).pathname;
    const viajeId = Number(/^\/api\/v2\/viajes\/(\d+)\/mensajes$/.exec(ruta)?.[1] ?? 0);
    await route.fulfill({
      status: 200,
      contentType: "application/json",
      body: JSON.stringify({
        mensajes: [
          {
            id: 10,
            viaje_id: viajeId,
            autor_nombre: "Ana Ruiz",
            origen: "monitoreo",
            cuerpo: "Salimos a las ocho desde el patio.",
            regla_proponente: null,
            created_at: "2026-12-16T10:00:00-06:00",
          },
        ],
        total: 1,
        hay_anteriores: false,
        pagina: 1,
        limite: 50,
      }),
    });
  });
  await page.route("**/api/v2/notificaciones/mensajes**", async (route) => {
    const peticion = route.request();
    peticiones.push({
      metodo: peticion.method(),
      ruta: new URL(peticion.url()).pathname,
      cuerpo: peticion.postData() ?? "",
    });
    if (opciones.fallar) {
      await route.abort("failed");
      return;
    }
    const conversaciones = opciones.conversaciones ?? CONVERSACIONES;
    const cuerpo =
      peticion.method() === "POST"
        ? { conversaciones, no_leidos: 0, solo_lectura: false }
        : {
            conversaciones,
            no_leidos: conversaciones.reduce(
              (acc: number, c: { no_leidos?: number }) => acc + (c.no_leidos ?? 0),
              0,
            ),
            solo_lectura: false,
          };
    await route.fulfill({
      status: 200,
      contentType: "application/json",
      body: JSON.stringify(cuerpo),
    });
  });
  return { peticiones, peticionesApi };
}

test("R12: la campana del cliente muestra solo mensajes, abre el aviso navegando al viaje y la conversación al verse lo marca leído", async ({
  page,
}) => {
  const { peticiones, peticionesApi } = await instalarMensajes(page);
  await page.goto("/mis-viajes?viaje=102");

  const campana = page.getByRole("button", { name: "Mensajes: 3 sin leer" });
  await expect(campana).toBeVisible();
  await campana.click();

  const panel = page.getByRole("dialog", { name: /Mensajes/i });
  await expect(panel.getByRole("heading", { name: "Mensajes" })).toBeVisible();
  await expect(panel.getByText(/TN-48340/)).toBeVisible();
  await expect(panel.getByText(/Salimos a las ocho/)).toBeVisible();

  await panel.getByRole("button", { name: /TN-48340/ }).click();
  await expect(page).toHaveURL(/viaje=42/);
  // El viaje 42 no venía en la lista cargada: Mis viajes lo pidió por su id
  // y la conversación, al mostrarse, marcó hasta el último mensaje visto.
  await expect(page.getByRole("region", { name: "Mensajes del viaje" })).toBeVisible();
  await expect
    .poll(() =>
      peticiones.some(
        (p) =>
          p.metodo === "POST" &&
          p.ruta === "/api/v2/notificaciones/mensajes/marcar-leida" &&
          JSON.parse(p.cuerpo || "{}").viaje_id === 42,
      ),
    )
    .toBe(true);
  const marca = peticiones.find(
    (p) =>
      p.metodo === "POST" &&
      p.ruta === "/api/v2/notificaciones/mensajes/marcar-leida" &&
      JSON.parse(p.cuerpo || "{}").viaje_id === 42,
  );
  expect(JSON.parse(marca?.cuerpo ?? "{}")).toEqual({ viaje_id: 42, hasta: 10 });

  // El cliente nunca pide las planificaciones de monitoreo.
  expect(peticionesApi.some((r) => r.includes("/notificaciones/planificaciones"))).toBe(false);
});

test("R12/R13: estados de la campana del cliente, controles de 44 px, axe y capturas", async ({
  page,
}, testInfo) => {
  await instalarMensajes(page, { conversaciones: [] });
  await page.goto("/mis-viajes?viaje=102");
  const campana = page.getByRole("button", { name: "Mensajes" });
  // 44 × 44 en el disparador.
  const caja = await campana.boundingBox();
  expect(caja?.width).toBeGreaterThanOrEqual(44);
  expect(caja?.height).toBeGreaterThanOrEqual(44);
  await campana.click();
  const panel = page.getByRole("dialog", { name: /Mensajes/i });
  await expect(panel.getByText("Sin mensajes sin leer.")).toBeVisible();

  const resultados = await new AxeBuilder({ page })
    .include('[data-slot="dialog-content"], [role="dialog"]')
    .analyze();
  expect(resultados.violations).toEqual([]);
  expect(
    await page.evaluate(() => document.documentElement.scrollWidth - window.innerWidth),
  ).toBeLessThanOrEqual(1);

  if (testInfo.project.name === "1440" || testInfo.project.name === "390") {
    await panel.screenshot({
      path: `../progress/mensajes-viaje/campana-${testInfo.project.name}.png`,
    });
  }
});

test("R13: si la campana de mensajes falla al cargar, el error ofrece Reintentar", async ({
  page,
}) => {
  await instalarMensajes(page, { fallar: true });
  await page.goto("/mis-viajes?viaje=102");
  await page.getByRole("button", { name: "Mensajes" }).click();
  const panel = page.getByRole("dialog", { name: /Mensajes/i });
  await expect(panel.getByText(/No se pudieron cargar los mensajes/)).toBeVisible();
  await expect(panel.getByRole("button", { name: "Reintentar" })).toBeVisible();
});

test("R12: en monitoreo las dos secciones conviven en el mismo panel", async ({ page }) => {
  await instalarMensajes(page, { rol: "monitorista" });
  await page.goto("/inicio");
  const campana = page.getByRole("button", { name: /sin leer/ }).first();
  await expect(campana).toBeVisible();
  await campana.click();
  const panel = page.getByRole("dialog", { name: /Planificaciones/i });
  await expect(panel.getByRole("heading", { name: "Planificaciones" })).toBeVisible();
  await expect(panel.getByRole("heading", { name: "Mensajes" })).toBeVisible();
  await expect(panel.getByText(/TN-48340/)).toBeVisible();
});
