// pantalla-detalle-viaje, R1–R20: detalle de viaje en /viajes/$viajeId?tramo=n
// en cuatro anchuras (1440, 1024, 768, 390), contraste AA con axe, tabs de
// tramos, Programado vs. real, Bitácora del viaje, teclado, textos largos,
// guardas de rol y 404.
import AxeBuilder from "@axe-core/playwright";
import { expect, test, type Page } from "@playwright/test";

import type { components } from "../src/lib/api/tipos";
import { hoyEnCdmx, instalarApiSintetica, viajesDeOperacion } from "./api-sintetica";

type Viaje = components["schemas"]["Viaje"];
type Tramo = components["schemas"]["Tramo"];

test.use({ timezoneId: "UTC" });

const DETALLE_API = /\/api\/v2\/viajes\/\d+$/;

function viajeDeDetalle(conIncidencias = true): Viaje {
  const hoy = hoyEnCdmx();
  const base = viajesDeOperacion()[0]!;
  const tramoBase = base.tramos![0]!;

  const tramo1: Tramo = {
    ...tramoBase,
    id: 2001,
    viaje_id: 123,
    tramo_numero: 1,
    estado: "completado",
    con_retraso: false,
    origen: "Patio León",
    lugar_carga: "Planta Silao",
    destino: "Patio Querétaro",
    ruta: "Ruta Uno",
    operador_monitoreo: "GEO-02",
    instrucciones: "Presentar pase de salida en caseta 2.",
    salida_patio: `${hoy}T06:00:00-06:00`,
    salida_patio_real: `${hoy}T05:57:00-06:00`,
    cita_carga: `${hoy}T07:00:00-06:00`,
    cita_carga_real: `${hoy}T07:00:00-06:00`,
    salida_carga: `${hoy}T08:00:00-06:00`,
    salida_carga_real: `${hoy}T08:10:00-06:00`,
    descarga_programada: `${hoy}T10:00:00-06:00`,
    descarga_real: `${hoy}T10:05:00-06:00`,
    incidencias: conIncidencias
      ? [
          {
            id: 501,
            tramo_id: 2001,
            tipo: "Demora en caseta",
            estado: "abierta",
            severidad: "baja",
            fecha: `${hoy}T06:20:00-06:00`,
            direccion: "Caseta León Sur",
            notas: "Fila de 15 minutos en báscula.",
            created_at: `${hoy}T06:25:00-06:00`,
          },
        ]
      : [],
  };

  const tramo2: Tramo = {
    ...tramoBase,
    id: 2002,
    viaje_id: 123,
    tramo_numero: 2,
    estado: "en_curso",
    con_retraso: true,
    origen: "Patio Querétaro",
    lugar_carga: "Bodega Norte",
    destino: "Bodega Celaya",
    ruta: "Ruta Dos",
    operador_monitoreo: "GEO-04",
    instrucciones: null,
    salida_patio: `${hoy}T11:00:00-06:00`,
    salida_patio_real: `${hoy}T11:52:00-06:00`,
    cita_carga: `${hoy}T12:00:00-06:00`,
    cita_carga_real: `${hoy}T11:57:00-06:00`,
    salida_carga: `${hoy}T13:00:00-06:00`,
    salida_carga_real: null,
    descarga_programada: `${hoy}T18:00:00-06:00`,
    descarga_real: null,
    gps_timestamp: null,
    incidencias: conIncidencias
      ? [
          {
            id: 502,
            tramo_id: 2002,
            tipo: "Retraso en tránsito",
            estado: "abierta",
            severidad: "alta",
            fecha: `${hoy}T11:45:00-06:00`,
            direccion: "Carretera 45D km 32",
            notas: "Tráfico denso por obra vial.",
            created_at: `${hoy}T11:46:00-06:00`,
          },
        ]
      : [],
  };

  const tramo3: Tramo = {
    ...tramoBase,
    id: 2003,
    viaje_id: 123,
    tramo_numero: 3,
    estado: "cancelado",
    con_retraso: false,
    origen: "Bodega Celaya",
    lugar_carga: "Bodega Celaya",
    destino: "Patio Irapuato",
    ruta: "Ruta Tres",
    salida_patio: `${hoy}T19:00:00-06:00`,
    salida_patio_real: null,
    descarga_programada: `${hoy}T21:00:00-06:00`,
    descarga_real: null,
    incidencias: [],
  };

  return {
    ...base,
    id: 123,
    folio: "TN-48123",
    cliente_id: 1,
    cliente_nombre: "Transportes del Norte",
    economico: "TN-101",
    placas: "45-AB-12",
    operador: "Juan Pérez",
    estado: "en_curso",
    con_retraso: true,
    con_incidencias: conIncidencias,
    total_tramos: 3,
    tramos_completados: 1,
    tramos: [tramo1, tramo2, tramo3],
  };
}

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

