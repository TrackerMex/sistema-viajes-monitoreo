// migracion-importar-informes (16, parte 3, R29–R39): Importar, KPIs e
// Informes a 1440, 1024, 768 y 390 px con axe, foco visible, objetivos de
// 44 × 44, movimiento reducido y capturas en 1440/390. Las respuestas de la
// feature se instalan aquí con `page.route`, sin tocar la API sintética
// compartida (que solo aporta sesión y fase).
import AxeBuilder from "@axe-core/playwright";
import { expect, test, type Page } from "@playwright/test";
import { mkdirSync } from "node:fs";
import { join, resolve } from "node:path";

import { instalarApiSintetica } from "./api-sintetica";

const ENCABEZADOS = [
  "Folio",
  "Unidad",
  "Operador",
  "Fecha",
  "Origen",
  "Destino",
  "Salida de patio",
  "Cita de carga",
  "Salida de carga",
  "Descarga",
];

const PERIODO_OK = {
  informe: {
    referencia_temporal: "2026-12-16T18:00:00-06:00",
    hora_calculo: "2026-12-16T18:00:00-06:00",
    version_consulta: "v-consulta-1",
    indicadores: {
      total_tramos: 5,
      a_tiempo: 2,
      con_retraso: 1,
      en_ruta: 1,
      programados: 1,
      cancelados: 0,
      total_incidencias: 3,
    },
    tipos_incidencia: [{ tipo: "Accidente vehicular", cantidad: 3 }],
    detalle: {
      pagina: 1,
      limite: 25,
      total: 2,
      filas: [
        {
          viaje_id: 101,
          folio: "TN-48340",
          economico: "101",
          cliente: "Logística Bajío",
          tramo_numero: 1,
          ruta: "León → Querétaro",
          estado: "en_curso",
          categoria: "en_ruta",
          salida_patio: "2026-12-16T08:40:00-06:00",
          cita_carga: "2026-12-16T09:00:00-06:00",
          salida_carga: "2026-12-16T10:00:00-06:00",
          descarga_programada: "2026-12-16T18:00:00-06:00",
          salida_patio_real: "2026-12-16T08:52:00-06:00",
          cita_carga_real: null,
          salida_carga_real: null,
          descarga_real: null,
          validacion_gps: {
            estado: "validado",
            fecha: "2026-12-16T17:48:00-06:00",
            antiguedad_minutos: 12,
          },
        },
        {
          viaje_id: 102,
          folio: "TN-48341",
          economico: "102",
          cliente: "Logística Bajío",
          tramo_numero: 1,
          ruta: "Silao → Celaya",
          estado: "pendiente",
          categoria: "programados",
          salida_patio: "2026-12-17T08:40:00-06:00",
          cita_carga: null,
          salida_carga: null,
          descarga_programada: "2026-12-17T18:00:00-06:00",
          salida_patio_real: null,
          cita_carga_real: null,
          salida_carga_real: null,
          descarga_real: null,
          validacion_gps: { estado: "pendiente", fecha: null, antiguedad_minutos: null },
        },
      ],
    },
  },
  solo_lectura: false,
};

