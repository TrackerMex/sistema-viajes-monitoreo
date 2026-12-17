// migracion-portal-cliente (15), R50–R64: /planificar en los cuatro anchos
// (1440, 1024, 768, 390) con axe completo, controles de 44 px, equivalencia
// estructural con la captura 14 y capturas en
// progress/migracion-portal-cliente/planificar-<ancho>.png.
import AxeBuilder from "@axe-core/playwright";
import { expect, test, type Locator, type Page } from "@playwright/test";
import { mkdirSync } from "node:fs";
import { join, resolve } from "node:path";

import { hoyEnCdmx, instalarApiSintetica, viajesDeOperacion } from "./api-sintetica";

test.use({ timezoneId: "UTC" });

/**
 * La API sintética trae la fase apagada; aquí se enciende y se agregan los
 * catálogos con la forma del contrato real (`tipos.ts`): `Unidad` con
 * `version`, `Operador` del catálogo y `RutaFrecuente` completa.
 */
async function instalarPlanificar(
  page: Page,
  rol: "cliente_editor" | "cliente_lector" = "cliente_editor",
): Promise<{ cuerpoDelEnvio: () => unknown }> {
  await instalarApiSintetica(page, {
    rol,
    viajes: [...viajesDeOperacion()],
  });
  let cuerpo: unknown;
  await page.route("**/api/v2/**", async (route) => {
    const url = new URL(route.request().url());
    const ruta = url.pathname;
    const responder = (estado: number, cuerpoRespuesta: unknown) =>
      route.fulfill({
        status: estado,
        contentType: "application/json",
        body: cuerpoRespuesta === undefined ? "" : JSON.stringify(cuerpoRespuesta),
      });

    if (ruta === "/api/v2/fase")
      return responder(200, {
        escritura_nativa: true,
        solo_lectura: false,
        ultimo_refresco: new Date().toISOString(),
        atrasado: false,
      });
    if (ruta === "/api/v2/unidades")
      return responder(200, {
        unidades: [
          {
            id: 11,
            economico: "101",
            placas: "ABC-1",
            operador_id: 5,
            operador: "Juan Pérez",
            version: "u11",
          },
          {
            id: 12,
            economico: "102",
            placas: null,
            operador_id: 6,
            operador: "Ana Torres",
            version: "u12",
          },
        ],
      });
    if (ruta === "/api/v2/operadores")
      return responder(200, {
        operadores: [
          {
            id: 5,
            nombre: "Juan Pérez",
            telefonos: "477 000 0000",
            version: "o5",
            created_at: "2026-12-16T05:00:00-06:00",
            updated_at: "2026-12-16T05:00:00-06:00",
          },
          {
            id: 6,
            nombre: "Ana Torres",
            telefonos: "477 111 1111",
            version: "o6",
            created_at: "2026-12-16T05:00:00-06:00",
            updated_at: "2026-12-16T05:00:00-06:00",
          },
        ],
        total: 2,
      });
    if (ruta === "/api/v2/empalmes") return responder(200, { empalmes: [] });
    if (ruta === "/api/v2/rutas-frecuentes" && route.request().method() === "GET")
      return responder(200, {
        rutas: [
          {
            id: 7,
            ruta: "León → Querétaro",
            origen: "Patio León",
            lugar_carga: "Planta Silao",
            destino: "Patio Querétaro",
            instrucciones: "Caseta 2",
            etiqueta: "León → Querétaro",
            veces_usada: 3,
            es_favorito: false,
            es_ruta_frecuente: false,
          },
        ],
        total: 1,
      });
    if (ruta === "/api/v2/rutas-frecuentes/ocultar") return responder(204, undefined);
    if (ruta === "/api/v2/viajes" && route.request().method() === "POST") {
      cuerpo = route.request().postDataJSON();
      const folio = (cuerpo as { folio?: string })?.folio ?? "TN-1";
      return responder(201, { viaje: { id: 301, folio } });
    }
    return route.fallback();
  });
  return { cuerpoDelEnvio: () => cuerpo };
}

async function llenarFormulario(page: Page) {
  const hoy = hoyEnCdmx();
  await page.getByLabel(/Folio/).fill("TN-1");
  await page.getByRole("combobox", { name: /Unidad/ }).selectOption("11");
  await expect(page.getByLabel(/Operador/)).toHaveValue("5");
  await page.getByLabel(/Origen/).fill("Patio León");
  await page.getByLabel(/Destino/).fill("Patio Querétaro");
  await page.getByLabel(/Salida de patio \(fecha\)/).fill(hoy);
  await page.getByLabel(/Salida de patio \(hora\)/).fill("08:40");
  await page.getByLabel(/Cita de carga \(fecha\)/).fill(hoy);
  await page.getByLabel(/Cita de carga \(hora\)/).fill("09:00");
  await page.getByLabel(/Salida de carga \(fecha\)/).fill(hoy);
  await page.getByLabel(/Salida de carga \(hora\)/).fill("10:00");
  await page.getByLabel(/Descarga \(fecha\)/).fill(hoy);
  await page.getByLabel(/Descarga \(hora\)/).fill("18:00");
}

