// pantalla-despacho. Los cuatro proyectos de Inicio fijan los anchos. La
// referencia 02 da la estructura; el mapa y el motor (03) aún no operan.
import AxeBuilder from "@axe-core/playwright";
import { expect, test, type Locator, type Page } from "@playwright/test";
import { hoyEnCdmx, instalarApiSintetica, viajesDeOperacion } from "./api-sintetica";

test.use({ timezoneId: "UTC" });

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

function region(page: Page, nombre: string) {
  return page.getByRole("region", { name: nombre, exact: true });
}

function tarjeta(page: Page, folio: string) {
  return region(page, "Cola de viajes").getByRole("button").filter({ hasText: folio });
}

async function caja(elemento: Locator) {
  await expect(elemento).toBeVisible();
  const rect = await elemento.boundingBox();
  if (!rect) throw new Error("Región sin dimensiones");
  return rect;
}

// Leer los tokens resueltos por el navegador, sin copiar la paleta a las pruebas.
async function colores(page: Page) {
  return page.evaluate(() => {
    const muestra = document.createElement("span");
    muestra.style.color = "var(--color-acento)";
    muestra.style.backgroundColor = "var(--color-fondo)";
    document.body.append(muestra);
    const estilo = getComputedStyle(muestra);
    const valores = { acento: estilo.color, fondo: estilo.backgroundColor };
    muestra.remove();
    return valores;
  });
}

for (const [ruta, titulo, contenido] of [
  ["/despacho", "Despacho", "Cola de viajes"],
  ["/viajes", "Viajes", "Listado de viajes"],
] as const) {
  test.describe(titulo, () => {
    test("R1 R2 R14: marco de monitoreo, buscador por teclado y objetivos de 44 px", async ({
      page,
    }) => {
      await instalarApiSintetica(page, { rol: "admin" });
      const consulta = page.waitForRequest((r) => new URL(r.url()).pathname === "/api/v2/viajes");
      await page.goto(ruta);
      await expect(
        page.getByRole("heading", { level: 1, name: titulo, exact: true }),
      ).toBeVisible();
      await expect(page.getByText(new RegExp("^Operación / " + titulo + "$", "i"))).toBeVisible();
      await expect(region(page, contenido)).toContainText("TN-48291");
      expect((await consulta).method()).toBe("GET");

      const nav = page.getByRole("navigation", { name: "Navegación principal" });
      for (const destino of ["Inicio", "Viajes", "Despacho"]) {
        const enlace = nav.getByRole("link", { name: destino, exact: true });
        await expect(enlace).toHaveAttribute("href", "/" + destino.toLowerCase());
        if (titulo === destino) await expect(enlace).toHaveAttribute("aria-current", "page");
      }
      await expect(page.locator("body")).not.toContainText(/Nuevo viaje|Vista cliente/i);
      await expect(page.getByRole("button", { name: /notificaciones|campana/i })).toHaveCount(0);
      const buscar = page.getByRole("button", { name: "Buscar viaje, unidad…" });
      await expect(buscar).toBeVisible();
      await page.keyboard.press("Control+k");
      const dialogo = page.getByRole("dialog");
      await expect(dialogo).toBeVisible();
      await dialogo.getByRole("searchbox").fill("TN-48291");
      await expect(dialogo).toContainText("Bodega Celaya");
      await page.keyboard.press("Escape");
      await expect(dialogo).toBeHidden();
      await expect(buscar).toBeFocused();
      await expect(buscar).toHaveCSS("outline-width", "2px");
      await expect(buscar).toHaveCSS("outline-color", (await colores(page)).acento);

      // El enlace de salto solo ocupa su tamaño completo al recibir el foco.
      await page.getByRole("link", { name: "Ir al contenido" }).focus();
      const controles = page
        .getByRole("button")
        .or(page.getByRole("link"))
        .or(page.getByRole("searchbox"))
        .or(page.getByRole("textbox"));
      const pequenos = await controles.evaluateAll((nodos) =>
        nodos.flatMap((nodo) => {
          const { width, height } = nodo.getBoundingClientRect();
          return width < 44 || height < 44
            ? [{ nombre: nodo.getAttribute("aria-label") ?? nodo.textContent, width, height }]
            : [];
        }),
      );
      expect(pequenos).toEqual([]);
    });

    test("R1: el grupo cliente no llega a pedir el listado", async ({ page }) => {
      await instalarApiSintetica(page, { rol: "cliente_editor" });
      const consultas: string[] = [];
      page.on("request", (r) => {
        if (new URL(r.url()).pathname === "/api/v2/viajes") consultas.push(r.url());
      });
      await page.goto(ruta);
      await expect(
        page.getByText("Esta sección es solo para el centro de monitoreo."),
      ).toBeVisible();
      await expect(page.getByRole("link", { name: "Ir a Mis viajes" })).toHaveAttribute(
        "href",
        "/mis-viajes",
      );
      await expect(region(page, contenido)).toHaveCount(0);
      expect(consultas).toEqual([]);
    });
  });
}