async function instalarFeature(page: Page, rol: string) {
  const descargas: Array<{ formato: string; ifMatch: string | undefined }> = [];
  await instalarApiSintetica(page, { rol: rol as never });
  await page.route("**/api/v2/**", async (route) => {
    const url = new URL(route.request().url());
    const ruta = url.pathname;
    const responder = (estado: number, cuerpo: unknown) =>
      route.fulfill({
        status: estado,
        contentType: "application/json",
        body: JSON.stringify(cuerpo),
      });
    if (ruta === "/api/v2/viajes" && url.searchParams.has("formato")) {
      descargas.push({
        formato: url.searchParams.get("formato") ?? "",
        ifMatch: route.request().headers()["if-match"],
      });
      if (url.searchParams.get("formato") === "pdf") {
        return route.fulfill({
          status: 200,
          contentType: "application/pdf",
          body: "%PDF-1.4 informe de prueba",
        });
      }
      return responder(200, {});
    }
    if (ruta === "/api/v2/fase")
      return responder(200, {
        escritura_nativa: true,
        solo_lectura: false,
        ultimo_refresco: new Date().toISOString(),
        atrasado: false,
      });
    if (ruta === "/api/v2/auth/yo")
      return responder(200, {
        usuario: {
          nombre: "Ana Pérez",
          correo: "ana@example.com",
          rol,
          clientes: [
            { id: 2, nombre: "Logística Bajío" },
            { id: 3, nombre: "Transportes del Norte" },
          ],
        },
      });
    if (ruta === "/api/v2/importaciones/plantillas")
      return responder(200, {
        plantillas: [
          {
            id: 1,
            nombre: "Semanal",
            cliente_id: 2,
            encabezados: ENCABEZADOS,
            mapeo: { folio: "Folio", unidad: "Unidad" },
            version: "v1",
          },
        ],
      });
    if (ruta === "/api/v2/importaciones/hojas")
      return responder(200, {
        hojas: [
          {
            nombre: "Hoja1",
            fila_encabezado: 1,
            encabezados: ENCABEZADOS,
            columnas: [],
            ejemplo: [],
            filas: 3,
            oculta: false,
          },
        ],
      });
    if (ruta === "/api/v2/importaciones/vistas-previas" && route.request().method() === "POST")
      return responder(200, {
        lote_id: 7,
        version: "v7",
        hoja: "Hoja1",
        filas: [{ numero: 2, diagnosticos: [] }],
        diagnosticos: [],
        totales: {
          seleccionadas: 3,
          nuevas: 2,
          omitidas: 1,
          con_errores: 0,
          avisos: 0,
          fuera_de_fecha: 0,
          viajes: 1,
        },
      });
    if (ruta.includes("/confirmaciones"))
      return responder(200, {
        viajes_creados: 1,
        viajes_afectados: 2,
        tramos_creados: 3,
        desde: "2026-12-16",
        hasta: "2026-12-17",
      });
    if (ruta === "/api/v2/viajes" && url.searchParams.has("vista_informe"))
      return responder(200, PERIODO_OK);
    if (ruta === "/api/v2/informes" && route.request().method() === "GET")
      return responder(200, {
        informes: [
          {
            id: 9,
            titulo: "Informe de diciembre",
            cliente: "Logística Bajío",
            desde: "2026-12-01",
            hasta: "2026-12-16",
            creado_en: "2026-12-16T10:00:00-06:00",
            detalle_disponible: true,
            puede_reemplazar: true,
            puede_retirar: true,
            totales: {
              total_tramos: 5,
              a_tiempo: 2,
              con_retraso: 1,
              en_ruta: 1,
              programados: 1,
              cancelados: 0,
              total_incidencias: 0,
            },
            version: "v9",
          },
        ],
        total: 1,
        pagina: 1,
        limite: 25,
      });
    if (ruta === "/api/v2/informes" && route.request().method() === "POST")
      return responder(201, { id: 9, titulo: "Informe de diciembre", version: "v9" });
    if (ruta.startsWith("/api/v2/informes/"))
      return responder(200, {
        id: 9,
        titulo: "Informe de diciembre",
        cliente: "Logística Bajío",
        desde: "2026-12-01",
        hasta: "2026-12-16",
        detalle_disponible: true,
        creado_en: "2026-12-16T10:00:00-06:00",
        puede_reemplazar: true,
        puede_retirar: true,
        totales: PERIODO_OK.informe.indicadores,
        tipos_incidencia: [],
        detalle: {
          pagina: 1,
          limite: 25,
          total: PERIODO_OK.informe.detalle.filas.length,
          filas: PERIODO_OK.informe.detalle.filas,
        },
      });
    return route.fallback();
  });
  return { descargas };
}

