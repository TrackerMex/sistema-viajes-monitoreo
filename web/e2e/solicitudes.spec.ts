// migracion-escritura-monitoreo, R39, R40 y R42: Solicitudes de edición en
// los cuatro anchos (1440, 1024, 768, 390): bandeja de administración
// (sin permiso jamás consulta), historial del editor con su diálogo de
// propuesta, teclado con Escape y retorno de foco, controles de al menos
// 44 px, axe AA y sin desbordamiento horizontal. La API es sintética
// (`page.route`), como en el resto de las pruebas de navegador; este
// archivo no ejecuta nada contra un servidor real.
import AxeBuilder from "@axe-core/playwright";
import { expect, test, type Page, type Route } from "@playwright/test";

import type { components } from "../src/lib/api/tipos";
import { instalarApiSintetica } from "./api-sintetica";

type Rol = components["schemas"]["RolEfectivo"];
type Solicitud = components["schemas"]["SolicitudEdicion"];
type Despacho = components["schemas"]["Despacho"];

test.use({ timezoneId: "UTC" });

const VERSION_A = "a".repeat(64);
const VERSION_B = "b".repeat(64);
const VERSION_C = "c".repeat(64);
const VERSION_D = "d".repeat(64);

const MOTIVO_LARGO =
  "Transportes y Logística del Bajío Norte, Sociedad Anónima de Capital Variable, solicita mover " +
  "la cita de carga porque la planta cambió el turno de recepción y el andén dos quedó ocupado " +
  "durante toda la mañana del día programado";

function solicitudAdmin(parcial: Partial<Solicitud> & Pick<Solicitud, "id" | "estado">): Solicitud {
  return {
    folio: "LB-31077",
    tramo_numero: 1,
    cliente: "Logística Bajío",
    cliente_id: 2,
    unidad: "LB-207",
    motivo: "La planta movió la cita de carga",
    campos_solicitados: { cita_carga: "2026-12-15T07:30:00-06:00" },
    valores_actuales: { cita_carga: "2026-12-15T07:00:00-06:00" },
    valores_aplicados: null,
    valores_vigentes: { cita_carga: "2026-12-15T07:15:00-06:00" },
    comentario_admin: null,
    solicitado_por: "Editor Bajío",
    revisado_por: null,
    despacho_id: 55,
    tiene_conflicto: false,
    version: VERSION_A,
    created_at: "2026-12-15T08:00:00-06:00",
    reviewed_at: null,
    applied_at: null,
    ...parcial,
  } as Solicitud;
}

const BANDEJA: Solicitud[] = [
  solicitudAdmin({ id: 1, estado: "pendiente" }),
  solicitudAdmin({
    id: 2,
    estado: "en_revision",
    folio: "TN-48291",
    tramo_numero: 2,
    cliente: "Transportes del Norte",
    cliente_id: 1,
    unidad: "TN-101",
    motivo: MOTIVO_LARGO,
    campos_solicitados: { destino: "Bodega Celaya Norte" },
    valores_actuales: { destino: "Bodega Celaya" },
    valores_vigentes: null,
    version: VERSION_B,
    created_at: "2026-12-15T09:00:00-06:00",
  } as Partial<Solicitud> & Pick<Solicitud, "id" | "estado">),
  solicitudAdmin({
    id: 3,
    estado: "aplicada",
    applied_at: "2026-12-15T10:00:00-06:00",
    reviewed_at: "2026-12-15T09:30:00-06:00",
    comentario_admin: "Aplicada tras validar con planta.",
    version: VERSION_C,
  } as Partial<Solicitud> & Pick<Solicitud, "id" | "estado">),
];

