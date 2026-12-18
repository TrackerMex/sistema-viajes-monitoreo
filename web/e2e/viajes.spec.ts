// pantalla-despacho. Referencia 06: el folio abre el detalle. La misma
// consulta paginada alimenta la tabla y la cola, incluidas sus fallas.
import AxeBuilder from "@axe-core/playwright";
import { expect, test, type Page } from "@playwright/test";
import { instalarApiSintetica, viajesDeOperacion } from "./api-sintetica";

test.use({ timezoneId: "UTC" });

const API = /\/api\/v2\/viajes(?:\?.*)?$/;
const TODOS = ["TN-48291", "TN-48305", "TN-48311", "LB-31077"];
const FILTROS = [
  ["Activos", "activos", "solo_activos", "true", TODOS.slice(0, 3)],
  ["Con retraso", "con_retraso", "con_retraso", "true", ["TN-48291"]],
  // Motor de reglas (18, R16): la API sintética no implementa `en_riesgo`
  // (ignora el parámetro y devuelve todos); el filtro real se prueba en la
  // API (`reglas_rutas`). Aquí se verifica que la web lo manda y sincroniza.
  ["En riesgo", "en_riesgo", "en_riesgo", "true", TODOS],
  ["Con incidencias", "con_incidencias", "con_incidencias", "true", ["TN-48311"]],
  ["Programados", "programados", "estado", "planificado", ["TN-48311"]],
  ["En curso", "en_curso", "estado", "en_curso", ["TN-48291", "TN-48305"]],
  ["Completados", "completados", "estado", "completado", ["LB-31077"]],
] as const;

function tabla(page: Page) {
  return page.getByRole("region", { name: "Listado de viajes" }).getByRole("table");
}

test("R7 R8 R13 R15: tabla, tramo activo, horas de CDMX y contraste AA", async ({
  page,
}, testInfo) => {
  const viajes = viajesDeOperacion();
  const sinCita = { ...viajes[2], id: 105, folio: "FC-50001", ultima_descarga: null, tramos: [] };
  await instalarApiSintetica(page, { viajes: [...viajes, sinCita] });
  await page.goto("/viajes");
  const lista = tabla(page);
  await expect(page.getByText("5 viajes", { exact: true })).toBeVisible();
  await expect(lista.getByRole("columnheader")).toHaveText([
    "Folio",
    "Ruta",
    "Operador",
    "Unidad",
    "Cita",
    "ETA",
    "Estado",
  ]);
  await expect(lista.getByRole("link")).toHaveText([...TODOS, sinCita.folio]);
  const fila = lista.getByRole("row").filter({ hasText: "TN-48291" });
  const celdas = fila.getByRole("cell");
  await expect(celdas).toHaveCount(7);
  await expect(celdas.nth(0)).toContainText("15/12/2026");
  await expect(celdas.nth(0).getByRole("link", { name: "TN-48291" })).toHaveAttribute(
    "href",
    "/viajes/101",
  );
  await expect(fila.getByRole("link")).toHaveCount(1);
  const lineasFolio = await fila.getByRole("link").evaluate((enlace) => {
    const rango = document.createRange();
    const texto = document.createTreeWalker(enlace, NodeFilter.SHOW_TEXT).nextNode();
    if (!texto) return 0;
    rango.selectNodeContents(texto);
    return rango.getClientRects().length;
  });
  expect(lineasFolio, "el folio corto cabe en una línea").toBe(1);
  await expect(fila.getByRole("button")).toHaveCount(0);
  await expect(celdas.nth(1)).toContainText("Patio Querétaro → Bodega Celaya");
  await expect(celdas.nth(1)).toContainText("Transportes del Norte");
  await expect(celdas.nth(1)).not.toContainText("Patio León");
  await expect(celdas.nth(2)).toContainText("Juan Pérez");
  await expect(celdas.nth(2)).toContainText("JP");
  await expect(celdas.nth(3)).toHaveText("TN-101");
  await expect(celdas.nth(4)).toHaveText("18:00");
  await expect(celdas.nth(4)).toHaveCSS("font-variant-numeric", /tabular-nums/);
  await expect(celdas.nth(5)).toHaveText("—");
  await expect(celdas.nth(6)).toHaveText("Con retraso");
  const terminado = lista.getByRole("row").filter({ hasText: "LB-31077" });
  await expect(terminado.getByRole("cell").nth(4)).toHaveText("19:30");
  await expect(terminado.getByRole("cell").nth(6)).toHaveText("Completado");
  await expect(
    lista.getByRole("row").filter({ hasText: sinCita.folio }).getByRole("cell").nth(4),
  ).toHaveText("—");

  await page.evaluate(() => document.fonts.ready.then(() => true));
  const axe = await new AxeBuilder({ page }).withRules(["color-contrast"]).analyze();
  expect(axe.violations).toEqual([]);
  await page.screenshot({
    path: testInfo.outputDir + "/viajes-" + testInfo.project.name + ".png",
    fullPage: Number(testInfo.project.name) >= 1024,
  });
  if (testInfo.project.name === "390") {
    // La última columna debe ser alcanzable sin desplazar toda la página.
    const desplazamiento = await lista.evaluate((elemento) => {
      const contenedor = elemento.parentElement;
      if (!contenedor) return 0;
      contenedor.scrollLeft = contenedor.scrollWidth;
      return contenedor.scrollLeft;
    });
    expect(desplazamiento).toBeGreaterThan(0);
    await expect(lista.getByRole("columnheader", { name: "Estado" })).toBeInViewport();
  }
  expect(
    await page.evaluate(() => document.documentElement.scrollWidth - innerWidth),
  ).toBeLessThanOrEqual(1);
  await celdas.nth(1).click();
  await expect(page).toHaveURL((url) => url.pathname === "/viajes");
});