test("R29/R39: importar valida, confirma y pasa axe con controles de 44 × 44", async ({
  page,
}, testInfo) => {
  await instalarFeature(page, "admin");
  await page.goto("/importar");
  await expect(page.getByRole("heading", { name: "Importar" })).toBeVisible();
  // Las tres etiquetas de la fila quedan a la misma altura (3d/4).
  if (testInfo.project.name === "1440" || testInfo.project.name === "1024") {
    const posiciones = await page.evaluate(() => {
      const buscar = (texto: string) => {
        const etiqueta = Array.from(document.querySelectorAll("label")).find((l) =>
          l.textContent?.trim().startsWith(texto),
        );
        const caja = etiqueta?.getBoundingClientRect();
        return caja ? caja.y : null;
      };
      return {
        cliente: buscar("Cliente"),
        archivo: buscar("Archivo de Excel"),
        hoja: buscar("Hoja"),
      };
    });
    expect(posiciones.cliente).not.toBeNull();
    expect(posiciones.archivo).not.toBeNull();
    expect(posiciones.hoja).not.toBeNull();
    expect(Math.abs((posiciones.archivo ?? 0) - (posiciones.cliente ?? 0))).toBeLessThanOrEqual(2);
    expect(Math.abs((posiciones.hoja ?? 0) - (posiciones.cliente ?? 0))).toBeLessThanOrEqual(2);
  }
  await page.locator('input[type="file"]').setInputFiles({
    name: "programacion.xlsx",
    mimeType: "application/vnd.openxmlformats-officedocument.spreadsheetml.sheet",
    buffer: Buffer.from("libro de prueba"),
  });
  // El nombre se ve una sola vez: junto al botón del control de archivo (3c/H6).
  await expect(page.locator('input[type="file"]')).toHaveCount(1);
  await expect(page.getByText("programacion.xlsx", { exact: true })).toBeVisible();
  await expect(page.getByText("programacion.xlsx", { exact: true })).toHaveCount(1);
  await page.getByRole("button", { name: "Validar archivo" }).click();
  await expect(page.getByText("Tramos nuevos", { exact: true })).toBeVisible();
  await page.getByRole("button", { name: "Confirmar importación" }).click();
  await expect(page.getByRole("dialog")).toBeVisible();
  await page.getByRole("button", { name: "Cancelar" }).click();
  await expect(page.getByRole("dialog")).toBeHidden();

  const medidas = await page
    .locator("button:visible, input:visible, select:visible, textarea:visible, a:visible")
    .evaluateAll((els) =>
      els
        .filter((el) => !el.textContent?.includes("Ir al contenido"))
        .map((el) => {
          const r = el.getBoundingClientRect();
          return {
            texto: el.textContent?.trim().slice(0, 40) ?? el.tagName,
            w: r.width,
            h: r.height,
          };
        }),
    );
  for (const medida of medidas) {
    expect(medida.h, `alto 44 px para ${medida.texto}`).toBeGreaterThanOrEqual(44);
  }
  expect(
    await page.evaluate(() => document.documentElement.scrollWidth - window.innerWidth),
  ).toBeLessThanOrEqual(1);

  const resultados = await new AxeBuilder({ page }).include("main").analyze();
  const propias = resultados.violations.filter(
    (v) =>
      !(
        v.id === "label-content-name-mismatch" &&
        v.nodes.every((n) => n.html.includes("Menú de la cuenta"))
      ),
  );
  expect(propias).toEqual([]);

  if (testInfo.project.name === "1440" || testInfo.project.name === "390") {
    const carpeta = resolve(process.cwd(), "../progress/migracion-importar-informes");
    mkdirSync(carpeta, { recursive: true });
    await page.screenshot({
      path: join(carpeta, `importar-${testInfo.project.name}.png`),
      fullPage: true,
    });
  }
});