test("R51 R52 R53 R56 R63 R64: estructura de la captura 14, axe completo, 44 px y capturas", async ({
  page,
}, testInfo) => {
  await instalarPlanificar(page);
  await page.goto("/planificar");

  await expect(page.getByRole("heading", { level: 1, name: "Planificar viaje" })).toBeVisible();
  await expect(page.getByText("Datos generales")).toBeVisible();
  await expect(page.getByLabel(/Fecha de inicio/)).toHaveAttribute("min", hoyEnCdmx());
  await expect(page.getByText("Horarios en hora de Ciudad de México")).toBeVisible();
  await expect(page.getByRole("heading", { name: "Tramo 1" })).toBeVisible();
  await expect(page.getByText("Horarios programados")).toBeVisible();
  await expect(page.getByLabel(/Salida de patio \(hora\)/)).toBeVisible();
  await expect(page.getByLabel("Instrucciones para el operador")).toBeVisible();
  await expect(page.getByRole("button", { name: "Agregar tramo" })).toBeVisible();
  await expect(page.getByRole("button", { name: "Enviar a monitoreo" })).toBeVisible();
  const resumen = page.getByRole("region", { name: "Resumen del viaje" });
  await expect(resumen).toBeVisible();
  await expect(page.getByRole("region", { name: "Validaciones" })).toBeVisible();
  // R51/R63: el resumen va a la derecha del formulario desde 1024 px y debajo en celular.
  const geometria = await page.evaluate(() => {
    window.scrollTo(0, 0);
    const folio = document.querySelector('input[name="folio"]')?.getBoundingClientRect();
    const resumen = document
      .querySelector('[aria-label="Resumen del viaje"]')
      ?.getBoundingClientRect();
    return { folio, resumen };
  });
  expect(geometria.folio).toBeTruthy();
  expect(geometria.resumen).toBeTruthy();
  if (Number(testInfo.project.name) >= 1024) {
    expect(geometria.resumen!.x).toBeGreaterThan(geometria.folio!.x + geometria.folio!.width);
  } else {
    expect(geometria.resumen!.y).toBeGreaterThan(geometria.folio!.y);
  }
  await expect(page.locator("body")).not.toContainText(
    /Vista cliente|Guardar borrador|Carretera|Distancia/,
  );

  await page.getByRole("link", { name: "Ir al contenido" }).focus();
  const medidas = await page
    .locator(
      "a:visible, button:visible:not([role='checkbox']), input:visible:not([type='checkbox']), select:visible, textarea:visible",
    )
    .evaluateAll((els) =>
      els.map((el) => {
        const r = el.getBoundingClientRect();
        return {
          texto: `${el.tagName.toLowerCase()} name=${el.getAttribute("name") ?? ""} type=${el.getAttribute("type") ?? ""} id=${el.id} '${(el.getAttribute("aria-label") ?? el.textContent ?? "").trim().slice(0, 40)}'`,
          w: r.width,
          h: r.height,
        };
      }),
    );
  for (const medida of medidas) {
    expect(medida.w, `ancho 44 px para ${medida.texto}`).toBeGreaterThanOrEqual(44);
    expect(medida.h, `alto 44 px para ${medida.texto}`).toBeGreaterThanOrEqual(44);
  }
  await page.getByRole("link", { name: "Ir al contenido" }).blur();

  await page.evaluate(() => document.fonts.ready.then(() => true));
  const axe = await new AxeBuilder({ page }).analyze();
  // Axe completo: la única violación es preexistente y ajena a esta pantalla,
  // el botón del menú de cuenta del marco (iniciales visibles contra su
  // nombre accesible); la corrige su dueño. Se excluye solo ese nodo.
  const propias = axe.violations.filter(
    (violacion) =>
      !(
        violacion.id === "label-content-name-mismatch" &&
        violacion.nodes.every((nodo) => nodo.html.includes("Menú de la cuenta"))
      ),
  );
  expect(propias).toEqual([]);
  expect(
    await page.evaluate(() => document.documentElement.scrollWidth - innerWidth),
  ).toBeLessThanOrEqual(1);

  const ancho = testInfo.project.name;
  const carpeta = resolve(process.cwd(), "../progress/migracion-portal-cliente");
  mkdirSync(carpeta, { recursive: true });
  await resumen.scrollIntoViewIfNeeded();
  await page.screenshot({
    path: join(carpeta, `planificar-${ancho}.png`),
    fullPage: Number(ancho) >= 1024,
  });
});