test("R7: los ocho filtros sincronizan aria-pressed, URL, GET y folios visibles", async ({
  page,
}) => {
  await instalarApiSintetica(page, { viajes: viajesDeOperacion() });
  await page.goto("/viajes");
  const enlaces = tabla(page).getByRole("link");
  const todos = page.getByRole("button", { name: "Todos", exact: true });
  await expect(enlaces).toHaveText(TODOS);
  await expect(todos).toHaveAttribute("aria-pressed", "true");
  await expect(page.locator("button[aria-pressed]")).toHaveText([
    "Todos",
    ...FILTROS.map(([nombre]) => nombre),
  ]);
  for (const [nombre, filtro, clave, valor, folios] of FILTROS) {
    const boton = page.getByRole("button", { name: nombre, exact: true });
    const peticion = page.waitForRequest(API);
    await boton.press("Enter");
    const consulta = new URL((await peticion).url()).searchParams;
    expect(consulta.get(clave)).toBe(valor);
    await expect(page).toHaveURL((url) => url.searchParams.get("filtro") === filtro);
    await expect(page.locator('button[aria-pressed="true"]')).toHaveText(nombre);
    await expect(enlaces).toHaveText([...folios]);
  }
  await todos.click();
  await expect(page).toHaveURL((url) => (url.searchParams.get("filtro") ?? "todos") === "todos");
  await expect(enlaces).toHaveText(TODOS);
});

test("R7: búsqueda local con cliente y fechas, URL compartible y recarga", async ({ page }) => {
  await instalarApiSintetica(page, { viajes: viajesDeOperacion() });
  await page.goto("/viajes?cliente_id=2&desde=2026-12-14&hasta=2026-12-16");
  await expect(tabla(page).getByRole("link")).toHaveText(["TN-48305", "LB-31077"]);
  const buscar = page.getByLabel("Buscar en viajes", { exact: true });
  const consulta = page.waitForRequest(
    (r) => API.test(r.url()) && new URL(r.url()).searchParams.get("q") === "Ana Torres",
  );
  await buscar.fill("Ana Torres");
  expect(Object.fromEntries(new URL((await consulta).url()).searchParams)).toMatchObject({
    clientes: "2",
    desde: "2026-12-14",
    hasta: "2026-12-16",
    q: "Ana Torres",
  });
  await expect(page).toHaveURL((url) => url.searchParams.get("q") === "Ana Torres");
  await expect(tabla(page).getByRole("link")).toHaveText(["TN-48305"]);
  await page.reload();
  await expect(buscar).toHaveValue("Ana Torres");
  await expect(tabla(page).getByRole("link")).toHaveText(["TN-48305"]);
});

