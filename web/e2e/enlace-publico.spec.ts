// enlace-publico-seguimiento (19, parte 4, R7–R10, R15–R18): la vista
// pública en /s/<token> sin sesión: solo sale `GET /api/v2/s/<token>` (sin
// Clerk, sin fase y sin Authorization) y cada estado dice qué pasó. Las
// respuestas se instalan aquí con `page.route`, sin tocar la API sintética.
import AxeBuilder from "@axe-core/playwright";
import { expect, test } from "@playwright/test";

const TOKEN = "aBcD0123".repeat(5) + "xYz";

const VIAJE_PUBLICO = {
  folio: "TN-48340",
  economico: "101",
  estado: "en_curso",
  con_retraso: true,
  operador: "Juan Pérez",
  tramos: [
    {
      tramo_numero: 1,
      ruta: "León → Querétaro",
      origen: "Patio León",
      lugar_carga: "Planta Silao",
      destino: "Patio Querétaro",
      horarios: {
        salida_patio: "2026-12-16T08:40:00-06:00",
        cita_carga: "2026-12-16T09:00:00-06:00",
        salida_carga: "2026-12-16T10:00:00-06:00",
        descarga_programada: "2026-12-16T18:00:00-06:00",
        salida_patio_real: "2026-12-16T08:52:00-06:00",
        cita_carga_real: null,
        salida_carga_real: null,
        descarga_real: null,
        requiere_regreso_origen: false,
        regreso_origen_programado: null,
        diferencia_descarga_minutos: null,
      },
    },
  ],
};

test("R7/R10/R18: la vista pública carga solo su ruta, sin sesión ni Authorization", async ({
  page,
}) => {
  const peticionesApi: Array<{ metodo: string; ruta: string; autorizacion: string | undefined }> =
    [];
  const peticionesClerk: string[] = [];
  page.on("request", (peticion) => {
    const url = new URL(peticion.url());
    if (url.pathname.includes("con-clerk") || url.pathname.includes("@clerk"))
      peticionesClerk.push(url.pathname);
    if (url.pathname.startsWith("/api/v2/"))
      peticionesApi.push({
        metodo: peticion.method(),
        ruta: url.pathname,
        autorizacion: peticion.headers()["authorization"],
      });
  });
  await page.route("**/api/v2/s/**", async (route) => {
    await route.fulfill({
      status: 200,
      contentType: "application/json",
      body: JSON.stringify(VIAJE_PUBLICO),
    });
  });

  await page.goto(`/s/${TOKEN}`);

  await expect(page.getByRole("heading", { name: /Patio León → Patio Querétaro/ })).toBeVisible();
  await expect(page.getByText(/TN-48340 · 101/)).toBeVisible();
  await expect(page.getByText("Juan Pérez")).toBeVisible();
  await expect(page.getByText("Cita")).toBeVisible();
  await expect(page.getByText("El mapa en vivo todavía no está disponible.")).toBeVisible();
  await expect(page.getByText("Programado vs. real")).toBeVisible();
  await expect(page).toHaveTitle("Seguimiento del viaje");
  await expect(page.locator('meta[name="robots"]')).toHaveAttribute("content", "noindex, nofollow");
  await expect(page.locator('meta[name="referrer"]')).toHaveAttribute("content", "no-referrer");

  // En desarrollo el efecto puede montar dos veces: todas son ese GET, ninguna otra ruta.
  expect(peticionesApi.length).toBeGreaterThan(0);
  for (const peticion of peticionesApi) {
    expect(peticion).toEqual({
      metodo: "GET",
      ruta: `/api/v2/s/${TOKEN}`,
      autorizacion: undefined,
    });
  }

  // Correccion-4/H1: en la ruta pública no baja el paquete de Clerk.
  expect(peticionesClerk).toEqual([]);

  // Correccion-4/H2: a 390 px la tabla se lee completa desplazándola dentro
  // de su tarjeta (ninguna columna queda cortada sin poder alcanzarla).
  const ultimaColumnaAlcanzable = await page.evaluate(() => {
    const tabla = document.querySelector('table[aria-label="Horarios por hito"]');
    if (!tabla) return false;
    let contenedor: HTMLElement | null = tabla.parentElement;
    while (contenedor && getComputedStyle(contenedor).overflowX !== "auto") {
      contenedor = contenedor.parentElement;
    }
    if (!contenedor) return false;
    contenedor.scrollLeft = contenedor.scrollWidth;
    const celdas = tabla.querySelectorAll("th, td");
    const ultima = celdas[celdas.length - 1]?.getBoundingClientRect();
    const caja = contenedor.getBoundingClientRect();
    return Boolean(ultima && ultima.right <= caja.right + 1);
  });
  expect(ultimaColumnaAlcanzable).toBe(true);

  const resultados = await new AxeBuilder({ page }).include("main").analyze();
  expect(resultados.violations).toEqual([]);
  expect(
    await page.evaluate(() => document.documentElement.scrollWidth - window.innerWidth),
  ).toBeLessThanOrEqual(1);
});