test("R57: enviar un viaje válido muestra el toast y lleva a Mis viajes con el viaje nuevo", async ({
  page,
}, testInfo) => {
  test.skip(testInfo.project.name !== "1440", "el flujo completo se prueba a 1440 px");
  const { cuerpoDelEnvio } = await instalarPlanificar(page);
  await page.goto("/planificar");
  await llenarFormulario(page);
  await expect(page.getByText("Unidad y operador disponibles")).toBeVisible();
  await page.getByRole("button", { name: "Enviar a monitoreo" }).click();
  await expect(page).toHaveURL(/\/mis-viajes\?viaje=301/);
  await expect(
    page.getByText("Viaje TN-1 enviado a monitoreo · aparece en Mis viajes y en Despacho"),
  ).toBeVisible();
  const cuerpo = cuerpoDelEnvio() as { tramos: Array<Record<string, string>> };
  expect(cuerpo.tramos[0]?.salida_patio).toMatch(/T08:40:00-06:00$/);
});

test("R50: cliente_lector ve Sin permiso en /planificar y no consulta catálogos", async ({
  page,
}) => {
  const rutas: string[] = [];
  page.on("request", (request) => rutas.push(new URL(request.url()).pathname));
  await instalarApiSintetica(page, { rol: "cliente_lector", viajes: [] });
  await page.goto("/planificar");
  await expect(page.getByText("Sin permiso")).toBeVisible();
  await expect(
    page.getByText(
      "Tu usuario solo puede consultar viajes. Pide a un usuario editor de tu empresa que programe el viaje.",
    ),
  ).toBeVisible();
  expect(
    rutas.some(
      (ruta) => ruta.startsWith("/api/v2/unidades") || ruta.startsWith("/api/v2/operadores"),
    ),
  ).toBe(false);
});

test("R50 R61: Mis viajes ofrece Planificar y Duplicar al editor, y duplicar abre el formulario lleno", async ({
  page,
}, testInfo) => {
  test.skip(testInfo.project.name !== "1440", "la acción se prueba a 1440 px");
  await instalarPlanificar(page);
  await page.goto("/mis-viajes");
  // R50: hay dos («navegación» y encabezado); el primero es el de la navegación.
  const accion = page.getByRole("link", { name: "Planificar viaje" }).first();
  await expect(accion).toBeVisible();
  await expect(accion).toHaveAttribute("href", "/planificar");

  await expect(page.getByRole("link", { name: "Duplicar viaje" })).toBeVisible();
  await expect(page.getByRole("link", { name: "Agregar tramo" })).toBeVisible();
  // Sin dia_captura (la API sintética no lo trae) no hay tramo corregible (R62).
  await expect(page.getByRole("link", { name: "Corregir programación" })).toHaveCount(0);

  await page.getByRole("link", { name: "Duplicar viaje" }).click();
  await expect(page).toHaveURL(/\/planificar\?duplicar=101/);
  await expect(
    page.getByText("Copia del viaje TN-48291. Escribe el folio nuevo y revisa la fecha."),
  ).toBeVisible();
  await expect(page.getByLabel(/Folio/)).toHaveValue("");
});

test("R51: con un cliente la miga es su nombre y no hay selector «Cliente»", async ({
  page,
}, testInfo) => {
  test.skip(testInfo.project.name !== "1440", "la miga se prueba a 1440 px");
  await instalarPlanificar(page);
  await page.goto("/planificar");
  await expect(page.getByText("Logística Bajío", { exact: true }).first()).toBeVisible();
  await expect(page.getByRole("combobox", { name: /^Cliente/ })).toHaveCount(0);
});

test("R51: con varios clientes la miga es «PORTAL DEL CLIENTE» y hay selector «Cliente»", async ({
  page,
}, testInfo) => {
  test.skip(testInfo.project.name !== "1440", "la miga se prueba a 1440 px");
  await instalarPlanificar(page);
  await page.route("**/api/v2/auth/yo", (route) =>
    route.fulfill({
      status: 200,
      contentType: "application/json",
      body: JSON.stringify({
        usuario: {
          nombre: "Ana Pérez",
          correo: "ana@example.com",
          rol: "cliente_editor",
          clientes: [
            { id: 2, nombre: "Logística Bajío" },
            { id: 3, nombre: "Transportes Dos" },
          ],
        },
      }),
    }),
  );
  await page.goto("/planificar");
  await expect(page.getByText("PORTAL DEL CLIENTE", { exact: true })).toBeVisible();
  const selector = page.getByRole("combobox", { name: /^Cliente/ });
  await expect(selector).toBeVisible();
  await expect(selector.locator("option")).toHaveCount(3);
});

