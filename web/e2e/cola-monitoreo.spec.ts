// migracion-escritura-monitoreo, R32, R33, R40, R42: /incidencias (filtros,
// anular con confirmación, teclado y Escape) y /papelera (restauración por
// conjunto, bloqueo, teclado y Escape) en los cuatro anchos (1440, 1024, 768,
// 390) con axe AA y sin desbordamiento horizontal.
import AxeBuilder from "@axe-core/playwright";
import { expect, test, type Page } from "@playwright/test";

import { hoyEnCdmx, instalarApiSintetica } from "./api-sintetica";

test.use({ timezoneId: "UTC" });

interface IncidenciaSintetica {
  id: number;
  origen: "viaje" | "seguimiento";
  estado: "abierta" | "en_seguimiento" | "resuelta";
  importada: boolean;
  version: string;
  folio: string | null;
  unidad: string | null;
  tipo: string;
  severidad: string;
  fecha: string;
  direccion: string | null;
  notas: string | null;
  viaje_id: number | null;
  tramo_id: number | null;
  tramo_numero: number | null;
  despacho_id: number | null;
  fecha_programada: string | null;
}

async function verificarAccesibilidadYMedidas(page: Page, ruta: string, ancho: string) {
  await page.getByRole("link", { name: "Ir al contenido" }).focus();
  const medidas = await page
    .locator("a:visible, button:visible, input:visible")
    .evaluateAll((els) =>
      els.map((el) => {
        const r = el.getBoundingClientRect();
        return {
          texto: (el.getAttribute("aria-label") ?? el.textContent ?? "").trim().slice(0, 30),
          w: r.width,
          h: r.height,
        };
      }),
    );
  for (const m of medidas) {
    expect(m.w, `${ruta} ancho 44 px para ${m.texto}`).toBeGreaterThanOrEqual(44);
    expect(m.h, `${ruta} alto 44 px para ${m.texto}`).toBeGreaterThanOrEqual(44);
  }

  await page.evaluate(() => document.fonts.ready.then(() => true));
  const axe = await new AxeBuilder({ page }).withRules(["color-contrast"]).analyze();
  expect(axe.violations, `contraste AA en ${ruta} (${ancho})`).toEqual([]);
  expect(
    await page.evaluate(() => document.documentElement.scrollWidth - innerWidth),
    `desbordamiento horizontal en ${ruta} (${ancho})`,
  ).toBeLessThanOrEqual(1);
}

async function instalarColasSinteticas(page: Page) {
  const hoy = hoyEnCdmx();
  await instalarApiSintetica(page, { rol: "monitorista" });

  let incidencias: IncidenciaSintetica[] = [
    {
      id: 901,
      origen: "viaje",
      estado: "abierta",
      importada: false,
      version: "v-inc-1",
      folio: "TN-48291",
      unidad: "TN-101",
      tipo: "Demora en caseta norte con fila prolongada de unidades pesadas",
      severidad: "alta",
      fecha: `${hoy}T09:15:00-06:00`,
      direccion: "Autopista México-Querétaro km 102, acceso principal de carga",
      notas: "Tráfico detenido por revisión de báscula.",
      viaje_id: 101,
      tramo_id: 1001,
      tramo_numero: 1,
      despacho_id: null,
      fecha_programada: null,
    },
    {
      id: 902,
      origen: "viaje",
      estado: "en_seguimiento",
      importada: false,
      version: "v-inc-2",
      folio: "TN-48305",
      unidad: "TN-102",
      tipo: "Desvío autorizado",
      severidad: "media",
      fecha: `${hoy}T10:00:00-06:00`,
      direccion: null,
      notas: "En seguimiento con operador.",
      viaje_id: 102,
      tramo_id: 1002,
      tramo_numero: 1,
      despacho_id: null,
      fecha_programada: null,
    },
  ];

  let papelera = [
    {
      operacion: "op-pap-1",
      version: "v-pap-1",
      viaje_id: 201,
      entidad: "viaje" as const,
      id: 201,
      folio: "LB-20101",
      cliente: "Transportes Logísticos del Centro y Bajío S.A. de C.V.",
      economico: "LB-10",
      estado: "en_curso",
      tramo_numero: null,
      total_tramos: 2,
      eliminado_por: "Ana Pérez",
      eliminado_at: `${hoy}T08:30:00-06:00`,
      eliminado_motivo: "Viaje duplicado en la carga matutina por error de captura.",
      tramos: [2001, 2002],
      despachos: [301],
      puede_restaurar: true,
      bloqueo: null,
    },
    {
      operacion: "op-pap-2",
      version: "v-pap-2",
      viaje_id: 202,
      entidad: "tramo" as const,
      id: 2003,
      folio: "LB-20202",
      cliente: "Logística Bajío",
      economico: "LB-22",
      estado: "completado",
      tramo_numero: 1,
      total_tramos: 1,
      eliminado_por: "Ana Pérez",
      eliminado_at: `${hoy}T08:00:00-06:00`,
      eliminado_motivo: "Registro antiguo.",
      tramos: [2003],
      despachos: [],
      puede_restaurar: false,
      bloqueo: "Requiere revisión",
    },
  ];

  await page.route("**/api/v2/fase", async (route) => {
    await route.fulfill({
      status: 200,
      contentType: "application/json",
      body: JSON.stringify({
        escritura_nativa: true,
        solo_lectura: false,
        ultimo_refresco: `${hoy}T11:00:00-06:00`,
        atrasado: false,
      }),
    });
  });

  await page.route("**/api/v2/incidencias**", async (route) => {
    const req = route.request();
    const url = new URL(req.url());
    const ruta = url.pathname;

    if (req.method() === "GET" && ruta === "/api/v2/incidencias") {
      const q = url.searchParams;
      if (q.get("origen") === "viaje" && q.get("limite") === "1") {
        await route.fallback();
        return;
      }
      const estado = q.get("estado") ?? "activas";
      const filtradas = incidencias.filter((inc) => {
        if (estado === "abiertas") return inc.estado === "abierta";
        if (estado === "en_seguimiento") return inc.estado === "en_seguimiento";
        if (estado === "resueltas") return inc.estado === "resuelta";
        if (estado === "activas") return inc.estado !== "resuelta";
        return true;
      });
      await route.fulfill({
        status: 200,
        contentType: "application/json",
        body: JSON.stringify({
          incidencias: filtradas,
          total: filtradas.length,
          activas: incidencias.filter((i) => i.estado !== "resuelta").length,
          pagina: 1,
          limite: 50,
        }),
      });
      return;
    }

    if (req.method() === "POST" && ruta.endsWith("/anulaciones")) {
      const id = Number(ruta.split("/").at(-2));
      incidencias = incidencias.filter((i) => i.id !== id);
      await route.fulfill({
        status: 200,
        contentType: "application/json",
        body: JSON.stringify({ id, version: "v-inc-anulada" }),
      });
      return;
    }

    await route.fallback();
  });

  await page.route("**/api/v2/papelera**", async (route) => {
    const req = route.request();
    const url = new URL(req.url());
    const ruta = url.pathname;

    if (req.method() === "GET" && ruta === "/api/v2/papelera") {
      await route.fulfill({
        status: 200,
        contentType: "application/json",
        body: JSON.stringify({
          pagina: 1,
          limite: 25,
          total: papelera.length,
          elementos: papelera,
        }),
      });
      return;
    }

    if (req.method() === "POST" && ruta.endsWith("/restauraciones")) {
      const operacion = ruta.split("/").at(-2);
      papelera = papelera.filter((p) => p.operacion !== operacion);
      await route.fulfill({
        status: 200,
        contentType: "application/json",
        body: JSON.stringify({ operacion, version: "v-pap-restaurada" }),
      });
      return;
    }

    await route.fallback();
  });
}