test("R1 R4: el indicador de Inicio conserva los viajes en curso con retraso de hoy", async ({
  page,
}) => {
  const fecha = hoyEnCdmx();
  await instalarApiSintetica(page);
  await page.goto("/inicio?clientes=1");
  const indicador = region(page, "Indicadores de hoy").getByRole("button", {
    name: /^Con retraso:/,
  });
  await expect(indicador).toBeVisible();
  const consulta = page.waitForRequest((r) => {
    const url = new URL(r.url());
    return url.pathname === "/api/v2/viajes" && url.searchParams.get("limite") === "50";
  });
  await indicador.click();
  await expect(page).toHaveURL((url) => url.pathname === "/despacho");
  await expect(tarjeta(page, "TN-48291")).toHaveAttribute("aria-current", "true");
  expect(Object.fromEntries(new URL(page.url()).searchParams)).toMatchObject({
    desde: fecha,
    hasta: fecha,
    clientes: "1",
  });
  expect(Object.fromEntries(new URL((await consulta).url()).searchParams)).toMatchObject({
    clientes: "1",
    estado: "en_curso",
    con_retraso: "true",
    desde: fecha,
    hasta: fecha,
  });
  await expect(tarjeta(page, "TN-48311")).toHaveCount(0);
});

test.describe("Despacho", () => {
  test.beforeEach(async ({ page }) => {
    await instalarApiSintetica(page, { viajes: viajesDeOperacion() });
    await instalarMapa(page);
  });

  test("R3 R4 R5 R6 R14 R15: cola, resumen, turno y acciones en cada ancho, contraste AA", async ({
    page,
  }, testInfo) => {
    await page.clock.setFixedTime(new Date("2026-12-15T11:58:00-06:00"));
    await page.goto("/despacho");
    const cola = region(page, "Cola de viajes");
    const resumen = region(page, "Viaje seleccionado");
    const turno = region(page, "Turno de operadores");
    const acciones = region(page, "Acciones propuestas del motor");
    await expect(cola).toContainText(/Cola de viajes\s*4/i);
    const primera = tarjeta(page, "TN-48291");
    await expect(primera).toHaveAttribute("aria-current", "true");
    for (const dato of [
      "Con retraso",
      "Transportes del Norte",
      "15/12/2026",
      "Patio Querétaro → Bodega Celaya",
      "Cita 18:00",
      "JP",
      "Juan Pérez",
      "TN-101",
    ])
      await expect(primera).toContainText(dato);
    await expect(primera).not.toContainText("Patio León");
    await expect(tarjeta(page, "LB-31077")).toContainText("Real 19:42");
    await expect(resumen).toContainText("TN-48291");
    await expect(resumen).toContainText("Con retraso");
    await expect(resumen).toContainText("Patio Querétaro → Bodega Celaya");
    await expect(resumen.getByRole("link", { name: "Ver viaje", exact: true })).toHaveAttribute(
      "href",
      "/viajes/101",
    );
    await expect(page.getByRole("region", { name: "Mapa de despacho" })).toBeVisible();
    await expect(
      page.getByText("El mapa de despacho llegará con la integración de GPS en vivo."),
    ).toHaveCount(0);
    await expect(turno.getByRole("link", { name: "Ver viajes" })).toHaveAttribute(
      "href",
      "/viajes",
    );
    // Motor de reglas (18, R20): en solo lectura el panel muestra su aviso.
    await expect(acciones).toContainText("Las acciones propuestas llegan con el motor de reglas.");
    await expect(acciones.getByRole("button")).toHaveCount(0);
    await expect(page.locator("body")).not.toContainText(/Aprobar desvío|Cambiar la ruta/);

    await page.evaluate(() => document.fonts.ready.then(() => true));
    const [izq, centro, abajo, der] = await Promise.all([
      caja(cola),
      caja(resumen),
      caja(turno),
      caja(acciones),
    ]);
    const ancho = Number(testInfo.project.name);
    expect(abajo.y).toBeGreaterThanOrEqual(centro.y + centro.height - 1);
    if (ancho >= 1024) {
      expect(centro.x).toBeGreaterThanOrEqual(izq.x + izq.width - 1);
      expect(Math.abs(centro.y - izq.y)).toBeLessThanOrEqual(1);
    } else {
      expect(centro.y).toBeGreaterThanOrEqual(izq.y + izq.height - 1);
    }
    if (ancho >= 1280) {
      expect(der.x).toBeGreaterThanOrEqual(centro.x + centro.width - 1);
      expect(Math.abs(der.y - centro.y)).toBeLessThanOrEqual(1);
    } else {
      expect(der.y).toBeGreaterThanOrEqual(abajo.y + abajo.height - 1);
    }
    expect(
      await page.evaluate(() => document.documentElement.scrollWidth - innerWidth),
    ).toBeLessThanOrEqual(1);
    const axe = await new AxeBuilder({ page }).withRules(["color-contrast"]).analyze();
    expect(axe.violations).toEqual([]);
    await page.screenshot({
      path: testInfo.outputDir + "/despacho-" + ancho + ".png",
      fullPage: ancho >= 1024,
    });
  });

  test("R4 R5 R14: selección por teclado, foco, carrusel y enlace recuperable", async ({
    page,
  }, testInfo) => {
    await page.emulateMedia({ reducedMotion: "reduce" });
    await page.goto("/despacho");
    const primera = tarjeta(page, "TN-48291");
    const segunda = tarjeta(page, "TN-48305");
    const lista = region(page, "Cola de viajes").getByRole("list").filter({ hasText: "TN-48291" });
    await expect(primera).toBeVisible();
    if (testInfo.project.name === "390") {
      await expect(lista).toHaveCSS("overflow-x", "auto");
      await expect(lista).toHaveCSS("scroll-behavior", "auto");
      expect(await lista.evaluate((el) => el.scrollWidth > el.clientWidth)).toBe(true);
    }
    await primera.focus();
    await page.keyboard.press("Tab");
    await expect(segunda).toBeFocused();
    await expect(segunda).toBeInViewport();
    const { acento, fondo } = await colores(page);
    await expect(segunda).toHaveCSS("outline-width", "2px");
    await expect(segunda).toHaveCSS("outline-color", acento);
    await page.keyboard.press("Enter");
    await expect(segunda).toHaveAttribute("aria-current", "true");
    await expect(primera).not.toHaveAttribute("aria-current", "true");
    await expect(segunda).toHaveCSS("border-top-width", "2px");
    await expect(segunda).toHaveCSS("border-top-color", acento);
    await expect(segunda).toHaveCSS("background-color", fondo);
    const resumen = region(page, "Viaje seleccionado");
    for (const texto of [
      "TN-48305",
      "Patio Querétaro → Patio León",
      "Ana Torres",
      "LB-201",
      "15:00",
    ]) {
      await expect(resumen).toContainText(texto);
    }
    await expect(resumen.getByRole("link", { name: "Ver viaje", exact: true })).toHaveAttribute(
      "href",
      "/viajes/102",
    );
    await expect(page).toHaveURL((url) => url.searchParams.get("viaje") === "102");
    await page.reload();
    await expect(segunda).toHaveAttribute("aria-current", "true");
    await expect(resumen).toContainText("TN-48305");
  });

  test("R4: filtros de la cola conservan cliente, fechas y búsqueda del enlace", async ({
    page,
  }) => {
    const consultas: URLSearchParams[] = [];
    page.on("request", (r) => {
      const url = new URL(r.url());
      if (url.pathname === "/api/v2/viajes") consultas.push(url.searchParams);
    });
    const datos = { cliente_id: "1", desde: "2026-12-14", hasta: "2026-12-16", q: "TN-" };
    await page.goto("/despacho?" + new URLSearchParams({ ...datos, viaje: "103" }));
    await expect(tarjeta(page, "TN-48311")).toHaveAttribute("aria-current", "true");
    await expect(tarjeta(page, "TN-48305")).toHaveCount(0);
    const filtros = region(page, "Cola de viajes").locator("button[aria-pressed]");
    // Motor de reglas (18, R16): la cola suma el filtro «En riesgo».
    await expect(filtros).toHaveText(["Todos", "Con retraso", "En riesgo", "Programados"]);
    for (const [nombre, filtro, folio, parametro, valor] of [
      ["Con retraso", "con_retraso", "TN-48291", "con_retraso", "true"],
      ["Programados", "programados", "TN-48311", "estado", "planificado"],
    ] as const) {
      const boton = page.getByRole("button", { name: nombre, exact: true });
      await boton.press("Space");
      await expect(boton).toHaveAttribute("aria-pressed", "true");
      await expect(page).toHaveURL(
        (url) =>
          url.searchParams.get("filtro") === filtro &&
          Object.entries(datos).every(([k, v]) => url.searchParams.get(k) === v),
      );
      await expect(tarjeta(page, folio)).toHaveAttribute("aria-current", "true");
      await expect(
        region(page, "Cola de viajes").getByRole("button").filter({ hasText: /TN-48/ }),
      ).toHaveCount(1);
      const consulta = consultas.find((q) => q.get(parametro) === valor);
      expect(consulta && Object.fromEntries(consulta)).toMatchObject({
        clientes: "1",
        desde: datos.desde,
        hasta: datos.hasta,
        q: datos.q,
      });
    }
    await page.getByRole("button", { name: "Todos", exact: true }).click();
    await expect(tarjeta(page, "TN-48291")).toBeVisible();
    await expect(tarjeta(page, "TN-48311")).toBeVisible();
  });
});