test("R17: capturas de la vista pública a 1440 y 390 px", async ({ page }, testInfo) => {
  if (testInfo.project.name !== "1440" && testInfo.project.name !== "390") {
    test.skip(true, "solo en los anchos de referencia");
  }
  await page.route("**/api/v2/s/**", async (route) => {
    await route.fulfill({
      status: 200,
      contentType: "application/json",
      body: JSON.stringify(VIAJE_PUBLICO),
    });
  });
  await page.goto(`/s/${TOKEN}`);
  await expect(page.getByText("Programado vs. real")).toBeVisible();
  await page.screenshot({
    path: `../progress/enlace-publico-seguimiento/enlace-publico-${testInfo.project.name}.png`,
    fullPage: true,
  });
});

test("R8/R16: el 404 muestra el Vacio de enlace vencido", async ({ page }) => {
  await page.route("**/api/v2/s/**", async (route) => {
    await route.fulfill({
      status: 404,
      contentType: "application/json",
      body: JSON.stringify({
        error: { code: "no_encontrado", message: "Este enlace venció o no está disponible." },
      }),
    });
  });
  await page.goto(`/s/${TOKEN}`);
  await expect(page.getByText("Este enlace venció o no está disponible.")).toBeVisible();
});

test("R9/R16: el 429 dice cuánto esperar y «Reintentar» se habilita al terminar la espera", async ({
  page,
}) => {
  let peticiones = 0;
  await page.route("**/api/v2/s/**", async (route) => {
    peticiones++;
    await route.fulfill({
      status: 429,
      contentType: "application/json",
      headers: { "Retry-After": "2" },
      body: JSON.stringify({
        error: { code: "limite", message: "Espera un minuto y vuelve a intentarlo." },
      }),
    });
  });
  await page.goto(`/s/${TOKEN}`);
  await expect(page.getByText(/Espera un minuto y vuelve a intentarlo\./)).toBeVisible();
  const boton = page.getByRole("button", { name: /Reintentar en \d+ s/ });
  await expect(boton).toBeVisible();
  await expect(boton).toBeDisabled();
  const antesDelClic = peticiones;
  await boton.click({ force: true });
  // En desarrollo el efecto monta dos veces y la petición inicial se duplica;
  // lo que no debe pasar es una más por el clic con el botón deshabilitado.
  expect(peticiones).toBe(antesDelClic);
  await expect(page.getByRole("button", { name: "Reintentar" })).toBeEnabled();
});

test("correccion-4/H3: un token con formato inválido muestra el aviso del 404 sin llamar a la API", async ({
  page,
}) => {
  let peticiones = 0;
  page.on("request", (peticion) => {
    if (new URL(peticion.url()).pathname.startsWith("/api/v2/")) peticiones++;
  });
  await page.route("**/api/v2/s/**", async (route) => {
    peticiones++;
    await route.fulfill({ status: 200, contentType: "application/json", body: "{}" });
  });
  await page.goto(`/s/abc`);
  await expect(page.getByText("Este enlace venció o no está disponible.")).toBeVisible();
  expect(peticiones).toBe(0);
});

test("R16: la caída de red ofrece reintentar", async ({ page }) => {
  await page.route("**/api/v2/s/**", async (route) => {
    await route.abort("failed");
  });
  await page.goto(`/s/${TOKEN}`);
  await expect(page.getByText(/No se pudo cargar el seguimiento/)).toBeVisible();
  await expect(page.getByRole("button", { name: "Reintentar" })).toBeVisible();
});

test("detalles-4/3: con diagonal final también abre la vista pública sin sesión ni Clerk", async ({
  page,
}) => {
  const peticionesClerk: string[] = [];
  page.on("request", (peticion) => {
    const url = new URL(peticion.url());
    if (url.pathname.includes("con-clerk") || url.pathname.includes("@clerk"))
      peticionesClerk.push(url.pathname);
  });
  await page.route("**/api/v2/s/**", async (route) => {
    await route.fulfill({
      status: 200,
      contentType: "application/json",
      body: JSON.stringify(VIAJE_PUBLICO),
    });
  });
  await page.goto(`/s/${TOKEN}/`);
  await expect(page.getByText(/TN-48340 · 101/)).toBeVisible();
  await expect(page.getByText("Programado vs. real")).toBeVisible();
  expect(peticionesClerk).toEqual([]);
});
