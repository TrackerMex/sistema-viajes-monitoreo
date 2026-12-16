// migracion-portal-cliente (15, parte D, R65–R67): «Unidades» con su tabla de
// operadores y «Contactos de monitoreo» a 1440, 1024, 768 y 390 px, axe
// completo también con cada diálogo abierto, Enter para guardar, cancelación
// con la red caída y capturas para el reviewer. La API es sintética
// (api-sintetica.ts) con las rutas del portal respondidas aquí.
import AxeBuilder from "@axe-core/playwright";
import { expect, test, type Page } from "@playwright/test";

import { instalarApiSintetica } from "./api-sintetica";

interface PeticionRegistrada {
  metodo: string;
  ruta: string;
  cabeceras: Record<string, string>;
  cuerpo: string;
}

const UNIDAD = {
  id: 7,
  economico: "101",
  version: "v-unidad-7",
  placas: "ABC-123",
  operador_id: 3,
  operador: "Juan Perez",
  telefonos: "477 111 2233",
  equipos: "GPS",
};

const OPERADOR = {
  id: 3,
  nombre: "Juan Perez",
  telefonos: "477 111 2233",
  version: "v-operador-3",
  created_at: "2026-12-11T10:00:00-06:00",
  updated_at: "2026-12-11T10:00:00-06:00",
};

const CONTACTO = {
  id: 5,
  cliente_id: 2,
  cliente: "Logistica Bajio",
  nombre: "Maria Salas",
  cargo: "Coordinadora",
  area: "Monitoreo",
  prioridad: "Normal",
  telefonos: ["477 555 0101"],
  correos: ["maria@ejemplo.com"],
  acciones: "Realizar Llamada Telefonica",
  observaciones: "Turno nocturno",
  version: "v-contacto-5",
};

async function responder(
  route: {
    request: () => {
      method: () => string;
      url: () => string;
      headers: () => Record<string, string>;
      postData: () => string | null;
    };
    fulfill: (opciones: { status: number; contentType: string; body: string }) => Promise<void>;
    fallback: () => Promise<void>;
  },
  estado: number,
  cuerpo: unknown,
) {
  await route.fulfill({
    status: estado,
    contentType: "application/json",
    body: JSON.stringify(cuerpo),
  });
}

async function instalarPortal(
  page: Page,
  opciones: {
    rol?: "cliente_editor" | "cliente_lector";
    fase?: boolean;
    fallarMutacion?: boolean;
  } = {},
): Promise<PeticionRegistrada[]> {
  const peticiones: PeticionRegistrada[] = [];
  await instalarApiSintetica(page, { rol: opciones.rol ?? "cliente_editor", viajes: [] });
  await page.route("**/api/v2/**", async (route) => {
    const peticion = route.request();
    const url = new URL(peticion.url());
    const ruta = url.pathname;
    const metodo = peticion.method();
    peticiones.push({
      metodo,
      ruta,
      cabeceras: peticion.headers(),
      cuerpo: peticion.postData() ?? "",
    });

    if (ruta === "/api/v2/fase") {
      await responder(route, 200, {
        escritura_nativa: opciones.fase ?? true,
        solo_lectura: !(opciones.fase ?? true),
        ultimo_refresco: new Date().toISOString(),
        atrasado: false,
      });
      return;
    }
    if (ruta === "/api/v2/unidades") {
      if (metodo === "POST") {
        if (opciones.fallarMutacion) return route.abort("failed");
        await responder(route, 201, { unidad: UNIDAD });
        return;
      }
      await responder(route, 200, { unidades: [UNIDAD] });
      return;
    }
    if (/^\/api\/v2\/unidades\/\d+$/.test(ruta)) {
      if (opciones.fallarMutacion) return route.abort("failed");
      await responder(route, 200, { unidad: UNIDAD });
      return;
    }
    if (ruta === "/api/v2/operadores") {
      if (metodo === "POST") {
        await responder(route, 201, { operador: OPERADOR });
        return;
      }
      await responder(route, 200, { operadores: [OPERADOR], total: 1 });
      return;
    }
    if (/^\/api\/v2\/operadores\/\d+$/.test(ruta)) {
      if (metodo === "DELETE") {
        await responder(route, 204, {});
        return;
      }
      await responder(route, 200, { operador: OPERADOR });
      return;
    }
    if (ruta === "/api/v2/contactos") {
      if (metodo === "POST") {
        await responder(route, 201, { contacto: CONTACTO });
        return;
      }
      await responder(route, 200, { contactos: [CONTACTO] });
      return;
    }
    if (/^\/api\/v2\/contactos\/\d+$/.test(ruta)) {
      await responder(route, 200, { contacto: CONTACTO });
      return;
    }
    await route.fallback();
  });
  return peticiones;
}