const PROPIAS: Solicitud[] = [
  {
    id: 1,
    estado: "pendiente",
    folio: "LB-31077",
    tramo_numero: 1,
    cliente: "Logística Bajío",
    unidad: "LB-207",
    motivo: "La planta movió la cita de carga",
    campos_solicitados: { cita_carga: "2026-12-15T07:30:00-06:00" },
    valores_actuales: { cita_carga: "2026-12-15T07:00:00-06:00" },
    valores_aplicados: null,
    comentario_admin: null,
    created_at: "2026-12-15T08:00:00-06:00",
    reviewed_at: null,
    applied_at: null,
  },
  {
    id: 3,
    estado: "aplicada",
    folio: "LB-31077",
    tramo_numero: 1,
    cliente: "Logística Bajío",
    unidad: "LB-207",
    motivo: "Corregir la descarga programada",
    campos_solicitados: { descarga_programada: "2026-12-15T18:30:00-06:00" },
    valores_actuales: { descarga_programada: "2026-12-15T18:00:00-06:00" },
    valores_aplicados: { descarga_programada: "2026-12-15T18:30:00-06:00" },
    comentario_admin: "Aplicada tras validar con planta.",
    created_at: "2026-12-14T08:00:00-06:00",
    reviewed_at: "2026-12-15T09:30:00-06:00",
    applied_at: "2026-12-15T10:00:00-06:00",
  },
];

const DESPACHOS: Despacho[] = [
  {
    id: 55,
    cliente_id: 2,
    cliente_nombre: "Logística Bajío",
    unidad_id: 14,
    economico: "LB-207",
    folio: "LB-31077",
    tramo_numero: 1,
    fecha_programada: "2026-12-15",
    lectores: [],
    destino: "Patio Querétaro",
    version: VERSION_D,
    puede_solicitar_edicion: true,
    motivo_no_disponible: null,
    campos_solicitables: ["destino", "instrucciones"],
  } as Despacho,
  {
    id: 56,
    cliente_id: 2,
    cliente_nombre: "Logística Bajío",
    unidad_id: 15,
    economico: "LB-208",
    folio: "LB-31088",
    tramo_numero: 1,
    fecha_programada: "2026-12-14",
    lectores: [],
    destino: "Patio Irapuato",
    version: VERSION_B,
    puede_solicitar_edicion: false,
    motivo_no_disponible: "El plazo de captura de este despacho ya pasó.",
    campos_solicitables: [],
  } as Despacho,
];

interface EscrituraCapturada {
  metodo: string;
  ruta: string;
  headers: Record<string, string>;
  cuerpo: unknown;
}

async function responder(route: Route, estado: number, cuerpo: unknown): Promise<void> {
  await route.fulfill({
    status: estado,
    contentType: "application/json",
    body: JSON.stringify(cuerpo),
  });
}