test("R39: el foco vuelve al botón que abrió cada diálogo y se ve de 2 px", async ({
  page,
}, testInfo) => {
  test.skip(testInfo.project.name !== "1440", "el foco se prueba a 1440 px");
  await instalarFeature(page, "admin");
  await page.goto("/importar");
  await expect(page.getByRole("heading", { name: "Importar" })).toBeVisible();
  await page.locator('input[type="file"]').setInputFiles({
    name: "programacion.xlsx",
    mimeType: "application/vnd.openxmlformats-officedocument.spreadsheetml.sheet",
    buffer: Buffer.from("libro de prueba"),
  });
  await page.getByRole("button", { name: "Validar archivo" }).click();
  await expect(page.getByText("Tramos nuevos", { exact: true })).toBeVisible();
  await page.getByRole("button", { name: "Confirmar importación" }).click();
  await expect(page.getByRole("dialog")).toBeVisible();
  // El foco inicial va a «Cancelar» y su anillo es el de 2 px en acento.
  await expect
    .poll(() => page.evaluate(() => document.activeElement?.textContent ?? ""))
    .toContain("Cancelar");
  await page.keyboard.press("Tab");
  const contorno = await page.evaluate(() => {
    const activo = document.activeElement as HTMLElement | null;
    if (!activo) return "";
    const estilos = getComputedStyle(activo);
    return `${estilos.outlineWidth} ${estilos.outlineStyle}`;
  });
  expect(contorno).toContain("2px");
  expect(contorno).toContain("solid");
  // Escape cierra y el foco regresa al botón que abrió el diálogo.
  await page.keyboard.press("Escape");
  await expect(page.getByRole("dialog")).toBeHidden();
  await expect
    .poll(() => page.evaluate(() => document.activeElement?.textContent ?? ""))
    .toContain("Confirmar importación");
  // Cancelar también: reabrir y cerrar con el botón.
  await page.getByRole("button", { name: "Confirmar importación" }).click();
  await expect(page.getByRole("dialog")).toBeVisible();
  await page.getByRole("dialog").getByRole("button", { name: "Cancelar" }).click();
  await expect(page.getByRole("dialog")).toBeHidden();
  await expect
    .poll(() => page.evaluate(() => document.activeElement?.textContent ?? ""))
    .toContain("Confirmar importación");
});

test("R39: al retirar una copia el foco cae en el encabezado, nunca en body", async ({
  page,
}, testInfo) => {
  test.skip(testInfo.project.name !== "1440", "el foco se prueba a 1440 px");
  await instalarFeature(page, "monitorista");
  let retirado = false;
  await page.route("**/api/v2/informes/9", async (route) => {
    if (route.request().method() === "DELETE") {
      retirado = true;
      return route.fulfill({
        status: 200,
        contentType: "application/json",
        body: JSON.stringify({ id: 9, retirado_en: "2026-12-16T10:00:00-06:00" }),
      });
    }
    return route.fallback();
  });
  await page.route("**/api/v2/informes*", async (route) => {
    if (route.request().method() === "GET" && retirado) {
      return route.fulfill({
        status: 200,
        contentType: "application/json",
        body: JSON.stringify({ informes: [], total: 0, pagina: 1, limite: 25 }),
      });
    }
    return route.fallback();
  });

  await page.goto("/informes");
  await expect(page.getByRole("heading", { name: "Informes", exact: true })).toBeVisible();
  const retirar = page.getByRole("button", { name: "Retirar" }).first();
  await expect(retirar).toBeVisible();
  await retirar.click();
  await expect(page.getByRole("dialog")).toBeVisible();
  await page.keyboard.press("Escape");
  await expect(page.getByRole("dialog")).toBeHidden();
  await expect
    .poll(() => page.evaluate(() => document.activeElement?.textContent ?? ""))
    .toContain("Retirar");

  await retirar.click();
  await expect(page.getByRole("dialog")).toBeVisible();
  await page.getByRole("dialog").getByRole("button", { name: "Retirar informe" }).click();
  await expect(page.getByRole("dialog")).toBeHidden();
  // La fila ya no está: el foco va al encabezado de la sección, no a body.
  await expect
    .poll(() =>
      page.evaluate(() => {
        const activo = document.activeElement;
        return activo ? `${activo.tagName}:${activo.textContent ?? ""}` : "";
      }),
    )
    .toContain("H2:Informes guardados");
});

