// pantalla-mis-viajes, R1–R17: /mis-viajes (portal del cliente en solo lectura)
// en los cuatro anchos (1440, 1024, 768, 390), axe AA, controles >= 44x44
// (enfocando «Ir al contenido»), teclado, carrusel, datos largos, filtros,
// aislamiento de rol cliente y capturas mis-viajes-<ANCHO>.png + horarios.
import AxeBuilder from "@axe-core/playwright";
import { expect, test, type Locator, type Page } from "@playwright/test";

import type { components } from "../src/lib/api/tipos";
import { hoyEnCdmx, instalarApiSintetica, viajesDeOperacion } from "./api-sintetica";

type Viaje = components["schemas"]["Viaje"];

test.use({ timezoneId: "UTC" });

function region(page: Page, nombre: string): Locator {
  return page.getByRole("region", { name: nombre, exact: true });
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

function viajesParaCliente(): Viaje[] {
  const hoy = hoyEnCdmx();
  const base = viajesDeOperacion();
  const v1Base = base[0]!;
  const v2Base = base[1]!;

  const viaje1: Viaje = {
    ...v1Base,
    id: 201,
    folio: "LB-20101",
    cliente_id: 2,
    cliente_nombre: "Logística Bajío",
    operador: "Carlos Mendoza",
    economico: "LB-10",
    estado: "en_curso",
    con_retraso: true,
    con_incidencias: true,
    total_tramos: 2,
    tramos_completados: 1,
    tramos: [
      {
        ...v1Base.tramos![0]!,
        id: 3001,
        viaje_id: 201,
        tramo_numero: 1,
        estado: "completado",
        con_retraso: false,
        origen: "Patio León",
        lugar_carga: "Planta Silao",
        destino: "Patio Querétaro",
        operador_monitoreo: "GEO-02",
        instrucciones: "Presentar pase de salida en caseta 2.",
        salida_patio: `${hoy}T06:00:00-06:00`,
        salida_patio_real: `${hoy}T05:57:00-06:00`,
        descarga_programada: `${hoy}T10:00:00-06:00`,
        descarga_real: `${hoy}T10:05:00-06:00`,
        incidencias: [
          {
            id: 701,
            tramo_id: 3001,
            tipo: "Demora en caseta",
            estado: "abierta",
            severidad: "baja",
            fecha: `${hoy}T06:20:00-06:00`,
            direccion: "Caseta León Sur",
            notas: "Nota interna confidencial de monitoreo.",
            created_at: `${hoy}T06:25:00-06:00`,
          },
        ],
      },
      {
        ...v1Base.tramos![1]!,
        id: 3002,
        viaje_id: 201,
        tramo_numero: 2,
        estado: "en_curso",
        con_retraso: true,
        origen: "Patio Querétaro",
        lugar_carga: "Bodega Norte",
        destino: "Bodega Celaya",
        operador_monitoreo: "GEO-04",
        instrucciones: "Entregar en andén 4 con sello intacto.",
        salida_patio: `${hoy}T11:00:00-06:00`,
        salida_patio_real: `${hoy}T11:52:00-06:00`,
        cita_carga: `${hoy}T12:00:00-06:00`,
        cita_carga_real: `${hoy}T11:57:00-06:00`,
        salida_carga: `${hoy}T13:00:00-06:00`,
        salida_carga_real: null,
        descarga_programada: `${hoy}T18:00:00-06:00`,
        descarga_real: null,
        gps_timestamp: null,
        incidencias: [
          {
            id: 702,
            tramo_id: 3002,
            tipo: "Retraso en tránsito",
            estado: "abierta",
            severidad: "alta",
            fecha: `${hoy}T11:45:00-06:00`,
            direccion: "Carretera 45D km 32",
            notas: "Nota interna que no ve el cliente.",
            created_at: `${hoy}T11:46:00-06:00`,
          },
        ],
      },
    ],
  };

  const viaje2: Viaje = {
    ...v2Base,
    id: 202,
    folio: "LB-20202",
    cliente_id: 2,
    cliente_nombre: "Logística Bajío",
    operador: "Lucía Ramírez",
    economico: "LB-22",
    estado: "planificado",
    con_retraso: false,
    con_incidencias: false,
    total_tramos: 1,
    tramos_completados: 0,
    tramos: v2Base.tramos?.map((t) => ({ ...t, viaje_id: 202 })) ?? [],
  };

  return [viaje1, viaje2];
}

test("R1 R2 R3 R4 R8 R9 R10 R11 R16 R17: portal cliente, regiones, axe AA, controles 44 y capturas", async ({
  page,
}, testInfo) => {
  const viajes = viajesParaCliente();
  await instalarApiSintetica(page, { rol: "cliente_editor", viajes });
  await instalarMapa(page);

  await page.goto("/mis-viajes");

  // R3: encabezado con miga del único cliente y sin selector de vista ni botones de escritura.
  await expect(page.getByRole("heading", { level: 1, name: "Mis viajes" })).toBeVisible();
  await expect(page.getByText("Logística Bajío").first()).toBeVisible();
  // R50 (migracion-portal-cliente): el editor sí ve «Planificar viaje».
  await expect(page.getByRole("link", { name: "Planificar viaje" }).first()).toBeVisible();
  await expect(page.locator("body")).not.toContainText(
    /Vista cliente|Ir a monitoreo|Nuevo viaje|Escribir a monitoreo|Ver en mapa|GEO-02|GEO-04|Nota interna/i,
  );

  // R4 y R5: región «Viajes de la empresa».
  const cola = region(page, "Viajes de la empresa");
  await expect(cola).toBeVisible();
  await expect(cola).toContainText("2 viajes");
  await expect(cola).toContainText("LB-20101");
  await expect(cola).toContainText("LB-20202");

  // R8: región «Resumen del viaje» sin mostrar el id interno (201) como texto.
  const resumen = region(page, "Resumen del viaje");
  await expect(resumen).toBeVisible();
  await expect(resumen).toContainText("LB-20101");
  await expect(resumen).toContainText("LB-10");
  await expect(resumen).toContainText("Patio Querétaro → Bodega Celaya");
  await expect(resumen).toContainText("Carlos Mendoza");
  await expect(resumen).toContainText("Cita 18:00");
  await expect(resumen).toContainText("Con retraso");
  await expect(resumen).not.toContainText(/\b201\b/);

  // R9 y R11: «Programado vs. real» con botones Tramo 1 y Tramo 2, e incidencias sin notas internas.
  const horarios = region(page, "Programado vs. real");
  await expect(horarios).toBeVisible();
  const tramo1 = horarios.getByRole("button", { name: "Tramo 1", exact: true });
  const tramo2 = horarios.getByRole("button", { name: "Tramo 2", exact: true });
  await expect(tramo1).toHaveAttribute("aria-pressed", "false");
  await expect(tramo2).toHaveAttribute("aria-pressed", "true");
  await expect(horarios).toContainText("Entregar en andén 4 con sello intacto.");
  await expect(page.getByText(/Retraso en tránsito/)).toBeVisible();
  await expect(page.locator("body")).not.toContainText("Carretera 45D km 32");
  await expect(horarios).toContainText("+52 min");
  await expect(horarios).toContainText("Pendiente");
  await expect(horarios.getByText("11:00")).toHaveCSS("font-variant-numeric", /tabular-nums/);

  // R16: enfocar «Ir al contenido» y comprobar objetivos >= 44 x 44 px.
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
    expect(m.w, `ancho 44 px para ${m.texto}`).toBeGreaterThanOrEqual(44);
    expect(m.h, `alto 44 px para ${m.texto}`).toBeGreaterThanOrEqual(44);
  }

  // R17: contraste AA con axe y sin desbordamiento horizontal de página.
  await page.evaluate(() => document.fonts.ready.then(() => true));
  const axe = await new AxeBuilder({ page }).withRules(["color-contrast"]).analyze();
  expect(axe.violations).toEqual([]);
  expect(
    await page.evaluate(() => document.documentElement.scrollWidth - innerWidth),
  ).toBeLessThanOrEqual(1);

  await page.getByRole("link", { name: "Ir al contenido" }).blur();
  const ancho = testInfo.project.name;
  await page.screenshot({
    path: `${testInfo.outputDir}/mis-viajes-${ancho}.png`,
    fullPage: Number(ancho) >= 1024,
  });

  await horarios.scrollIntoViewIfNeeded();
  await page.screenshot({
    path: `${testInfo.outputDir}/mis-viajes-horarios-${ancho}.png`,
    fullPage: false,
  });
});