async function instalarSolicitudes(
  page: Page,
  rol: Rol,
  capturas: { bandeja: string[]; escrituras: EscrituraCapturada[] },
): Promise<void> {
  await instalarApiSintetica(page, { rol });
  // La sintética declara solo lectura; aquí la escritura está encendida.
  await page.route("**/api/v2/fase**", async (route) => {
    await responder(route, 200, {
      escritura_nativa: true,
      solo_lectura: false,
      ultimo_refresco: new Date().toISOString(),
      atrasado: false,
    });
  });
  await page.route("**/api/v2/solicitudes-edicion**", async (route) => {
    const req = route.request();
    const url = new URL(req.url());
    const ruta = url.pathname;
    const q = url.searchParams;
    if (req.method() === "GET" && ruta === "/api/v2/solicitudes-edicion") {
      capturas.bandeja.push(req.url());
      const grupo = q.get("grupo") ?? "pendientes";
      const estado = q.get("estado");
      const cliente = q.get("cliente");
      const pagina = Number(q.get("pagina") ?? 1);
      const limite = Number(q.get("limite") ?? 50);
      const porCliente = cliente
        ? BANDEJA.filter((s) => s.cliente_id === Number(cliente))
        : BANDEJA;
      const resumen = {
        por_atender: porCliente.filter(
          (s) => s.estado === "pendiente" || s.estado === "en_revision",
        ).length,
        atendidas: porCliente.filter((s) => s.estado !== "pendiente" && s.estado !== "en_revision")
          .length,
      };
      let filas =
        grupo === "pendientes"
          ? porCliente.filter((s) => s.estado === "pendiente" || s.estado === "en_revision")
          : porCliente.filter((s) => s.estado !== "pendiente" && s.estado !== "en_revision");
      if (estado) filas = filas.filter((s) => s.estado === estado);
      const inicio = (pagina - 1) * limite;
      await responder(route, 200, {
        solicitudes: filas.slice(inicio, inicio + limite),
        pagina,
        limite,
        total: filas.length,
        resumen,
      });
      return;
    }
    const escritura = /^\/(?:api\/v2\/solicitudes-edicion\/\d+\/(?:estado|aplicaciones))$/.test(
      ruta,
    );
    if (escritura && (req.method() === "PUT" || req.method() === "POST")) {
      capturas.escrituras.push({
        metodo: req.method(),
        ruta,
        headers: req.headers(),
        cuerpo: req.postDataJSON(),
      });
      await responder(route, 200, { id: 1, estado: "aplicada", version: VERSION_A, efectos: [] });
      return;
    }
    await responder(route, 404, {
      error: { code: "no_encontrado", message: "No existe esa ruta." },
    });
  });
  await page.route("**/api/v2/solicitudes-edicion/propias**", async (route) => {
    await responder(route, 200, {
      solicitudes: PROPIAS,
      pagina: 1,
      limite: 50,
      total: PROPIAS.length,
    });
  });
  await page.route("**/api/v2/despachos**", async (route) => {
    const req = route.request();
    const url = new URL(req.url());
    if (req.method() === "GET" && url.pathname === "/api/v2/despachos") {
      await responder(route, 200, {
        despachos: DESPACHOS,
        pagina: 1,
        limite: 50,
        total: DESPACHOS.length,
      });
      return;
    }
    if (
      req.method() === "POST" &&
      /^\/api\/v2\/despachos\/\d+\/solicitudes-edicion$/.test(url.pathname)
    ) {
      capturas.escrituras.push({
        metodo: req.method(),
        ruta: url.pathname,
        headers: req.headers(),
        cuerpo: req.postDataJSON(),
      });
      await responder(route, 201, { id: 99, estado: "pendiente", version: VERSION_C, efectos: [] });
      return;
    }
    await responder(route, 404, {
      error: { code: "no_encontrado", message: "No existe esa ruta." },
    });
  });
}

async function axeSinViolaciones(page: Page): Promise<void> {
  await page.evaluate(() => document.fonts.ready.then(() => true));
  const axe = await new AxeBuilder({ page })
    .withRules([
      "color-contrast",
      "aria-allowed-attr",
      "aria-required-parent",
      "aria-required-children",
      "label",
      "button-name",
    ])
    .analyze();
  expect(axe.violations).toEqual([]);
}

async function sinDesbordeHorizontal(page: Page): Promise<void> {
  expect(
    await page.evaluate(() => document.documentElement.scrollWidth - innerWidth),
  ).toBeLessThanOrEqual(1);
}

async function controlesGrandes(page: Page): Promise<void> {
  await page.getByRole("link", { name: "Ir al contenido" }).focus();
  const controles = page.getByRole("button").or(page.getByRole("link"));
  const pequenos = await controles.evaluateAll((nodos) =>
    nodos.flatMap((nodo) => {
      const { width, height } = nodo.getBoundingClientRect();
      return width < 44 || height < 44
        ? [{ nombre: nodo.getAttribute("aria-label") ?? nodo.textContent, width, height }]
        : [];
    }),
  );
  expect(pequenos).toEqual([]);
}