async function instalarDetalle(
  page: Page,
  opciones: {
    viaje?: Viaje;
    rol?: components["schemas"]["RolEfectivo"];
    onDetalle?: (ruta: string, headers: Record<string, string>) => void;
  } = {},
) {
  await instalarApiSintetica(page, {
    rol: opciones.rol ?? "monitorista",
    viajes: opciones.viaje ? [opciones.viaje] : viajesDeOperacion(),
  });
  await instalarMapa(page);
  await page.route(DETALLE_API, async (route) => {
    const req = route.request();
    const url = new URL(req.url());
    opciones.onDetalle?.(url.pathname, req.headers());
    if (url.pathname === "/api/v2/viajes/123") {
      await route.fulfill({
        status: 200,
        contentType: "application/json",
        body: JSON.stringify({ viaje: opciones.viaje ?? viajeDeDetalle() }),
      });
      return;
    }
    await route.fulfill({
      status: 404,
      contentType: "application/json",
      body: JSON.stringify({
        error: { code: "no_encontrado", message: "No encontramos ese viaje." },
      }),
    });
  });
}

test("R1 R6 R7 R9 R10 R12 R14 R17 R19 R20: /viajes/123?tramo=2, estructura, Programado vs. real, Bitácora y axe", async ({
  page,
}, testInfo) => {
  const peticionesDetalle: { ruta: string; auth?: string }[] = [];
  await instalarDetalle(page, {
    onDetalle: (ruta, headers) => {
      peticionesDetalle.push({ ruta, auth: headers["authorization"] });
    },
  });

  await page.goto("/viajes/123?tramo=2");

  // R1 y R6: cabecera, miga, folio sin mostrar el id interno.
  await expect(page.getByRole("heading", { name: "Viaje TN-48123" })).toBeVisible();
  await expect(page.getByText("VIAJES / Transportes del Norte")).toBeVisible();
  const volver = page.getByRole("link", { name: "Volver a Viajes" });
  await expect(volver).toBeVisible();
  expect(peticionesDetalle).toHaveLength(1);
  expect(peticionesDetalle[0]?.ruta).toBe("/api/v2/viajes/123");
  expect(peticionesDetalle[0]?.auth).toMatch(/^Bearer /);

  // R7 y R19: tarjeta del viaje con folio como texto, unidad, operador, Cita y Sin GPS.
  const tarjeta = page.getByRole("region", { name: "Viaje destacado" });
  await expect(tarjeta).toContainText("TN-48123");
  await expect(tarjeta.getByRole("link", { name: "TN-48123" })).toHaveCount(0);
  await expect(tarjeta).toContainText("Patio Querétaro → Bodega Celaya");
  await expect(tarjeta).toContainText("Transportes del Norte · Tramo 2 de 3");
  await expect(tarjeta).toContainText("TN-101");
  await expect(tarjeta).toContainText("Juan Pérez");
  await expect(tarjeta).toContainText("Cita");
  await expect(tarjeta).toContainText("Sin GPS");
  // R12 (mapa-en-vivo): el mapa del trayecto con leyenda y ETA.
  const mapaViaje = page.getByRole("region", { name: "Mapa del viaje" });
  await expect(mapaViaje).toBeVisible();
  await expect(mapaViaje).toContainText("ETA");
  const imgTracto = tarjeta.locator('img[src="/tracto.webp"]');
  await expect(imgTracto).toHaveAttribute("alt", "");

  // R9 y R10: Programado vs. real con ?tramo=2 activo, diferencias y tabular-nums.
  const programadoVsReal = page.getByRole("region", { name: "Programado vs. real" });
  await expect(programadoVsReal).toBeVisible();
  const tab1 = programadoVsReal.getByRole("button", { name: "Tramo 1" });
  const tab2 = programadoVsReal.getByRole("button", { name: "Tramo 2" });
  await expect(tab1).toHaveAttribute("aria-pressed", "false");
  await expect(tab2).toHaveAttribute("aria-pressed", "true");

  const tabla = programadoVsReal.getByRole("table");
  await expect(tabla.getByRole("columnheader")).toHaveText([
    "Hito",
    "Programado",
    "Real",
    "Diferencia",
  ]);
  for (const th of await tabla.getByRole("columnheader").all()) {
    await expect(th).toHaveAttribute("scope", "col");
  }
  await expect(tabla).toContainText("+52 min");
  await expect(tabla).toContainText("−3 min");
  await expect(tabla).toContainText("Pendiente");
  await expect(tabla).toContainText("—");
  await expect(tabla.getByText("11:00")).toHaveCSS("font-variant-numeric", /tabular-nums/);

  // R12: Bitácora del viaje en solo lectura.
  const bitacora = page.getByRole("region", { name: "Bitácora del viaje" });
  await expect(bitacora).toBeVisible();
  await expect(bitacora).toContainText("Retraso en tránsito");
  await expect(bitacora).toContainText("Tráfico denso por obra vial.");

  // «Compartir seguimiento» lo agrega enlace-publico-seguimiento (19, R14).
  await expect(page.getByRole("button", { name: "Compartir seguimiento" })).toBeVisible();

  // R14: fuera de alcance de solo lectura no aparece ningún control de escritura/mapa.
  for (const prohibido of [
    "Ver en mapa",
    "Registrar incidencia",
    "Compartir ETA",
    "Revisar propuesta",
    "Avisar al cliente",
    "Añadir nota",
    "Registrar horario real",
  ]) {
    await expect(page.getByRole("button", { name: prohibido })).toHaveCount(0);
    await expect(page.getByRole("link", { name: prohibido })).toHaveCount(0);
  }

  // R17 y R20: contraste AA, 44x44 y sin desbordamiento horizontal en los 4 anchos.
  await page.evaluate(() => document.fonts.ready.then(() => true));
  const axe = await new AxeBuilder({ page })
    .withRules([
      "color-contrast",
      "aria-allowed-attr",
      "aria-required-parent",
      "aria-required-children",
    ])
    .analyze();
  expect(axe.violations).toEqual([]);
  expect(
    await page.evaluate(() => document.documentElement.scrollWidth - innerWidth),
  ).toBeLessThanOrEqual(1);

  await page.screenshot({
    path: testInfo.outputDir + "/detalle-viaje-" + testInfo.project.name + ".png",
    fullPage: testInfo.project.name !== "390",
  });
  if (testInfo.project.name === "390") {
    // Capturas separadas para no superponer la barra fija a los horarios.
    for (const [nombre, seccion] of [
      ["horarios", programadoVsReal],
      ["bitacora", bitacora],
    ] as const) {
      await seccion.evaluate((nodo) => nodo.scrollIntoView({ block: "start" }));
      await page.screenshot({ path: testInfo.outputDir + "/detalle-" + nombre + "-390.png" });
    }
  }
  // El enlace de salto se muestra a tamaño completo al recibir el foco.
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
});