for (const [ruta, nombre, mas] of [
  ["/viajes", "Listado de viajes", "Cargar más viajes"],
  ["/despacho", "Cola de viajes", "Mostrar más"],
] as const) {
  test.describe(nombre, () => {
    test("R9: añade la segunda página sin repetir el viaje que cambió de posición", async ({
      page,
    }) => {
      const base = viajesDeOperacion()[2];
      const viajes = Array.from({ length: 51 }, (_, i) => ({
        ...base,
        id: 200 + i,
        folio: "PG-" + (1000 + i),
        tramos: base.tramos?.map((t) => ({ ...t, id: 2000 + i, viaje_id: 200 + i })) ?? [],
      }));
      await instalarApiSintetica(page, { viajes, repetirUltimo: true });
      const peticiones: URLSearchParams[] = [];
      page.on("request", (r) => {
        if (API.test(r.url())) peticiones.push(new URL(r.url()).searchParams);
      });
      await page.goto(ruta + "?filtro=programados");
      const region = page.getByRole("region", { name: nombre });
      const folios = region.getByText(/^PG-\d+$/);
      await expect(folios).toHaveCount(50);
      const boton = page.getByRole("button", { name: mas, exact: true });
      await boton.press("Enter");
      await expect(folios).toHaveText(viajes.map((v) => v.folio));
      await expect(boton).toHaveCount(0);
      for (const pagina of ["1", "2"]) {
        expect(
          peticiones.some(
            (q) =>
              q.get("pagina") === pagina &&
              q.get("limite") === "50" &&
              q.get("estado") === "planificado",
          ),
        ).toBe(true);
      }
    });

    test("R10 R11: esqueleto hasta que llega una lista vacía sin filtros", async ({ page }) => {
      await instalarApiSintetica(page, { viajes: [] });
      let liberar!: () => void;
      const espera = new Promise<void>((resolver) => {
        liberar = resolver;
      });
      await page.route(API, async (route) => {
        await espera;
        await route.fallback();
      });
      await page.goto(ruta, { waitUntil: "domcontentloaded" });
      const esqueletos = page.locator('[data-slot="skeleton"]');
      const vacio = page.getByText("No hay viajes registrados todavía.");
      try {
        await expect(esqueletos).toHaveCount(ruta === "/despacho" ? 3 : 1);
        for (const esqueleto of await esqueletos.all()) {
          await expect(esqueleto).toBeVisible();
          await expect(esqueleto.locator("output")).toHaveText(/^Cargando /);
          expect(await esqueleto.evaluate((el) => el.clientHeight)).toBeGreaterThan(0);
        }
        await expect(vacio).toHaveCount(0);
      } finally {
        liberar();
      }
      await expect(vacio).toBeVisible();
      await expect(esqueletos).toHaveCount(0);
      await expect(page.getByRole("button", { name: "Limpiar filtros" })).toHaveCount(0);
    });

    test("R11: sin coincidencias permite limpiar búsqueda y filtro", async ({ page }) => {
      await instalarApiSintetica(page);
      await page.goto(ruta + "?q=inexistente&filtro=programados");
      await expect(page.getByText("No hay viajes que coincidan con este filtro.")).toBeVisible();
      await page.getByRole("button", { name: "Limpiar filtros" }).click();
      await expect(page).toHaveURL(
        (url) =>
          !url.searchParams.has("q") && (url.searchParams.get("filtro") ?? "todos") === "todos",
      );
      await expect(page.getByRole("button", { name: "Todos", exact: true })).toHaveAttribute(
        "aria-pressed",
        "true",
      );
      await expect(page.getByRole("region", { name: nombre })).toContainText("TN-48291");
    });

    test("R12: error HTTP, falla de red y recuperación con Reintentar", async ({ page }) => {
      await instalarApiSintetica(page);
      let falla: "http" | "red" | undefined = "http";
      await page.route(API, async (route) => {
        if (falla === "http") {
          await route.fulfill({
            status: 503,
            json: { error: { code: "base_no_disponible", message: "Sin conexión" } },
          });
        } else if (falla === "red") {
          await route.abort("failed");
        } else {
          await route.fallback();
        }
      });
      await page.goto(ruta);
      const aviso = page.getByRole("alert").filter({
        hasText: "No pudimos cargar los viajes. Revisa tu conexión o vuelve a intentarlo.",
      });
      await expect(aviso).toBeVisible();
      falla = "red";
      const fallida = page.waitForEvent("requestfailed", (r) => API.test(r.url()));
      const reintentar = page
        .getByRole("region", { name: nombre })
        .getByRole("button", { name: "Reintentar" });
      await reintentar.click();
      await fallida;
      await expect(aviso).toBeVisible();
      falla = undefined;
      await reintentar.click();
      await expect(page.getByRole("region", { name: nombre })).toContainText("TN-48291");
      await expect(aviso).toHaveCount(0);
    });

    test("R13: operador, cliente y ruta largos se leen completos sin desbordar la página", async ({
      page,
    }) => {
      const base = viajesDeOperacion()[1];
      const operador = "María Fernanda Guadalupe Hernández Villalobos del Valle García Montes";
      const cliente =
        "Distribuidora Logística Internacional del Centro y Norte de México S.A. de C.V.";
      const origen = "Parque Industrial Querétaro Norte, acceso de unidades de carga, andén veinte";
      await instalarApiSintetica(page, {
        viajes: [
          {
            ...base,
            operador,
            cliente_nombre: cliente,
            tramos: base.tramos?.map((t) => ({ ...t, origen })) ?? [],
          },
        ],
      });
      await page.goto(ruta);
      const region = page.getByRole("region", { name: nombre });
      for (const dato of [operador, cliente, origen]) {
        const campo = region.getByText(dato);
        await expect(campo).toBeVisible();
        expect(
          await campo.evaluate((el) => {
            const estilo = getComputedStyle(el);
            return (
              estilo.textOverflow !== "ellipsis" &&
              estilo.whiteSpace !== "nowrap" &&
              el.scrollWidth <= el.clientWidth + 1 &&
              el.scrollHeight <= el.clientHeight + 1
            );
          }),
          dato,
        ).toBe(true);
      }
      expect(
        await page.evaluate(() => document.documentElement.scrollWidth - innerWidth),
      ).toBeLessThanOrEqual(1);
    });
  });
}

test("R8 R13 R14: el folio corto tiene un objetivo de 44 px y el cliente sin espacios no estira la tabla", async ({
  page,
}) => {
  const viaje = { ...viajesDeOperacion()[0], folio: "1", cliente_nombre: "Cliente".repeat(25) };
  await instalarApiSintetica(page, { viajes: [viaje] });
  await page.goto("/viajes");
  const enlace = tabla(page).getByRole("link", { name: "1", exact: true });
  await expect(enlace).toBeVisible();
  const caja = await enlace.boundingBox();
  expect(caja?.width).toBeGreaterThanOrEqual(44);
  expect(caja?.height).toBeGreaterThanOrEqual(44);
  const ancho = await tabla(page)
    .getByText(viaje.cliente_nombre)
    .evaluate((el) => el.getBoundingClientRect().width);
  expect(ancho).toBeLessThan(Math.max(500, (page.viewportSize()?.width ?? 0) / 2));
});