test("R26 R33 R39 R40 R42: bandeja de admin con filtros, diálogo por teclado, axe y sin desborde", async ({
  page,
}, testInfo) => {
  const capturas = { bandeja: [] as string[], escrituras: [] as EscrituraCapturada[] };
  await instalarSolicitudes(page, "admin", capturas);

  await page.goto("/solicitudes-edicion");

  await expect(page.getByRole("heading", { name: "Solicitudes de edición" })).toBeVisible();
  await expect(page.getByText(/2 por atender/)).toBeVisible();
  await expect(page.getByText(/1 atendidas/)).toBeVisible();

  // Comparación solicitado/original/vigente y falta señalada sin sustituirla.
  await expect(page.getByText("LB-31077").first()).toBeVisible();
  await expect(page.getByText(/07:30/)).toBeVisible();
  await expect(page.getByText("Sin valor vigente")).toBeVisible();
  await expect(page.getByText(MOTIVO_LARGO.slice(0, 60), { exact: false }).first()).toBeVisible();

  // Filtro por estado compatible con el grupo, reflejado en la URL y la petición.
  await page.getByRole("button", { name: "En revisión" }).click();
  await expect(page).toHaveURL(/estado=en_revision/);
  expect(capturas.bandeja.at(-1)).toContain("estado=en_revision");
  await page.getByRole("button", { name: "Todos" }).click();
  await expect(page).toHaveURL(/solicitudes-edicion(?!.*estado=)/);
  await expect(page.getByText("Sin valor vigente")).toBeVisible();

  // Diálogo por teclado: Escape cierra y el foco vuelve al disparador.
  const revisar = page.getByRole("button", { name: "Revisar" }).first();
  await revisar.click();
  const dialogo = page.getByRole("dialog");
  await expect(dialogo).toBeVisible();
  await expect(dialogo.getByText(/pasará a «En revisión»/)).toBeVisible();
  await page.keyboard.press("Escape");
  await expect(dialogo).toBeHidden();
  await expect(revisar).toBeFocused();

  await sinDesbordeHorizontal(page);
  await axeSinViolaciones(page);
  await page.screenshot({
    path: testInfo.outputDir + "/solicitudes-bandeja-" + testInfo.project.name + ".png",
    fullPage: testInfo.project.name !== "390",
  });
  await controlesGrandes(page);
});

test("R27 R33: rechazar desde la bandeja envía motivo con cabeceras de concurrencia", async ({
  page,
}) => {
  const capturas = { bandeja: [] as string[], escrituras: [] as EscrituraCapturada[] };
  await instalarSolicitudes(page, "admin", capturas);

  await page.goto("/solicitudes-edicion");
  await page.getByRole("button", { name: "Rechazar" }).first().click();
  const dialogo = page.getByRole("dialog");
  await expect(dialogo).toBeVisible();
  await dialogo.getByLabel(/Comentario/).fill("El horario propuesto queda fuera de ventana.");
  await dialogo.getByRole("button", { name: "Confirmar rechazo" }).click();

  await expect(dialogo).toBeHidden();
  expect(capturas.escrituras).toHaveLength(1);
  const escritura = capturas.escrituras[0]!;
  expect(escritura.metodo).toBe("PUT");
  expect(escritura.ruta).toBe("/api/v2/solicitudes-edicion/1/estado");
  expect(escritura.cuerpo).toEqual({
    estado: "rechazada",
    comentario: "El horario propuesto queda fuera de ventana.",
  });
  expect(escritura.headers["if-match"]).toBe('"' + VERSION_A + '"');
  expect(escritura.headers["idempotency-key"]).toMatch(/^[a-f0-9-]{36}$/i);
});

test("R39: sin rol admin no hay permiso y jamás se consulta la bandeja", async ({ page }) => {
  const capturas = { bandeja: [] as string[], escrituras: [] as EscrituraCapturada[] };
  await instalarSolicitudes(page, "monitorista", capturas);

  await page.goto("/solicitudes-edicion");

  await expect(page.getByText("No tienes permiso para esta acción.")).toBeVisible();
  await expect(page.getByRole("link", { name: "Volver a Inicio" })).toBeVisible();
  expect(capturas.bandeja).toEqual([]);
  await sinDesbordeHorizontal(page);
  await axeSinViolaciones(page);
});