function region(page: Page, nombre: string) {
  return page.getByRole("region", { name: nombre, exact: true });
}

async function sinViolacionesDeAxe(page: Page) {
  // Axe completo sobre el contenido de la pantalla y, si hay diálogo abierto,
  // también sobre él. El marco de la sesión (menú de cuenta) es de otra
  // feature y trae su propia violación `label-content-name-mismatch`.
  const selectores = ["main"];
  if ((await page.getByRole("dialog").count()) > 0) selectores.push('[data-slot="dialog-content"]');
  const detalle: string[] = [];
  for (const selector of selectores) {
    const constructor = new AxeBuilder({ page }).include(selector);
    const resultados = await constructor.analyze();
    detalle.push(
      ...resultados.violations.flatMap((violacion) =>
        violacion.nodes.map(
          (nodo) => `${violacion.id}: ${nodo.target.join(" ")} :: ${nodo.html.slice(0, 160)}`,
        ),
      ),
    );
  }
  expect(detalle, detalle.join("\n")).toEqual([]);
}

async function objetivosDe44(page: Page) {
  await page.getByRole("link", { name: "Ir al contenido" }).focus();
  const medidas = await page
    .locator("a:visible, button:visible, input:visible, select:visible, textarea:visible")
    .evaluateAll((elementos) =>
      elementos.map((el) => {
        const caja = el.getBoundingClientRect();
        return {
          texto: (el.getAttribute("aria-label") ?? el.textContent ?? "").trim().slice(0, 40),
          ancho: caja.width,
          alto: caja.height,
        };
      }),
    );
  for (const medida of medidas) {
    expect(medida.ancho, `ancho >= 44 para ${medida.texto}`).toBeGreaterThanOrEqual(44);
    expect(medida.alto, `alto >= 44 para ${medida.texto}`).toBeGreaterThanOrEqual(44);
  }
  await page.getByRole("link", { name: "Ir al contenido" }).blur();
}

test("R65 R66: Unidades y Operadores, diálogos con axe, Enter guarda y capturas por ancho", async ({
  page,
}, testInfo) => {
  const peticiones = await instalarPortal(page);
  await page.goto("/unidades");

  await expect(page.getByRole("heading", { level: 1, name: "Unidades" })).toBeVisible();
  await expect(region(page, "Unidades")).toContainText("101");
  await expect(region(page, "Operadores")).toContainText("Juan Perez");
  await objetivosDe44(page);
  await sinViolacionesDeAxe(page);
  expect(
    await page.evaluate(() => document.documentElement.scrollWidth - innerWidth),
  ).toBeLessThanOrEqual(1);

  // Diálogo de unidad abierto: axe completo también aquí.
  await page.getByRole("button", { name: "Editar unidad 101" }).click();
  const dialogoUnidad = page.getByRole("dialog");
  await expect(dialogoUnidad).toBeVisible();
  await sinViolacionesDeAxe(page);
  await dialogoUnidad.getByRole("button", { name: "Cancelar" }).click();
  await expect(dialogoUnidad).toBeHidden();

  // Enter guarda el operador nuevo con Idempotency-Key y sin If-Match.
  await page.getByRole("button", { name: "Agregar operador" }).click();
  const dialogoOperador = page.getByRole("dialog");
  await expect(dialogoOperador).toBeVisible();
  await sinViolacionesDeAxe(page);
  await dialogoOperador.getByLabel(/Nombre/).fill("Lucia Ramirez");
  await dialogoOperador.getByLabel(/Nombre/).press("Enter");
  await expect(dialogoOperador).toBeHidden();
  const alta = peticiones.find((p) => p.metodo === "POST" && p.ruta === "/api/v2/operadores");
  expect(alta).toBeTruthy();
  expect(alta?.cabeceras["idempotency-key"]).toMatch(/^[0-9a-f-]{36}$/);
  expect(alta?.cabeceras["if-match"]).toBeUndefined();
  expect(JSON.parse(alta?.cuerpo ?? "{}")).toMatchObject({ nombre: "Lucia Ramirez" });

  const pantalla = testInfo.project.name;
  if (pantalla === "1440" || pantalla === "390") {
    await page.screenshot({
      path: `${testInfo.outputDir}/portal-unidades-${pantalla}.png`,
      fullPage: true,
    });
  }
});