test("R9 R10 R11 R17: cambio entre Tramo 1 y Tramo 2 por teclado, tramo cancelado e inválido", async ({
  page,
}) => {
  await instalarDetalle(page);
  await page.goto("/viajes/123?tramo=2");

  const programadoVsReal = page.getByRole("region", { name: "Programado vs. real" });
  const tab1 = programadoVsReal.getByRole("button", { name: "Tramo 1" });
  const tab3 = programadoVsReal.getByRole("button", { name: "Tramo 3" });

  await tab1.focus();
  await expect(tab1).toBeFocused();
  await tab1.press("Enter");
  await expect(page).toHaveURL(/\/viajes\/123\?tramo=1/);
  await expect(tab1).toHaveAttribute("aria-pressed", "true");
  await expect(tab1).toBeFocused();
  await expect(programadoVsReal).toContainText("Presentar pase de salida en caseta 2.");
  await expect(programadoVsReal).toContainText("0 min");

  // R11: tramo cancelado conserva sus horas y muestra chip Cancelado.
  await tab3.press("Enter");
  await expect(page).toHaveURL(/\/viajes\/123\?tramo=3/);
  await expect(programadoVsReal).toContainText("Cancelado");
  await expect(programadoVsReal).toContainText("19:00");

  await page.goBack();
  await expect(tab1).toHaveAttribute("aria-pressed", "true");
  await tab1.focus();
  await tab1.press("ArrowRight");
  await expect(programadoVsReal.getByRole("button", { name: "Tramo 2" })).toBeFocused();

  // R9: ?tramo inválido cae al tramo activo (Tramo 2).
  await page.goto("/viajes/123?tramo=99");
  await expect(
    page.getByRole("region", { name: "Programado vs. real" }).getByRole("button", {
      name: "Tramo 2",
    }),
  ).toHaveAttribute("aria-pressed", "true");
});

