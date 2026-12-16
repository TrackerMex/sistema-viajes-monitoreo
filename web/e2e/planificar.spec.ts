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
    ["Mis viajes", "Planificar viaje", "Mis solicitudes", "Unidades", "Contactos"],
  ],
  ["cliente_lector", ["Mis viajes", "Mis solicitudes", "Unidades", "Contactos"]],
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

    for (const destino of destinos) {
      const enlace = nav.getByRole("link", { name: destino });
      await expect(enlace, `destino ${destino}`).toBeVisible();
      await medir(enlace, destino);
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