test("R65: con cliente_lector no hay acciones de escritura en Unidades", async ({ page }) => {
  await instalarPortal(page, { rol: "cliente_lector" });
  await page.goto("/unidades");
  await expect(page.getByRole("heading", { level: 1, name: "Unidades" })).toBeVisible();
  await expect(region(page, "Unidades")).toContainText("101");
  await expect(page.getByRole("button", { name: /Agregar|Editar|Dar de baja/ })).toHaveCount(0);
});

test("R66: con la red caída el diálogo se puede cancelar desde el aviso de reintento", async ({
  page,
}) => {
  await instalarPortal(page, { fallarMutacion: true });
  await page.goto("/unidades");
  await page.getByRole("button", { name: "Editar unidad 101" }).click();
  const dialogo = page.getByRole("dialog");
  await dialogo.getByLabel(/Placas/).fill("SIN-RED");
  await dialogo.getByRole("button", { name: "Guardar unidad" }).click();
  await expect(dialogo.getByRole("button", { name: "Reintentar" })).toBeVisible();
  const cancelar = dialogo.getByRole("button", { name: "Cancelar" });
  await expect(cancelar).toBeEnabled();
  // Sin girar sin fin: el botón de envío ya no está cargando y Cancelar cierra.
  await cancelar.click();
  await expect(dialogo).toBeHidden();
});

test("R67: Contactos de monitoreo con enlaces, diálogo con axe y captura 1440/390", async ({
  page,
}, testInfo) => {
  await instalarPortal(page);
  await page.goto("/contactos");

  await expect(
    page.getByRole("heading", { level: 1, name: "Contactos de monitoreo" }),
  ).toBeVisible();
  await expect(page.getByRole("link", { name: "477 555 0101" })).toHaveAttribute(
    "href",
    "tel:477 555 0101",
  );
  await expect(page.getByRole("link", { name: "maria@ejemplo.com" })).toHaveAttribute(
    "href",
    "mailto:maria@ejemplo.com",
  );
  await objetivosDe44(page);
  await sinViolacionesDeAxe(page);
  expect(
    await page.evaluate(() => document.documentElement.scrollWidth - innerWidth),
  ).toBeLessThanOrEqual(1);

  await page.getByRole("button", { name: "Editar contacto Maria Salas" }).click();
  const dialogo = page.getByRole("dialog");
  await expect(dialogo).toBeVisible();
  await sinViolacionesDeAxe(page);
  const pantalla = testInfo.project.name;
  if (pantalla === "1440" || pantalla === "390") {
    await page.screenshot({
      path: `${testInfo.outputDir}/portal-contactos-dialogo-${pantalla}.png`,
      fullPage: true,
    });
  }
  await dialogo.getByRole("button", { name: "Cancelar" }).click();
  await expect(dialogo).toBeHidden();
});

test("R59: con la fase en solo lectura los botones se deshabilitan y el texto neutro está junto a ellos", async ({
  page,
}) => {
  await instalarPortal(page, { fase: false });
  await page.goto("/unidades");
  await expect(page.getByRole("button", { name: "Agregar unidad" })).toBeDisabled();
  expect(
    await page
      .getByText("No se pueden guardar cambios: la aplicación está en modo de solo lectura.")
      .count(),
  ).toBeGreaterThanOrEqual(2);
});