test("R3 R4 R5 R13: esqueleto, reintentar tras error, 404 y bitácora vacía", async ({ page }) => {
  // R4: error 503 y botón Reintentar.
  let fallar = true;
  await instalarDetalle(page);
  await page.route("**/api/v2/viajes/123", async (route) => {
    if (fallar) {
      await route.fulfill({
        status: 503,
        contentType: "application/json",
        body: JSON.stringify({ error: { code: "base_no_disponible", message: "Sin conexión" } }),
      });
      return;
    }
    await route.fulfill({
      status: 200,
      contentType: "application/json",
      body: JSON.stringify({ viaje: viajeDeDetalle(false) }),
    });
  });

  await page.goto("/viajes/123");
  await expect(
    page.getByText("No se pudo cargar el viaje. Revisa tu conexión y vuelve a intentarlo."),
  ).toBeVisible();
  const reintentar = page.getByRole("button", { name: "Reintentar" });
  fallar = false;
  await reintentar.click();
  await expect(page.getByRole("heading", { name: "Viaje TN-48123" })).toBeVisible();

  // R13: sin incidencias muestra texto vacío en Bitácora del viaje.
  await expect(page.getByRole("region", { name: "Bitácora del viaje" })).toContainText(
    "No hay incidencias registradas en este viaje.",
  );

  // R5: 404 muestra «No encontramos ese viaje.» y «Volver a Viajes».
  await page.goto("/viajes/999");
  await expect(page.getByText("No encontramos ese viaje.")).toBeVisible();
  await expect(page.getByRole("link", { name: "Volver a Viajes" })).toBeVisible();
});

test("R16: rol cliente en ruta de monitoreo ve aviso de sin permiso y no pide el detalle", async ({
  page,
}) => {
  let pidioDetalle = false;
  await instalarDetalle(page, {
    rol: "cliente_lector",
    onDetalle: () => {
      pidioDetalle = true;
    },
  });

  await page.goto("/viajes/123");
  await expect(page.getByRole("heading", { name: "Viaje TN-48123" })).toHaveCount(0);
  await expect(page.getByRole("link", { name: /Mis viajes/i })).toBeVisible();
  expect(pidioDetalle).toBe(false);
});

test("R17 R18: textos largos se parten sin truncar ni desbordar la página", async ({ page }) => {
  const largo = viajeDeDetalle();
  const origenLargo = "Parque Industrial Querétaro Norte, acceso de unidades pesadas, andén veinte";
  const instruccionLarga =
    "Verificar sello metálico en caseta principal antes de ingresar al patio de maniobras sur";
  const notaLarga =
    "Operador reporta cierre parcial por mantenimiento en carretera federal durante 40 minutos.";
  largo.cliente_nombre =
    "Distribuidora Logística Internacional del Centro y Norte de México S.A. de C.V.";
  largo.tramos![1]!.origen = origenLargo;
  largo.tramos![1]!.instrucciones = instruccionLarga;
  largo.tramos![1]!.incidencias[0]!.notas = notaLarga;

  await instalarDetalle(page, { viaje: largo });
  await page.goto("/viajes/123?tramo=2");

  for (const texto of [origenLargo, instruccionLarga, notaLarga]) {
    const campo = page.getByText(texto).first();
    await expect(campo).toBeVisible();
    expect(
      await campo.evaluate((el) => {
        const estilo = getComputedStyle(el);
        return (
          estilo.textOverflow !== "ellipsis" &&
          estilo.whiteSpace !== "nowrap" &&
          el.scrollWidth <= el.clientWidth + 1
        );
      }),
      texto,
    ).toBe(true);
  }

  expect(
    await page.evaluate(() => document.documentElement.scrollWidth - innerWidth),
  ).toBeLessThanOrEqual(1);
});