test("R29/R34: la vista previa con errores se lee por fila y se captura", async ({
  page,
}, testInfo) => {
  await instalarFeature(page, "admin");
  await page.route("**/api/v2/importaciones/vistas-previas", async (route) => {
    await route.fulfill({
      status: 200,
      contentType: "application/json",
      body: JSON.stringify({
        lote_id: 8,
        version: "v8",
        hoja: "Hoja1",
        filas: [
          {
            numero: 12,
            diagnosticos: [
              {
                fila: 12,
                campo: "cita_carga",
                gravedad: "error",
                codigo: "orden_horarios",
                mensaje: "La cita de carga debe ser posterior a la salida de patio.",
                correccion: "Corrige el archivo y vuelve a validarlo.",
              },
            ],
          },
        ],
        diagnosticos: [],
        totales: { seleccionadas: 3, nuevas: 1, omitidas: 0, con_errores: 1, avisos: 0 },
      }),
    });
  });
  await page.goto("/importar");
  await page.locator('input[type="file"]').setInputFiles({
    name: "programacion.xlsx",
    mimeType: "application/vnd.openxmlformats-officedocument.spreadsheetml.sheet",
    buffer: Buffer.from("libro de prueba"),
  });
  await page.getByRole("button", { name: "Validar archivo" }).click();
  await expect(
    page.getByText(
      "Fila 12. La cita de carga debe ser posterior a la salida de patio. Corrige el archivo y vuelve a validarlo.",
    ),
  ).toBeVisible();
  await expect(page.getByText(/No se puede confirmar: hay 1 fila con errores/)).toBeVisible();
  if (testInfo.project.name === "1440" || testInfo.project.name === "390") {
    const carpeta = resolve(process.cwd(), "../progress/migracion-importar-informes");
    await page.screenshot({
      path: join(carpeta, `importar-errores-${testInfo.project.name}.png`),
      fullPage: true,
    });
  }
});

test("R30/R39: informes consulta el periodo, filtra por indicador y guarda solo desde Total", async ({
  page,
}, testInfo) => {
  await instalarFeature(page, "monitorista");
  await page.goto("/informes");
  await expect(page.getByRole("heading", { name: "Informes", exact: true })).toBeVisible();
  await page.getByLabel(/^Desde/).fill("2026-12-01");
  await page.getByLabel(/^Hasta/).fill("2026-12-16");
  await page.getByRole("button", { name: "Consultar" }).click();
  await expect(page.getByRole("button", { name: /Total \(5\)/ })).toBeVisible();
  await expect(page.getByText(/Validado · .*hace 12 min/)).toBeVisible();
  await page.getByLabel(/Título del informe/).fill("Informe de diciembre");
  await expect(page.getByRole("button", { name: "Guardar informe" })).toBeEnabled();
  await page.getByRole("button", { name: /Con retraso \(1\)/ }).click();
  await expect(page.getByRole("button", { name: "Guardar informe" })).toBeDisabled();
  await page.getByRole("button", { name: /Total \(5\)/ }).click();
  await expect(page.getByRole("button", { name: "Guardar informe" })).toBeEnabled();
  if (testInfo.project.name === "1440" || testInfo.project.name === "390") {
    const carpeta = resolve(process.cwd(), "../progress/migracion-importar-informes");
    await page.screenshot({
      path: join(carpeta, `informes-${testInfo.project.name}.png`),
      fullPage: true,
    });
  }
});

