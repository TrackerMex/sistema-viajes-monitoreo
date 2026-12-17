// migracion-importar-informes (16, encargo 3h): estados que faltaban en
// las capturas — sin filas tras validar, sin informes guardados, cargando,
// error de red, sin permiso y confirmación de importar. Mismo arnés que
// importar-informes.spec.ts, con variantes por opciones.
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

interface OpcionesFeature {
  previaSinNuevas?: boolean;
  informesVacios?: boolean;
  demorarPeriodoMs?: number;
  fallarPeriodo?: () => boolean;
}

async function instalarFeature(page: Page, rol: string, opciones: OpcionesFeature = {}) {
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
    if (ruta === "/api/v2/importaciones/vistas-previas" && route.request().method() === "POST") {
      if (opciones.previaSinNuevas) {
        return responder(200, {
          lote_id: 8,
          version: "v8",
          hoja: "Hoja1",
          filas: [
            {
              numero: 2,
              estado: "omitida",
              valores: {},
              diagnosticos: [],
            },
          ],
          diagnosticos: [],
          totales: {
            seleccionadas: 3,
            nuevas: 0,
            omitidas: 3,
            con_errores: 0,
            avisos: 0,
            fuera_de_fecha: 0,
            viajes: 0,
          },
        });
      }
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
    }
    if (ruta.includes("/confirmaciones"))
      return responder(200, {
        viajes_creados: 1,
        viajes_afectados: 2,
        tramos_creados: 3,
        desde: "2026-12-16",
        hasta: "2026-12-17",
      });
    if (ruta === "/api/v2/viajes" && url.searchParams.has("vista_informe")) {
      if (opciones.demorarPeriodoMs) {
        await new Promise((resolve) => setTimeout(resolve, opciones.demorarPeriodoMs));
      }
      if (opciones.fallarPeriodo?.()) {
        return responder(503, {
          error: { code: "base_no_disponible", message: "La base no está disponible." },
        });
      }
      return responder(200, PERIODO_OK);
    }
    if (ruta === "/api/v2/informes" && route.request().method() === "GET") {
      if (opciones.informesVacios) {
        return responder(200, { informes: [], total: 0, pagina: 1, limite: 25 });
      }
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
    }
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

async function capturar(page: Page, testInfo: { project: { name: string } }, nombre: string) {
  // Se espera a que terminen las transiciones (avisos, skeleton) antes de
  // fotografiar: nada a medio color ni a medio entrar.
  await page.waitForTimeout(600);
  if (testInfo.project.name === "1440" || testInfo.project.name === "390") {
    const carpeta = resolve(process.cwd(), "../progress/migracion-importar-informes");
    mkdirSync(carpeta, { recursive: true });
    await page.screenshot({
      path: join(carpeta, `${nombre}-${testInfo.project.name}.png`),
      fullPage: true,
    });
  }
}

test("R29: sin filas nuevas tras validar se dice y se captura", async ({ page }, testInfo) => {
  await instalarFeature(page, "admin", { previaSinNuevas: true });
  await page.goto("/importar");
  await page.locator('input[type="file"]').setInputFiles({
    name: "programacion.xlsx",
    mimeType: "application/vnd.openxmlformats-officedocument.spreadsheetml.sheet",
    buffer: Buffer.from("libro de prueba"),
  });
  await page.getByRole("button", { name: "Validar archivo" }).click();
  await expect(page.getByText("No hay tramos nuevos por importar.")).toBeVisible();
  await capturar(page, testInfo, "importar-sin-filas");
});

test("R30: sin informes guardados se dice y se captura", async ({ page }, testInfo) => {
  await instalarFeature(page, "monitorista", { informesVacios: true });
  await page.goto("/informes");
  await expect(page.getByText("No hay informes guardados.")).toBeVisible();
  await capturar(page, testInfo, "informes-sin-guardados");
});

test("R33: mientras consulta se ve el esqueleto y luego los indicadores", async ({
  page,
}, testInfo) => {
  await instalarFeature(page, "monitorista", { demorarPeriodoMs: 2_500 });
  await page.goto("/informes");
  await page.getByLabel(/^Desde/).fill("2026-12-01");
  await page.getByLabel(/^Hasta/).fill("2026-12-16");
  await page.getByRole("button", { name: "Consultar" }).click();
  await expect(page.locator('[aria-busy="true"]').first()).toBeVisible();
  await capturar(page, testInfo, "informes-cargando");
  await expect(page.getByRole("button", { name: /Total \(5\)/ })).toBeVisible();
});

test("R34: error de red al consultar, Reintentar recupera", async ({ page }, testInfo) => {
  let fallar = true;
  await instalarFeature(page, "monitorista", { fallarPeriodo: () => fallar });
  await page.goto("/informes");
  await page.getByLabel(/^Desde/).fill("2026-12-01");
  await page.getByLabel(/^Hasta/).fill("2026-12-16");
  await page.getByRole("button", { name: "Consultar" }).click();
  await expect(page.getByRole("button", { name: "Reintentar" })).toBeVisible();
  await capturar(page, testInfo, "informes-error-red");
  fallar = false;
  await page.getByRole("button", { name: "Reintentar" }).click();
  await expect(page.getByRole("button", { name: /Total \(5\)/ })).toBeVisible();
});

test("R36: sin permiso en Importar se dice y se captura", async ({ page }, testInfo) => {
  await instalarFeature(page, "monitorista");
  await page.goto("/importar");
  await expect(page.getByText(/No tienes permiso/)).toBeVisible();
  await capturar(page, testInfo, "importar-sin-permiso");
});

test("R15/R29: el diálogo de confirmación se ve antes de aplicar y se captura", async ({
  page,
}, testInfo) => {
  await instalarFeature(page, "admin");
  await page.goto("/importar");
  await page.locator('input[type="file"]').setInputFiles({
    name: "programacion.xlsx",
    mimeType: "application/vnd.openxmlformats-officedocument.spreadsheetml.sheet",
    buffer: Buffer.from("libro de prueba"),
  });
  await page.getByRole("button", { name: "Validar archivo" }).click();
  await expect(page.getByText("Tramos nuevos", { exact: true })).toBeVisible();
  await page.getByRole("button", { name: "Confirmar importación" }).click();
  await expect(page.getByRole("dialog")).toBeVisible();
  await capturar(page, testInfo, "importar-confirmar");
  await page.keyboard.press("Escape");
  await expect(page.getByRole("dialog")).toBeHidden();
});

test("R9/R30: la etiqueta de las tarjetas solo existe bajo 768 px", async ({ page }, testInfo) => {
  await instalarFeature(page, "monitorista");
  await page.goto("/informes");
  await page.getByLabel(/^Desde/).fill("2026-12-01");
  await page.getByLabel(/^Hasta/).fill("2026-12-16");
  await page.getByRole("button", { name: "Consultar" }).click();
  await expect(page.getByRole("button", { name: /Total \(5\)/ })).toBeVisible();
  await page.waitForTimeout(600);
  const contenido = await page.evaluate(() => {
    const td = document.querySelector('td[data-etiqueta="Ruta"]');
    return td ? getComputedStyle(td, "::before").content : "sin-td";
  });
  if (testInfo.project.name === "390") {
    expect(contenido).toContain("Ruta");
  } else {
    expect(contenido).toBe("none");
  }
});

test("R37 (3j): ningún dato corto se parte por dentro y las tarjetas llevan el mismo borde", async ({
  page,
}, testInfo) => {
  await instalarFeature(page, "monitorista");
  await page.goto("/informes");
  await page.getByLabel(/^Desde/).fill("2026-12-01");
  await page.getByLabel(/^Hasta/).fill("2026-12-16");
  await page.getByRole("button", { name: "Consultar" }).click();
  await expect(page.getByRole("button", { name: /Total \(5\)/ })).toBeVisible();
  await page.waitForTimeout(600);

  // Por carácter: si un dato corto (fecha, hora, número, folio, estado)
  // ocupa dos líneas, su Range tiene rectángulos en dos tops distintos.
  const partidos = await page.evaluate(() => {
    const problemas: string[] = [];
    const lineasDe = (nodo: Node, desde: number, hasta: number) => {
      const tramo = document.createRange();
      tramo.setStart(nodo, desde);
      tramo.setEnd(nodo, hasta);
      return new Set([...tramo.getClientRects()].map((r) => Math.round(r.top))).size;
    };
    const celdas = document.querySelectorAll("table tbody td, table tbody dd");
    for (const celda of celdas) {
      const walker = document.createTreeWalker(celda, NodeFilter.SHOW_TEXT);
      for (let nodo = walker.nextNode(); nodo; nodo = walker.nextNode()) {
        const texto = nodo.textContent ?? "";
        for (const { 0: token, index } of texto.matchAll(/\S+/g)) {
          // Dato corto: cabe entero en su celda o no es dato (una frase
          // larga sí puede partirse, pero por los espacios, no por dentro
          // de cada palabra corta que la compone).
          if (token.length <= 20 && lineasDe(nodo, index, index + token.length) > 1) {
            problemas.push(`${celda.textContent?.trim() ?? ""} :: ${token}`);
          }
        }
      }
    }
    return problemas;
  });
  expect(partidos, "datos cortos partidos por dentro").toEqual([]);

  if (testInfo.project.name === "390") {
    const bordes = await page.evaluate(() => {
      const filas = [
        ...document.querySelectorAll('table[aria-label="Detalle del informe ejecutivo"] tbody tr'),
      ];
      return filas.map((fila) => {
        const estilo = getComputedStyle(fila);
        return `${estilo.borderTopWidth}/${estilo.borderBottomWidth}`;
      });
    });
    expect(bordes.length).toBeGreaterThan(1);
    expect(new Set(bordes).size, "la primera y la última tarjeta llevan el mismo borde").toBe(1);
  }
});