test("Monitoreo R7 R8 R30 R31 R34 R38 R40 R42: nota con versión y tramo seleccionado", async ({
  page,
}) => {
  const viaje = {
    ...viajeDeDetalle(),
    version: "a".repeat(64),
    eventos: { pagina: 1, total: 0, limite: 50, eventos: [] },
  };
  await instalarDetalle(page, { viaje });
  await page.route("**/api/v2/fase", (route) =>
    route.fulfill({
      json: { escritura_nativa: true, solo_lectura: false, ultimo_refresco: null, atrasado: false },
    }),
  );
  let envios = 0;
  await page.route("**/api/v2/viajes/123/notas", async (route) => {
    envios++;
    expect(route.request().headers()["if-match"]).toBe('"' + viaje.version + '"');
    expect(route.request().headers()["idempotency-key"]).toMatch(/^[a-f0-9-]{36}$/);
    expect(route.request().postDataJSON()).toEqual({ texto: "Entrega verificada" });
    await route.fulfill({ status: 201, json: { id: 1, version: "b".repeat(64), efectos: [] } });
  });
  await page.goto("/viajes/123?tramo=2");
  await expect(page.getByRole("button", { name: "Guardar seguimiento" })).toBeVisible({
    timeout: 4000,
  });
  await expect(page.getByRole("button", { name: "Guardar GPS" })).toBeVisible();
  await expect(
    page.getByRole("button", { name: "Registrar incidencia", exact: true }),
  ).toBeVisible();
  await page.getByRole("button", { name: "Añadir nota" }).first().click();
  const modal = page.getByRole("dialog");
  await modal.getByRole("textbox").fill("Entrega verificada");
  await modal.getByRole("button", { name: "Guardar nota" }).click();
  await expect(modal).toBeHidden();
  await expect(
    page.getByRole("status").filter({ hasText: "Nota guardada en la bitácora del viaje." }),
  ).toBeVisible();
  await expect(page.getByRole("status").filter({ hasText: "Nota guardada" })).toHaveClass(
    /bg-negro/,
  );
  expect(envios).toBe(1);
  expect(await page.evaluate(() => document.documentElement.scrollWidth <= innerWidth)).toBe(true);
  const accesibilidad = await new AxeBuilder({ page })
    .withTags(["wcag2a", "wcag2aa", "wcag21aa"])
    .analyze();
  expect(accesibilidad.violations.map((v) => [v.id, v.nodes.map((n) => n.target)])).toEqual([]);
});

for (const cerrado of [false, true]) {
  test(
    "Monitoreo R29 R31 R36 R40 R42: teclado, foco y diálogos de viaje " +
      (cerrado ? "cerrado" : "activo"),
    async ({ page }, info) => {
      const viaje = viajeDeDetalle();
      viaje.version = "c".repeat(64);
      if (cerrado) {
        viaje.estado = "cancelado";
        viaje.tramos![1]!.estado = "cancelado";
      }
      await instalarDetalle(page, { viaje });
      await page.route("**/api/v2/fase", (route) =>
        route.fulfill({
          json: {
            escritura_nativa: true,
            solo_lectura: false,
            ultimo_refresco: null,
            atrasado: false,
          },
        }),
      );
      await page.emulateMedia({ reducedMotion: "reduce" });
      await page.goto("/viajes/123?tramo=2");
      const acciones = cerrado
        ? ["Reabrir viaje"]
        : ["Registrar incidencia", "Cambiar estado", "Enviar viaje a la papelera"];
      for (const name of acciones) {
        const control = page.getByRole("button", { name, exact: true });
        await expect(control).toBeEnabled();
        await control.focus();
        await page.keyboard.press("Enter");
        const dialogo = page.getByRole("dialog");
        await expect(dialogo).toBeVisible();
        await expect(dialogo).toContainText("TN-48123");
        await expect
          .poll(() => dialogo.evaluate((n) => n.contains(document.activeElement)))
          .toBe(true);
        await expect
          .poll(() => dialogo.evaluate((n) => n.scrollWidth - n.clientWidth))
          .toBeLessThanOrEqual(1);
        const axe = await new AxeBuilder({ page })
          .withTags(["wcag2a", "wcag2aa", "wcag21aa"])
          .analyze();
        expect(axe.violations.map((v) => [v.id, v.nodes.map((n) => n.target)])).toEqual([]);
        await page.screenshot({ path: info.outputPath(name + ".png") });
        await page.keyboard.press("Escape");
        await expect(dialogo).toBeHidden();
        await expect(control).toBeFocused();
      }
    },
  );
}