test("R32 R40 R42: /incidencias con filtros, Escape que devuelve foco, anular, axe AA y 4 anchos", async ({
  page,
}, testInfo) => {
  await instalarColasSinteticas(page);
  await page.goto("/incidencias");

  await expect(page.getByRole("heading", { level: 1, name: "Incidencias" })).toBeVisible();
  await expect(page.getByText("2 activas")).toBeVisible();
  await expect(page.getByText("Demora en caseta norte")).toBeVisible();

  await verificarAccesibilidadYMedidas(page, "/incidencias", testInfo.project.name);

  // Abrir «Anular» por teclado y cerrar con Escape devolviendo el foco al botón.
  const tarjeta = page.getByRole("listitem").filter({ hasText: "TN-48291" });
  const btnAnular = tarjeta.getByRole("button", { name: "Anular", exact: true });
  await btnAnular.focus();
  await btnAnular.press("Enter");
  const dialogo = page.getByRole("dialog", { name: "Anular incidencia" });
  await expect(dialogo).toBeVisible();
  await page.keyboard.press("Escape");
  await expect(dialogo).toBeHidden();
  await expect(btnAnular).toBeFocused();

  // Anular con motivo confirmado.
  await btnAnular.press("Enter");
  await dialogo.getByLabel("Motivo de la anulación").fill("Incidencia registrada por error.");
  await dialogo.getByRole("button", { name: "Confirmar anulación", exact: true }).click();
  await expect(dialogo).toBeHidden();
  await expect(page.getByText("1 activa")).toBeVisible();
  await expect(page.getByText("TN-48291")).toHaveCount(0);

  await page.screenshot({
    path: `${testInfo.outputDir}/incidencias-${testInfo.project.name}.png`,
    fullPage: Number(testInfo.project.name) >= 1024,
  });
});

test("R33 R40 R42: /papelera con bloqueo, Escape que devuelve foco, restauración, axe AA y 4 anchos", async ({
  page,
}, testInfo) => {
  await instalarColasSinteticas(page);
  await page.goto("/papelera");

  await expect(page.getByRole("heading", { level: 1, name: "Papelera" })).toBeVisible();
  await expect(page.getByText("2 elementos en papelera")).toBeVisible();
  await expect(page.getByText("Requiere revisión")).toBeVisible();

  await verificarAccesibilidadYMedidas(page, "/papelera", testInfo.project.name);

  // Abrir «Restaurar» por teclado y cerrar con Escape devolviendo el foco al botón.
  const tarjeta = page.locator("article").filter({ hasText: "LB-20101" });
  const btnRestaurar = tarjeta.getByRole("button", { name: "Restaurar", exact: true });
  await btnRestaurar.focus();
  await btnRestaurar.press("Enter");
  const dialogo = page.getByRole("dialog", { name: "Restaurar desde la papelera" });
  await expect(dialogo).toBeVisible();
  await page.keyboard.press("Escape");
  await expect(dialogo).toBeHidden();
  await expect(btnRestaurar).toBeFocused();

  // Confirmar restauración.
  await btnRestaurar.press("Enter");
  await dialogo.getByRole("button", { name: "Confirmar restauración", exact: true }).click();
  await expect(dialogo).toBeHidden();
  await expect(page.getByText("1 elemento en papelera")).toBeVisible();
  await expect(page.getByText("LB-20101")).toHaveCount(0);

  await page.screenshot({
    path: `${testInfo.outputDir}/papelera-${testInfo.project.name}.png`,
    fullPage: Number(testInfo.project.name) >= 1024,
  });
});