test("R4 R5 R6 R9 R16: selección de viaje, teclado en filtros y tramos, y carrusel en móvil", async ({
  page,
}, testInfo) => {
  await instalarApiSintetica(page, { rol: "cliente_editor", viajes: viajesParaCliente() });
  await instalarMapa(page);
  await page.goto("/mis-viajes");

  const cola = region(page, "Viajes de la empresa");
  const tarjeta1 = cola.getByRole("button").filter({ hasText: "LB-20101" });
  const tarjeta2 = cola.getByRole("button").filter({ hasText: "LB-20202" });
  await expect(tarjeta1).toHaveAttribute("aria-current", "true");

  // En móvil (390) la cola se apila arriba del detalle y actúa como carrusel horizontal.
  if (testInfo.project.name === "390") {
    const cajaCola = await cola.boundingBox();
    const cajaResumen = await region(page, "Resumen del viaje").boundingBox();
    expect((cajaCola?.y ?? 0) < (cajaResumen?.y ?? 0)).toBe(true);
    const carrusel = cola.getByRole("list");
    await carrusel.evaluate((el) => el.scrollTo({ left: el.scrollWidth, behavior: "instant" }));
    await expect.poll(() => carrusel.evaluate((el) => el.scrollLeft)).toBeGreaterThan(0);
    await page.emulateMedia({ reducedMotion: "reduce" });
    await expect(carrusel).toHaveCSS("scroll-behavior", "auto");
  }

  // Selección por teclado de la segunda tarjeta actualiza ?viaje= y el Resumen del viaje.
  await tarjeta2.focus();
  await tarjeta2.press("Enter");
  await expect(tarjeta2).toHaveAttribute("aria-current", "true");
  await expect(page).toHaveURL(/viaje=202/);
  await expect(region(page, "Resumen del viaje")).toContainText("LB-20202");

  // Regresar a la primera tarjeta y cambiar entre Tramo 2 y Tramo 1 con teclado.
  await tarjeta1.press("Enter");
  const horarios = region(page, "Programado vs. real");
  const tramo1 = horarios.getByRole("button", { name: "Tramo 1", exact: true });
  await tramo1.focus();
  await tramo1.press("Enter");
  await expect(tramo1).toHaveAttribute("aria-pressed", "true");
  await expect(horarios).toContainText("Presentar pase de salida en caseta 2.");

  // Filtro «Hoy» sincronizado con URL y GET /api/v2/viajes (desde & hasta).
  const hoy = cola.getByRole("button", { name: "Hoy", exact: true });
  const peticion = page.waitForRequest((r) => new URL(r.url()).pathname === "/api/v2/viajes");
  await hoy.focus();
  await hoy.press("Enter");
  const params = new URL((await peticion).url()).searchParams;
  expect(params.get("desde")).toBeTruthy();
  expect(params.get("hasta")).toBeTruthy();
  await expect(page).toHaveURL(/filtro=hoy/);
});