test("R60: Esc equivale a «Seguir capturando» y el foco empieza en ese botón", async ({
  page,
}, testInfo) => {
  test.skip(testInfo.project.name !== "1440", "el foco real se prueba a 1440 px");
  await instalarPlanificar(page);
  await page.goto("/planificar");
  await page.getByLabel(/Folio/).fill("TN-1");
  await page.getByRole("link", { name: "Volver a Mis viajes" }).click();
  const seguir = page.getByRole("button", { name: "Seguir capturando" });
  await expect(seguir).toBeVisible();
  await expect(seguir).toBeFocused();
  await page.keyboard.press("Escape");
  await expect(page.getByRole("dialog")).toBeHidden();
  await expect(page).toHaveURL(/\/planificar/);
  await expect(page.getByLabel(/Folio/)).toHaveValue("TN-1");
});

test("R63: a 390 px los textos largos se parten sin desbordar ni truncarse en el resumen", async ({
  page,
}, testInfo) => {
  test.skip(testInfo.project.name !== "390", "el apilado se prueba a 390 px");
  await instalarPlanificar(page);
  await page.goto("/planificar");
  await llenarFormulario(page);
  const largo = "Parque Industrial Querétaro Norte, acceso de unidades de carga, andén veinte";
  await page.getByLabel(/Origen/).fill(largo);
  await page.getByLabel(/Destino/).fill("Bodega de salida nacional poniente, puerta doce");
  const resumen = page.getByRole("region", { name: "Resumen del viaje" });
  await expect(resumen).toContainText(largo);
  await expect(resumen).toContainText("Bodega de salida nacional poniente, puerta doce");
  expect(
    await page.evaluate(() => document.documentElement.scrollWidth - innerWidth),
  ).toBeLessThanOrEqual(1);
});

test("R60: salir con cambios sin enviar pregunta con el diálogo", async ({ page }, testInfo) => {
  test.skip(testInfo.project.name !== "1440", "el diálogo se prueba a 1440 px");
  await instalarPlanificar(page);
  await page.goto("/planificar");
  await page.getByLabel(/Folio/).fill("TN-1");
  await page.getByRole("link", { name: "Volver a Mis viajes" }).click();
  await expect(page.getByRole("dialog")).toBeVisible();
  await expect(page.getByText("Lo que capturaste se perderá.")).toBeVisible();
  await page.getByRole("button", { name: "Seguir capturando" }).click();
  await expect(page.getByRole("dialog")).toBeHidden();
  await expect(page).toHaveURL(/\/planificar/);
  await page.getByRole("link", { name: "Volver a Mis viajes" }).click();
  await page.getByRole("button", { name: "Salir sin enviar" }).click();
  await expect(page).toHaveURL(/\/mis-viajes/);
});

// R50/R65/R67 a 390 px: la barra inferior cabe con los destinos del rol y el
// menú de la cuenta, todos de 44 × 44 px y dentro del ancho de la pantalla.
const DESTINOS_POR_ROL = [
  [
    "cliente_editor",
    ["Mis viajes", "Planificar viaje", "Mis solicitudes", "Unidades", "Contactos", "Mis informes"],
  ],
  ["cliente_lector", ["Mis viajes", "Mis solicitudes", "Unidades", "Contactos", "Mis informes"]],
] as const;

for (const [rol, destinos] of DESTINOS_POR_ROL) {
  test(`R50: a 390 px la barra inferior de ${rol} cabe con sus destinos y el menú de la cuenta`, async ({
    page,
  }, testInfo) => {
    test.skip(testInfo.project.name !== "390", "la barra inferior solo se ve a 390 px");
    await instalarPlanificar(page, rol);
    await page.goto("/mis-viajes");
    const anchoPantalla = page.viewportSize()?.width ?? 390;
    const nav = page.getByRole("navigation", { name: "Navegación principal" });
    await expect(nav).toBeVisible();

    const medir = async (selector: Locator, nombre: string) => {
      const caja = await selector.boundingBox();
      expect(caja, `caja visible para ${nombre}`).not.toBeNull();
      expect(caja!.width, `ancho 44 px para ${nombre}`).toBeGreaterThanOrEqual(44);
      expect(caja!.height, `alto 44 px para ${nombre}`).toBeGreaterThanOrEqual(44);
      expect(caja!.x + caja!.width, `${nombre} dentro de la pantalla`).toBeLessThanOrEqual(
        anchoPantalla,
      );
      expect(caja!.x, `${nombre} dentro de la pantalla`).toBeGreaterThanOrEqual(0);
    };

    // En la barra caben 5; con más, van 4 y el resto en «Más» (R40 del marco).
    const enBarra = destinos.length > 5 ? destinos.slice(0, 4) : destinos;
    for (const destino of enBarra) {
      const enlace = nav.getByRole("link", { name: destino });
      await expect(enlace, `destino ${destino}`).toBeVisible();
      await medir(enlace, destino);
    }
    if (destinos.length > 5) {
      await nav.getByRole("button", { name: "Más" }).click();
      for (const destino of destinos.slice(4)) {
        const enlace = page.getByRole("menuitem", { name: destino });
        await expect(enlace, `destino ${destino}`).toBeVisible();
        await medir(enlace, destino);
      }
      await page.keyboard.press("Escape");
    }
    if (rol === "cliente_lector")
      await expect(nav.getByRole("link", { name: "Planificar viaje" })).toHaveCount(0);
    const cuenta = nav.getByRole("button", { name: "Menú de la cuenta" });
    await expect(cuenta).toBeVisible();
    await medir(cuenta, "Menú de la cuenta");
    await expect(
      await page.evaluate(() => document.documentElement.scrollWidth - innerWidth),
    ).toBeLessThanOrEqual(1);
  });
}