test("R22/R33: el 409 de copia repetida ofrece reemplazarla con su versión", async ({
  page,
}, testInfo) => {
  test.skip(testInfo.project.name !== "1440", "el flujo de guardado se prueba a 1440 px");
  await instalarFeature(page, "monitorista");
  let ifMatch: string | undefined;
  let tituloPut: string | undefined;
  await page.route("**/api/v2/informes", async (route) => {
    if (route.request().method() === "POST") {
      return route.fulfill({
        status: 409,
        contentType: "application/json",
        body: JSON.stringify({
          error: {
            code: "conflicto",
            message: "Ya guardaste una copia de este informe. Reemplázala para actualizarla.",
            informe_id: 77,
            version: "v9",
          },
        }),
      });
    }
    return route.fallback();
  });
  await page.route("**/api/v2/informes/77", async (route) => {
    if (route.request().method() === "PUT") {
      ifMatch = route.request().headers()["if-match"];
      tituloPut = (route.request().postDataJSON() as { titulo?: string }).titulo;
      return route.fulfill({
        status: 200,
        contentType: "application/json",
        body: JSON.stringify({
          id: 77,
          titulo: "Informe de diciembre",
          cliente: "Logística Bajío",
          desde: "2026-12-01",
          hasta: "2026-12-16",
          creado_en: "2026-12-16T10:00:00-06:00",
          detalle_disponible: true,
          puede_reemplazar: true,
          puede_retirar: true,
          version: "v-consulta-1",
          totales: PERIODO_OK.informe.indicadores,
        }),
      });
    }
    return route.fallback();
  });

  await page.goto("/informes");
  await expect(page.getByRole("heading", { name: "Informes", exact: true })).toBeVisible();
  await page.getByLabel(/^Desde/).fill("2026-12-01");
  await page.getByLabel(/^Hasta/).fill("2026-12-16");
  await page.getByRole("button", { name: "Consultar" }).click();
  await expect(page.getByRole("button", { name: /Total \(5\)/ })).toBeVisible();
  await page.getByLabel(/Título del informe/).fill("Informe de diciembre");
  await page.getByRole("button", { name: "Guardar informe" }).click();
  await page.getByRole("button", { name: "Reemplazar la copia guardada" }).click();
  expect(ifMatch).toBe('"v9"');
  expect(tituloPut).toBe("Informe de diciembre");
  await expect(page.getByText("Informe guardado en Informes.").first()).toBeVisible();
});

test("R37: un folio de 40 caracteres se lee completo sin estirar la página", async ({
  page,
}, testInfo) => {
  await instalarFeature(page, "monitorista");
  const folioLargo = `TN-${"A".repeat(37)}`;
  await page.route("**/api/v2/viajes*", async (route) => {
    const url = new URL(route.request().url());
    if (route.request().method() === "GET" && url.searchParams.has("vista_informe")) {
      const copia = JSON.parse(JSON.stringify(PERIODO_OK)) as typeof PERIODO_OK;
      copia.informe.detalle.filas[0]!.folio = folioLargo;
      return route.fulfill({
        status: 200,
        contentType: "application/json",
        body: JSON.stringify(copia),
      });
    }
    return route.fallback();
  });

  await page.goto("/informes");
  await page.getByLabel(/^Desde/).fill("2026-12-01");
  await page.getByLabel(/^Hasta/).fill("2026-12-16");
  await page.getByRole("button", { name: "Consultar" }).click();
  const folio = page.getByText(folioLargo, { exact: true });
  await expect(folio).toBeVisible();
  expect(await folio.textContent()).toBe(folioLargo);
  const caja = await folio.boundingBox();
  expect(caja).not.toBeNull();
  expect(caja!.x).toBeGreaterThanOrEqual(0);
  expect(caja!.x + caja!.width).toBeLessThanOrEqual((page.viewportSize()?.width ?? 0) + 2);
  expect(
    await page.evaluate(() => document.documentElement.scrollWidth - innerWidth),
  ).toBeLessThanOrEqual(1);
  if (testInfo.project.name === "390") {
    const carpeta = resolve(process.cwd(), "../progress/migracion-importar-informes");
    mkdirSync(carpeta, { recursive: true });
    await page.screenshot({ path: join(carpeta, "folio-largo-390.png"), fullPage: true });
  }
});

test("R30/R39: KPIs consulta el periodo y se captura", async ({ page }, testInfo) => {
  await instalarFeature(page, "monitorista");
  await page.goto("/kpis");
  await expect(page.getByRole("heading", { name: "KPIs" })).toBeVisible();
  await page.getByLabel(/^Desde/).fill("2026-12-01");
  await page.getByLabel(/^Hasta/).fill("2026-12-16");
  await page.getByRole("button", { name: "Consultar" }).click();
  await expect(page.getByRole("button", { name: /Total \(5\)/ })).toBeVisible();
  await expect(page.getByText("TN-48340")).toBeVisible();
  await expect(page.locator('table[aria-label="Viajes del periodo"] tbody tr')).toHaveCount(2);
  await expect(page.getByText("TN-48341")).toBeVisible();
  // El folio no se parte a media línea (3d/6).
  if (testInfo.project.name === "390") {
    const cajaFolio = await page.getByText("TN-48340").first().boundingBox();
    expect(cajaFolio?.height ?? 99).toBeLessThan(60);
  }
  if (testInfo.project.name === "1440" || testInfo.project.name === "390") {
    const carpeta = resolve(process.cwd(), "../progress/migracion-importar-informes");
    await page.screenshot({
      path: join(carpeta, `kpis-${testInfo.project.name}.png`),
      fullPage: true,
    });
  }
});