test("R25 R33 R40 R42: el editor propone un cambio desde Mis solicitudes y el diálogo es operable por teclado", async ({
  page,
}, testInfo) => {
  const capturas = { bandeja: [] as string[], escrituras: [] as EscrituraCapturada[] };
  await instalarSolicitudes(page, "cliente_editor", capturas);

  await page.goto("/mis-solicitudes");

  await expect(page.getByRole("heading", { name: "Mis solicitudes", level: 1 })).toBeVisible();
  await expect(page.getByRole("region", { name: "Solicitar un cambio" })).toBeVisible();
  // Historial propio visible, sin campos de administración.
  await expect(page.getByText("La planta movió la cita de carga")).toBeVisible();

  await page.getByLabel("Despacho", { exact: true }).selectOption("55");
  await page.getByRole("button", { name: "Proponer cambio" }).click();

  const dialogo = page.getByRole("dialog");
  await expect(dialogo).toBeVisible();
  await expect(dialogo).toContainText("LB-31077");
  await dialogo.getByLabel(/Motivo/).fill("La planta cambió el turno de recepción");
  await dialogo.getByLabel("Destino", { exact: true }).fill("Patio Querétaro Norte");

  // Escape cierra sin enviar y el foco vuelve a «Proponer cambio».
  await page.keyboard.press("Escape");
  await expect(dialogo).toBeHidden();
  await expect(page.getByRole("button", { name: "Proponer cambio" })).toBeFocused();
  expect(capturas.escrituras).toEqual([]);

  // Reabrir y enviar de verdad.
  await page.getByRole("button", { name: "Proponer cambio" }).click();
  await dialogo.getByLabel(/Motivo/).fill("La planta cambió el turno de recepción");
  await dialogo.getByLabel("Destino", { exact: true }).fill("Patio Querétaro Norte");
  await dialogo.getByRole("button", { name: "Enviar solicitud" }).click();
  await expect(dialogo).toBeHidden();

  expect(capturas.escrituras).toHaveLength(1);
  const escritura = capturas.escrituras[0]!;
  expect(escritura.metodo).toBe("POST");
  expect(escritura.ruta).toBe("/api/v2/despachos/55/solicitudes-edicion");
  expect(escritura.cuerpo).toEqual({
    motivo: "La planta cambió el turno de recepción",
    cambios: { destino: "Patio Querétaro Norte" },
  });
  expect(escritura.headers["if-match"]).toBe('"' + VERSION_D + '"');
  expect(escritura.headers["idempotency-key"]).toMatch(/^[a-f0-9-]{36}$/i);

  await sinDesbordeHorizontal(page);
  await axeSinViolaciones(page);
  await page.screenshot({
    path: testInfo.outputDir + "/mis-solicitudes-" + testInfo.project.name + ".png",
    fullPage: testInfo.project.name !== "390",
  });
  await controlesGrandes(page);
});

test("R33: el lector consulta su historial sin proponer cambios", async ({ page }) => {
  const capturas = { bandeja: [] as string[], escrituras: [] as EscrituraCapturada[] };
  await instalarSolicitudes(page, "cliente_lector", capturas);

  await page.goto("/mis-solicitudes");

  await expect(page.getByRole("heading", { name: "Mis solicitudes", level: 1 })).toBeVisible();
  await expect(page.getByText("La planta movió la cita de carga")).toBeVisible();
  await expect(page.getByRole("button", { name: "Proponer cambio" })).toHaveCount(0);
  await expect(page.getByLabel("Despacho")).toHaveCount(0);
  await sinDesbordeHorizontal(page);
  await axeSinViolaciones(page);
});

test("R26 R33: el historial permite recuperar la solicitud 51 sin mover la lista de despachos", async ({
  page,
}) => {
  await instalarSolicitudes(page, "cliente_editor", { bandeja: [], escrituras: [] });
  await page.route("**/api/v2/solicitudes-edicion/propias**", async (route) => {
    const pagina = Number(new URL(route.request().url()).searchParams.get("pagina"));
    await responder(route, 200, {
      pagina,
      limite: 50,
      total: 51,
      solicitudes: [
        {
          ...PROPIAS[0],
          motivo: pagina === 2 ? "Solicitud más antigua" : "Solicitud más reciente",
        },
      ],
    });
  });
  await page.goto("/mis-solicitudes");
  await expect(page.getByText("Solicitud más reciente")).toBeVisible();
  const nav = page.getByRole("navigation", { name: "Historial de solicitudes" });
  await nav.getByRole("button", { name: "Siguiente" }).click({ timeout: 3500 });
  await expect(page.getByText("Solicitud más antigua")).toBeVisible();
  await expect(page.getByLabel("Despacho", { exact: true })).toBeVisible();
  await expect(nav.getByRole("button", { name: "Siguiente" })).toBeDisabled();
  await nav.getByRole("button", { name: "Anterior" }).click();
  await expect(page.getByText("Solicitud más reciente")).toBeVisible();
});