test("R63/C11: buscador de rutas con lista abierta pasa axe con resultados y sin resultados", async ({
  page,
}) => {
  await instalarPlanificar(page, "cliente_editor");
  await page.goto("/planificar");
  const buscador = page.getByLabel("Ruta frecuente");
  await buscador.click();
  await expect(page.getByRole("list", { name: "Rutas guardadas" })).toBeVisible();

  const axeConResultados = await new AxeBuilder({ page }).analyze();
  const propiasCon = axeConResultados.violations.filter(
    (v) =>
      !(
        v.id === "label-content-name-mismatch" &&
        v.nodes.every((n) => n.html.includes("Menú de la cuenta"))
      ),
  );
  expect(propiasCon).toEqual([]);

  await page.route("**/api/v2/rutas-frecuentes**", async (route) => {
    await route.fulfill({
      status: 200,
      contentType: "application/json",
      body: JSON.stringify({ rutas: [] }),
    });
  });
  await buscador.fill("zzz-sin-coincidencias");
  await expect(
    page.getByText("No hay rutas guardadas que coincidan. Escribe la ruta a mano."),
  ).toBeVisible();

  const axeSinResultados = await new AxeBuilder({ page }).analyze();
  const propiasSin = axeSinResultados.violations.filter(
    (v) =>
      !(
        v.id === "label-content-name-mismatch" &&
        v.nodes.every((n) => n.html.includes("Menú de la cuenta"))
      ),
  );
  expect(propiasSin).toEqual([]);
});

/** `AAAA-MM-DD` de hoy en la operación más los días indicados. */
function diaDentroDe(dias: number): string {
  const dia = new Date(`${hoyEnCdmx()}T12:00:00Z`);
  dia.setUTCDate(dia.getUTCDate() + dias);
  return dia.toISOString().slice(0, 10);
}

test("R53 R56 R57: con otra fecha de inicio el viaje sale para ese día sin tocar los horarios", async ({
  page,
}, testInfo) => {
  test.skip(testInfo.project.name !== "1440", "el flujo completo se prueba a 1440 px");
  const { cuerpoDelEnvio } = await instalarPlanificar(page);
  await page.goto("/planificar");
  const fecha = diaDentroDe(2);
  await page.getByLabel(/Folio/).fill("TN-1");
  await page.getByRole("combobox", { name: /Unidad/ }).selectOption("11");
  await page.getByLabel(/Fecha de inicio/).fill(fecha);
  await page.getByLabel(/Origen/).fill("Patio León");
  await page.getByLabel(/Destino/).fill("Patio Querétaro");
  await page.getByLabel(/Salida de patio \(hora\)/).fill("08:40");
  await page.getByLabel(/Cita de carga \(hora\)/).fill("09:00");
  await page.getByLabel(/Salida de carga \(hora\)/).fill("10:00");
  await page.getByLabel(/Descarga \(hora\)/).fill("18:00");
  await expect(page.getByLabel(/Descarga \(fecha\)/)).toHaveValue(fecha);
  await page.getByRole("button", { name: "Enviar a monitoreo" }).click();
  await expect(page).toHaveURL(/\/mis-viajes\?viaje=301/);
  const cuerpo = cuerpoDelEnvio() as { tramos: Array<Record<string, string>> };
  expect(cuerpo.tramos[0]).toMatchObject({
    salida_patio: `${fecha}T08:40:00-06:00`,
    descarga_programada: `${fecha}T18:00:00-06:00`,
  });
});