test("R1 R13 R14: aislamiento de cliente, vacío sin filtros, limpiar filtros y reintentar tras error", async ({
  page,
}) => {
  // R1: cliente_lector en ruta de monitoreo (/inicio) ve aviso sin permiso.
  await instalarApiSintetica(page, { rol: "cliente_lector", viajes: [] });
  await instalarMapa(page);
  await page.goto("/inicio");
  await expect(page.getByRole("heading", { level: 1, name: "Inicio" })).toHaveCount(0);
  await expect(page.getByRole("link", { name: /Mis viajes/i })).toBeVisible();

  // R13: sin viajes sin filtros muestra texto vacío específico del cliente.
  await page.goto("/mis-viajes");
  await expect(
    page.getByText(
      "No tienes viajes programados todavía. Cuando se registre uno para tu empresa, aparecerá aquí.",
    ),
  ).toBeVisible();

  await page.getByRole("button", { name: "Hoy", exact: true }).click();
  await expect(page.getByText("No hay viajes que coincidan con este filtro.")).toBeVisible();
  await page.getByRole("button", { name: "Limpiar filtros" }).click();
  await expect(page.getByRole("button", { name: "Todos", exact: true })).toHaveAttribute(
    "aria-pressed",
    "true",
  );
  // R14: error 503 muestra aviso y botón Reintentar.
  let fallar = true;
  await instalarApiSintetica(page, { rol: "cliente_editor", viajes: viajesParaCliente() });
  await instalarMapa(page);
  await page.route("**/api/v2/viajes**", async (route) => {
    if (fallar) {
      await route.fulfill({
        status: 503,
        contentType: "application/json",
        body: JSON.stringify({ error: { code: "base_no_disponible", message: "Sin conexión" } }),
      });
      return;
    }
    await route.fallback();
  });

  await page.goto("/mis-viajes");
  await expect(page.getByRole("alert")).toContainText(
    "No pudimos cargar tus viajes. Revisa tu conexión o vuelve a intentarlo.",
  );
  fallar = false;
  await page.getByRole("button", { name: "Reintentar" }).click();
  await expect(region(page, "Viajes de la empresa")).toContainText("LB-20101");
});

test("R15: datos largos se parten en líneas sin truncarse ni desbordar horizontalmente", async ({
  page,
}) => {
  const viajes = viajesParaCliente();
  const origenLargo =
    "Parque Industrial Querétaro Norte, acceso de unidades de carga, andén veinte";
  const operadorLargo = "María Fernanda Guadalupe Hernández Villalobos del Valle García Montes";
  const instruccionLarga =
    "Confirmar cita en caseta norte antes de ingresar al patio de maniobras y validar folio.";
  viajes[0]!.operador = operadorLargo;
  viajes[0]!.tramos![1]!.origen = origenLargo;
  viajes[0]!.tramos![1]!.instrucciones = instruccionLarga;

  await instalarApiSintetica(page, { rol: "cliente_editor", viajes });
  await instalarMapa(page);
  await page.goto("/mis-viajes");

  for (const texto of [operadorLargo, origenLargo, instruccionLarga]) {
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