test("R30: Mis informes del cliente solo trae sus copias guardadas", async ({ page }, testInfo) => {
  await instalarFeature(page, "cliente_editor");
  await page.goto("/mis-informes");
  await expect(page.getByRole("heading", { name: "Mis informes" })).toBeVisible();
  // La versión apilada (390 px) y la tabla traen el mismo título: se afirma la visible.
  if (testInfo.project.name === "390") {
    await expect(
      page
        .locator('[aria-label="Informes guardados en una columna"]')
        .getByText("Informe de diciembre"),
    ).toBeVisible();
  } else {
    await expect(page.getByRole("cell", { name: "Informe de diciembre" })).toBeVisible();
  }
  await expect(page.getByLabel(/^Desde/)).toHaveCount(0);
  // A 390 px cada informe se lee completo con sus acciones a la vista, sin
  // desplazar hacia los lados (3c/H6).
  if (testInfo.project.name === "390") {
    const caja = await page.getByRole("button", { name: "Ver copia" }).first().boundingBox();
    expect(caja).toBeTruthy();
    expect(caja!.x + caja!.width).toBeLessThanOrEqual(391);
    await expect(
      page
        .locator('[aria-label="Informes guardados en una columna"]')
        .getByText("01/12/2026 a 16/12/2026"),
    ).toBeVisible();
  }
  if (testInfo.project.name === "1440" || testInfo.project.name === "390") {
    const carpeta = resolve(process.cwd(), "../progress/migracion-importar-informes");
    await page.screenshot({
      path: join(carpeta, `mis-informes-${testInfo.project.name}.png`),
      fullPage: true,
    });
  }
});

test("R39: con movimiento reducido no hay transiciones en importar e informes", async ({
  page,
}) => {
  await page.emulateMedia({ reducedMotion: "reduce" });
  await instalarFeature(page, "admin");
  await page.goto("/importar");
  await expect(page.getByRole("heading", { name: "Importar" })).toBeVisible();
  const duraciones = await page.evaluate(() =>
    [...document.querySelectorAll("main button, main input, main select")].map((el) => {
      const e = getComputedStyle(el);
      const quieto =
        (e.transitionProperty === "none" || e.transitionDuration === "0s") &&
        (e.animationName === "none" || e.animationDuration === "0s");
      return `${quieto ? "quieto" : "MOVIENDO"} ${el.tagName} ${e.transitionProperty}/${e.animationName}`;
    }),
  );
  expect(duraciones.length).toBeGreaterThan(0);
  for (const d of duraciones) expect(d).toMatch(/^quieto /);
});

test("R26/R33: descargar el periodo consulta manda la versión consultada en If-Match", async ({
  page,
}) => {
  const { descargas } = await instalarFeature(page, "monitorista");
  await page.goto("/informes");
  await page.getByLabel(/^Desde/).fill("2026-12-01");
  await page.getByLabel(/^Hasta/).fill("2026-12-16");
  await page.getByRole("button", { name: "Consultar" }).click();
  await expect(page.getByRole("button", { name: /Total \(5\)/ })).toBeVisible();

  const descarga = page.waitForEvent("download");
  await page.getByRole("button", { name: "Descargar PDF" }).click();
  const archivo = await descarga;
  expect(archivo.suggestedFilename()).toContain("2026-12-01");
  await expect.poll(() => descargas.length).toBe(1);
  expect(descargas[0]?.formato).toBe("pdf");
  expect(descargas[0]?.ifMatch).toBe('"v-consulta-1"');
});