test("R58: el aviso del envío fallido queda a la vista y con el foco", async ({
  page,
}, testInfo) => {
  test.skip(
    !["1440", "390"].includes(testInfo.project.name),
    "la posición se mide a 1440×900 y 390×844",
  );
  await instalarPlanificar(page);
  await page.route("**/api/v2/viajes", (route) =>
    route.request().method() === "POST" ? route.abort("failed") : route.fallback(),
  );
  await page.goto("/planificar");
  await llenarFormulario(page);
  const enviar = page.getByRole("button", { name: "Enviar a monitoreo" });
  await enviar.scrollIntoViewIfNeeded();
  // El caso que se reportó: el botón está a la vista y el inicio del formulario no.
  expect(await page.evaluate(() => window.scrollY)).toBeGreaterThan(0);
  await enviar.click();

  const mensaje = page.getByText("No se envió el viaje. Revisa tu conexión y vuelve a intentarlo.");
  await expect(mensaje).toBeVisible();
  for (const [nombre, parte] of [
    ["mensaje", mensaje],
    ["Reintentar", page.getByRole("button", { name: "Reintentar" })],
  ] as const) {
    await aLaVista(parte, nombre);
  }
  expect(
    await mensaje.evaluate((el) => document.activeElement?.contains(el) && document.activeElement),
  ).toBeTruthy();
  expect(await page.evaluate(() => document.activeElement?.tagName)).toBe("DIV");
  await expect(page.getByLabel(/Folio/)).toHaveValue("TN-1");
});

/** Completo en la ventana y sin nada encima: ni el encabezado ni la barra inferior. */
async function aLaVista(parte: Locator, nombre: string) {
  await expect(parte, `${nombre} completo en la ventana`).toBeInViewport({ ratio: 1 });
  const descubierto = await parte.evaluate((el) => {
    const caja = el.getBoundingClientRect();
    const x = caja.x + caja.width / 2;
    return [caja.top + 2, caja.bottom - 2].every((y) => {
      const encima = document.elementFromPoint(x, y);
      return encima !== null && (el.contains(encima) || encima.contains(el));
    });
  });
  expect(descubierto, `${nombre} descubierto`).toBe(true);
}

test("R9 R58: lo que otra persona cambió en el mismo dato se ve antes de guardar encima", async ({
  page,
}, testInfo) => {
  test.skip(
    !["1440", "390"].includes(testInfo.project.name),
    "la posición se mide a 1440×900 y 390×844",
  );
  await instalarPlanificar(page);
  const hoy = hoyEnCdmx();
  const viaje = (version: string, destino: string) => ({
    id: 201,
    folio: "TN-48340",
    cliente_id: 1,
    cliente_nombre: "Transportes Uno",
    con_incidencias: false,
    con_retraso: false,
    created_at: `${hoy}T05:00:00-06:00`,
    updated_at: `${hoy}T05:00:00-06:00`,
    economico: "101",
    es_multi_dia: false,
    operador: "Juan Pérez",
    version,
    estado: "planificado",
    fecha_inicio: hoy,
    fecha_fin: hoy,
    total_tramos: 1,
    tramos_completados: 0,
    unidad_id: 11,
    tramos: [
      {
        id: 1001,
        tramo_numero: 1,
        viaje_id: 201,
        estado: "pendiente",
        dia_captura: hoy,
        con_retraso: false,
        created_at: `${hoy}T05:00:00-06:00`,
        updated_at: `${hoy}T05:00:00-06:00`,
        es_favorito: false,
        es_ruta_frecuente: false,
        incidencias: [],
        veces_usada: 0,
        ruta: "",
        origen: "Patio León",
        lugar_carga: "",
        destino,
        instrucciones: "",
        salida_patio: `${hoy}T08:00:00-06:00`,
        cita_carga: `${hoy}T09:00:00-06:00`,
        salida_carga: `${hoy}T10:00:00-06:00`,
        descarga_programada: `${hoy}T18:00:00-06:00`,
        requiere_regreso_origen: false,
        regreso_origen_programado: null,
      },
    ],
  });
  let guardado = viaje("v7", "Celaya");
  const correcciones: Array<{ version: string | undefined; cuerpo: unknown }> = [];
  await page.route("**/api/v2/viajes/201", (route) => {
    const peticion = route.request();
    if (peticion.method() !== "PATCH")
      return route.fulfill({ status: 200, json: { viaje: guardado } });
    correcciones.push({ version: peticion.headers()["if-match"], cuerpo: peticion.postDataJSON() });
    if (correcciones.length > 1) return route.fulfill({ status: 200, json: { viaje: guardado } });
    guardado = viaje("v8", "San Juan del Río");
    return route.fulfill({
      status: 409,
      json: { error: { code: "conflicto", message: "Alguien cambió estos datos." } },
    });
  });
  await page.goto("/planificar?viaje=201&modo=corregir");
  await page.getByLabel(/Destino/).fill("Toluca");
  const guardar = page.getByRole("button", { name: "Guardar correcciones" });
  await guardar.click();
  await page.getByRole("button", { name: "Volver a cargar" }).click();

  const valorNuevo = page.getByText("Tramo 1: destino «San Juan del Río»");
  await expect(valorNuevo).toBeVisible();
  await aLaVista(valorNuevo, "el valor nuevo");
  await expect
    .poll(() => valorNuevo.evaluate((el) => document.activeElement?.contains(el)))
    .toBe(true);
  await expect(page.getByLabel(/Destino/)).toHaveValue("Toluca");
  expect(
    await page.evaluate(() => document.documentElement.scrollWidth - innerWidth),
  ).toBeLessThanOrEqual(1);
  const axe = await new AxeBuilder({ page }).include("main").analyze();
  expect(axe.violations.map(({ id }) => id)).toEqual([]);
  await page.screenshot({ path: testInfo.outputPath("cambio-en-los-dos-lados.png") });

  await guardar.click();
  await expect(page).toHaveURL(/\/mis-viajes/);
  const cuerpo = { tramos: [{ id: 1001, destino: "Toluca" }] };
  expect(correcciones).toEqual([
    { version: '"v7"', cuerpo },
    { version: '"v8"', cuerpo },
  ]);
});

test("R60: «Cerrar sesión» con cambios sin enviar pregunta y el foco empieza en «Seguir capturando»", async ({
  page,
}, testInfo) => {
  test.skip(
    !["1440", "390"].includes(testInfo.project.name),
    "el menú de la cuenta cambia de lugar entre 1440 y 390 px",
  );
  await instalarPlanificar(page);
  await page.goto("/planificar");
  await page.getByLabel(/Folio/).fill("TN-1");
  const cuenta = page.getByRole("button", { name: "Menú de la cuenta" });
  for (const cerrar of ["Escape", "boton"] as const) {
    await cuenta.click();
    await page.getByRole("menuitem", { name: "Cerrar sesión" }).click();
    const seguir = page.getByRole("button", { name: "Seguir capturando" });
    await expect(seguir).toBeVisible();
    await expect(page.getByRole("menu")).toBeHidden();
    await expect(seguir).toBeFocused();
    if (cerrar === "Escape") await page.keyboard.press("Escape");
    else await seguir.click();
    await expect(page.getByRole("dialog")).toBeHidden();
    await expect(page).toHaveURL(/\/planificar/);
    await expect(page.getByLabel(/Folio/)).toHaveValue("TN-1");
  }
  await cuenta.click();
  await page.getByRole("menuitem", { name: "Cerrar sesión" }).click();
  await page.getByRole("button", { name: "Salir sin enviar" }).click();
  await expect(page).toHaveURL(/\/entrar/);
});

test("R50 R60: si pierde el permiso, «Planificar viaje» pregunta y seguir deja el foco en el formulario", async ({
  page,
}, testInfo) => {
  test.skip(testInfo.project.name !== "1440", "el foco real se prueba a 1440 px");
  await instalarPlanificar(page);
  let rol = "cliente_editor";
  await page.route("**/api/v2/auth/yo", (route) =>
    route.fulfill({
      status: 200,
      json: {
        usuario: {
          nombre: "Ana Pérez",
          correo: "ana@example.com",
          rol,
          clientes: [{ id: 2, nombre: "Logística Bajío" }],
        },
      },
    }),
  );
  await page.route("**/api/v2/viajes", (route) => {
    if (route.request().method() !== "POST") return route.fallback();
    rol = "cliente_lector";
    return route.fulfill({
      status: 403,
      json: { error: { code: "sin_permiso", message: "Tu rol no tiene permiso." } },
    });
  });
  await page.goto("/planificar");
  await llenarFormulario(page);
  await page.getByRole("button", { name: "Enviar a monitoreo" }).click();
  await expect(page.getByText(/Lo que capturaste sigue aquí/)).toBeVisible();

  const riel = page.getByRole("navigation", { name: "Navegación principal" });
  await riel.getByRole("link", { name: "Planificar viaje" }).click();
  await expect(page.getByRole("button", { name: "Seguir capturando" })).toBeFocused();
  await page.keyboard.press("Escape");
  await expect(page.getByRole("dialog")).toBeHidden();
  await expect(page.getByLabel(/Folio/)).toHaveValue("TN-1");
  // El enlace que se eligió ya no existe para el rol nuevo.
  await expect(riel.getByRole("link", { name: "Planificar viaje" })).toHaveCount(0);
  await expect
    .poll(() =>
      page.evaluate(() =>
        document.activeElement === document.body ? "body" : document.activeElement?.textContent,
      ),
    )
    .toContain("Lo que capturaste sigue aquí");
});

test("R60: recargar la página solo pregunta si hay cambios sin enviar", async ({
  page,
}, testInfo) => {
  test.skip(testInfo.project.name !== "1440", "el aviso del navegador se prueba a 1440 px");
  await instalarPlanificar(page);
  const avisos: string[] = [];
  page.on("dialog", (dialogo) => {
    avisos.push(dialogo.type());
    void dialogo.accept();
  });
  await page.goto("/planificar");
  // Sin una acción de la persona, el navegador no muestra el aviso nunca.
  await page.getByLabel(/Folio/).click();
  await page.reload();
  expect(avisos).toEqual([]);

  await page.getByLabel(/Folio/).click();
  await page.getByLabel(/Folio/).fill("TN-1");
  await page.reload();
  expect(avisos).toEqual(["beforeunload"]);
});

test("R53 R63: al quitar un tramo, el foco va al encabezado del anterior", async ({
  page,
}, testInfo) => {
  test.skip(testInfo.project.name !== "1440", "el foco real se prueba a 1440 px");
  await instalarPlanificar(page);
  await page.goto("/planificar");
  await page.getByRole("button", { name: "Agregar tramo" }).click();
  await expect(page.getByRole("heading", { name: "Tramo 2" })).toBeVisible();
  await page
    .getByRole("button", { name: /Quitar/ })
    .last()
    .click();
  await expect(page.getByRole("heading", { name: "Tramo 2" })).toHaveCount(0);
  await expect(page.getByRole("heading", { name: "Tramo 1" })).toBeFocused();
});

test("R52 R53 R63: los campos de una misma línea quedan alineados y con etiqueta visible", async ({
  page,
}, testInfo) => {
  await instalarPlanificar(page);
  await page.goto("/planificar");
  await page.getByText("Requiere regreso a origen").click();
  await expect(page.getByLabel(/Regreso a origen \(hora\)/)).toBeVisible();
  await page.evaluate(() => document.fonts.ready.then(() => true));

  const cajaDe = async (parte: Locator, nombre: string) => {
    const caja = await parte.boundingBox();
    expect(caja, `${nombre} visible`).not.toBeNull();
    return caja!;
  };
  const enDosColumnas = Number(testInfo.project.name) >= 768;
  const parejas = [
    ["Folio", "Fecha de inicio"],
    ...["Salida de patio", "Cita de carga", "Salida de carga", "Descarga", "Regreso a origen"].map(
      (horario) => [`${horario} (fecha)`, `${horario} (hora)`],
    ),
  ] as Array<[string, string]>;
  for (const [izquierda, derecha] of parejas) {
    const campos = [izquierda, derecha].map((etiqueta) => page.getByLabel(etiqueta));
    const [a, b] = [await cajaDe(campos[0]!, izquierda), await cajaDe(campos[1]!, derecha)];
    if (enDosColumnas) {
      expect(Math.abs(a.y - b.y), `${izquierda} y ${derecha}: mismo borde superior`).toBeLessThan(
        1,
      );
      expect(b.x, `${derecha} a la derecha`).toBeGreaterThan(a.x + a.width);
    } else {
      // R63: en celular, cada campo ocupa el ancho completo, uno bajo el otro.
      expect(Math.abs(a.x - b.x), `${izquierda} y ${derecha}: mismo borde izquierdo`).toBeLessThan(
        1,
      );
      expect(Math.abs(a.width - b.width), `${izquierda} y ${derecha}: mismo ancho`).toBeLessThan(1);
      expect(b.y, `${derecha} debajo`).toBeGreaterThan(a.y + a.height);
    }
    for (const [etiqueta, campo] of [
      [izquierda, a],
      [derecha, b],
    ] as const) {
      const texto = await cajaDe(page.locator("label", { hasText: etiqueta }), etiqueta);
      expect(texto.height, `etiqueta «${etiqueta}» visible`).toBeGreaterThan(12);
      expect(texto.y + texto.height, `«${etiqueta}» sobre su campo`).toBeLessThanOrEqual(campo.y);
    }
  }

  // El título del grupo se separa de la primera etiqueta.
  const titulo = await cajaDe(page.getByText("Horarios programados"), "Horarios programados");
  const primera = await cajaDe(
    page.locator("label", { hasText: "Salida de patio (fecha)" }),
    "primera etiqueta",
  );
  expect(primera.y - (titulo.y + titulo.height)).toBeGreaterThanOrEqual(12);

  if (!enDosColumnas) return;
  // Con la barra de desplazamiento clásica la columna se angosta y una etiqueta
  // puede partirse sola; y al enviar vacío, el error sale solo bajo la hora.
  await page.getByRole("button", { name: "Enviar a monitoreo" }).click();
  await expect(page.getByLabel(/Salida de carga \(hora\)/)).toHaveAttribute("aria-invalid", "true");
  for (const barra of [0, 15, 20, 25, 40]) {
    await page.evaluate((px) => {
      document.body.style.paddingRight = `${px}px`;
    }, barra);
    for (const [izquierda, derecha] of parejas.slice(1)) {
      const a = await cajaDe(page.getByLabel(izquierda), izquierda);
      const b = await cajaDe(page.getByLabel(derecha), derecha);
      expect(Math.abs(a.y - b.y), `${izquierda} con ${barra} px menos`).toBeLessThan(1);
    }
  }
});
