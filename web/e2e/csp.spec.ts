// migracion-convivencia-lectura, R10: la web servida por el binario Rust real
// (web/playwright.csp.config.ts) no registra violaciones de CSP
// (`securitypolicyviolation` ni errores de consola) en /entrar, /inicio, /despacho, /viajes,
// el detalle de un viaje y
// /mis-viajes; el nonce del <meta property="csp-nonce"> coincide con el de la
// cabecera Content-Security-Policy y cambia entre respuestas. La API va
// interceptada por Playwright (api-sintetica.ts, de pantalla-inicio) con dos
// overrides propios registrados después: el rol del usuario y el estado de
// fase de R22/R23 (al día y atrasado). Clerk es el stub falso de la 7.
import { expect, test, type Page } from "@playwright/test";

import { instalarApiSintetica, viajesDeOperacion } from "./api-sintetica";

interface ViolacionCsp {
  directiva: string;
  bloqueado: string;
}

declare global {
  interface Window {
    __cspViolaciones?: ViolacionCsp[];
  }
}

/** Instante de hace `minutos`, en RFC 3339 con el desfase de Ciudad de México. */
function haceMinutos(minutos: number): string {
  const fecha = new Date(Date.now() - minutos * 60_000);
  const partes: Record<string, string> = {};
  for (const parte of new Intl.DateTimeFormat("en-CA", {
    timeZone: "America/Mexico_City",
    year: "numeric",
    month: "2-digit",
    day: "2-digit",
    hour: "2-digit",
    minute: "2-digit",
    second: "2-digit",
    hourCycle: "h23",
  }).formatToParts(fecha)) {
    partes[parte.type] = parte.value;
  }
  return `${partes.year}-${partes.month}-${partes.day}T${partes.hour}:${partes.minute}:${partes.second}-06:00`;
}

// Registra antes de cargar la página: violaciones de CSP y errores de consola.
async function vigilarConsola(page: Page): Promise<{ errores: string[] }> {
  const errores: string[] = [];
  await page.addInitScript(() => {
    window.__cspViolaciones = [];
    document.addEventListener("securitypolicyviolation", (evento) => {
      window.__cspViolaciones?.push({
        directiva: evento.violatedDirective,
        bloqueado: evento.blockedURI,
      });
    });
  });
  page.on("console", (mensaje) => {
    if (mensaje.type() === "error" && !/favicon/i.test(mensaje.text())) {
      errores.push(mensaje.text());
    }
  });
  page.on("pageerror", (error) => errores.push(error.message));
  return { errores };
}

async function afirmarSinViolaciones(page: Page, errores: string[]): Promise<void> {
  const violaciones = await page.evaluate(() => window.__cspViolaciones);
  expect(violaciones, "violaciones de CSP en la página").toEqual([]);
  expect(errores, "errores de consola en la página").toEqual([]);
}

/** El nonce del meta de la página: presente y ya sustituido por el binario. */
async function nonceDeLaPagina(page: Page): Promise<string> {
  const meta = page.locator('meta[property="csp-nonce"]');
  await expect(meta).toHaveCount(1);
  const nonce = await meta.evaluate(
    (el) => (el as HTMLMetaElement).nonce || el.getAttribute("nonce") || "",
  );
  expect(nonce, "el nonce del meta no debe venir vacío").not.toBe("");
  expect(nonce).not.toBe("__TRACKER_CSP_NONCE__");
  return nonce;
}

function nonceDeLaCabecera(cabecera: string | undefined): string {
  const encontrado = /'nonce-([^']+)'/.exec(cabecera ?? "");
  return encontrado?.[1] ?? "";
}

/** Usuario de la sesión sintética: monitoreo o cliente, según la pantalla.
 *  Se registra después de `instalarApiSintetica` para prevalecer sobre su
 *  respuesta de `/auth/yo` (las rutas de Playwright corren en orden inverso). */
async function instalarUsuario(page: Page, rol: "monitorista" | "cliente_editor"): Promise<void> {
  await page.route("**/api/v2/auth/yo", async (route) => {
    await route.fulfill({
      status: 200,
      contentType: "application/json",
      body: JSON.stringify({
        usuario:
          rol === "monitorista"
            ? {
                nombre: "Ana Pérez",
                correo: "ana@example.com",
                rol,
                clientes: [],
              }
            : {
                nombre: "Cora Editor",
                correo: "cora@example.com",
                rol,
                clientes: [{ id: 1, nombre: "Transportes del Norte" }],
              },
      }),
    });
  });
}

/** El estado de fase que devuelve `GET /api/v2/fase` en esta prueba.
 *  Registrada después de `instalarApiSintetica` (ver `instalarUsuario`). */
async function instalarFase(
  page: Page,
  fase: {
    escritura_nativa: boolean;
    ultimo_refresco: string | null;
    atrasado: boolean;
  },
): Promise<void> {
  await page.route("**/api/v2/fase", async (route) => {
    await route.fulfill({
      status: 200,
      contentType: "application/json",
      body: JSON.stringify({
        escritura_nativa: fase.escritura_nativa,
        solo_lectura: !fase.escritura_nativa,
        ultimo_refresco: fase.ultimo_refresco,
        atrasado: fase.atrasado,
      }),
    });
  });
}

test.describe("R10: CSP de la web servida por el binario", () => {
  test("el nonce del meta y el de la cabecera coinciden y cambian por respuesta", async ({
    page,
  }) => {
    const { errores } = await vigilarConsola(page);
    await instalarApiSintetica(page);

    const respuesta = await page.goto("/");
    const politica = respuesta?.headers()["content-security-policy"] ?? "";
    expect(politica).toContain("default-src 'self';");
    expect(politica).toContain("frame-ancestors 'none'");

    const nonce = await nonceDeLaPagina(page);
    expect(nonceDeLaCabecera(politica)).toBe(nonce);

    const segunda = await page.request.get("/");
    const nonce2 = nonceDeLaCabecera(segunda.headers()["content-security-policy"]);
    expect(nonce2).not.toBe("");
    expect(nonce2).not.toBe(nonce);

    await afirmarSinViolaciones(page, errores);
  });

  test("/entrar: sin violaciones de CSP ni errores de consola", async ({ page }) => {
    const { errores } = await vigilarConsola(page);
    await instalarApiSintetica(page);

    await page.addInitScript(() => sessionStorage.setItem("sinSesion", "1"));
    await page.goto("/entrar");
    // El stub de Clerk dibuja su formulario; basta que la página cargue.
    await expect(page.getByText("Formulario de Clerk")).toBeVisible();
    await nonceDeLaPagina(page);
    await afirmarSinViolaciones(page, errores);
  });

  test("/inicio (monitoreo): sin violaciones y con la línea de fase al día", async ({
    page,
  }, testInfo) => {
    const { errores } = await vigilarConsola(page);
    await instalarApiSintetica(page);
    await instalarUsuario(page, "monitorista");
    await instalarFase(page, {
      escritura_nativa: false,
      ultimo_refresco: haceMinutos(3),
      atrasado: false,
    });

    await page.goto("/inicio");
    await expect(page.getByRole("heading", { level: 1 })).toBeVisible();
    await expect(
      page.getByText(
        /Solo lectura\. Datos (?:de las|del \d+ de \w+ a las) \d{2}:\d{2} \(hace [34] min\)\./,
      ),
    ).toBeVisible();
    await nonceDeLaPagina(page);
    await afirmarSinViolaciones(page, errores);

    await page.screenshot({
      path: `${testInfo.outputDir}/csp-inicio-${testInfo.project.name}.png`,
      fullPage: false,
    });
  });

  test("/inicio (monitoreo): línea de fase atrasada", async ({ page }) => {
    const { errores } = await vigilarConsola(page);
    await instalarApiSintetica(page);
    await instalarUsuario(page, "monitorista");
    await instalarFase(page, {
      escritura_nativa: false,
      ultimo_refresco: haceMinutos(33),
      atrasado: true,
    });

    await page.goto("/inicio");
    await expect(page.getByRole("heading", { level: 1 })).toBeVisible();
    await expect(
      page.getByText(
        /Los datos tienen atraso: la última copia es (?:de las|del \d+ de \w+ a las) \d{2}:\d{2} \(hace 3[34] min\)\./,
      ),
    ).toBeVisible();
    await afirmarSinViolaciones(page, errores);
  });

  for (const [ruta, region] of [
    ["/despacho", "Viaje seleccionado"],
    ["/viajes", "Listado de viajes"],
  ] as const) {
    test(
      ruta + " muestra el folio y la fase de lectura sin violaciones de CSP",
      async ({ page }) => {
        const { errores } = await vigilarConsola(page);
        await instalarApiSintetica(page);
        await page.goto(ruta);
        await expect(page.getByRole("region", { name: region })).toContainText("TN-48291");
        await expect(page.locator('[data-slot="estado-datos"] p')).toContainText(
          "Solo lectura. Datos",
        );
        await nonceDeLaPagina(page);
        await afirmarSinViolaciones(page, errores);
      },
    );
  }

  test("R10 R22 el detalle permite cambiar de tramo en modo lectura sin violaciones de CSP", async ({
    page,
  }) => {
    const { errores } = await vigilarConsola(page);
    await instalarApiSintetica(page);
    await page.goto("/viajes/101?tramo=2");
    await expect(page.getByRole("heading", { name: "Viaje TN-48291", level: 1 })).toBeVisible();
    await expect(page.locator('[data-slot="estado-datos"] p')).toContainText("Solo lectura. Datos");
    await expect(page.getByRole("button", { name: "Tramo 2" })).toHaveAttribute(
      "aria-pressed",
      "true",
    );
    const primero = page.getByRole("button", { name: "Tramo 1" });
    await primero.click();
    await expect(primero).toHaveAttribute("aria-pressed", "true");
    await expect(page).toHaveURL(/\/viajes\/101\?tramo=1$/);
    await nonceDeLaPagina(page);
    await afirmarSinViolaciones(page, errores);
  });

  test("/mis-viajes (cliente): sin violaciones y sin desborde horizontal", async ({ page }) => {
    const { errores } = await vigilarConsola(page);
    await instalarApiSintetica(page, {
      viajes: viajesDeOperacion().filter((viaje) => viaje.cliente_id === 1),
    });
    await instalarUsuario(page, "cliente_editor");
    await instalarFase(page, {
      escritura_nativa: false,
      ultimo_refresco: haceMinutos(3),
      atrasado: false,
    });

    await page.goto("/mis-viajes");
    await expect(page.getByRole("heading", { level: 1, name: "Mis viajes" })).toBeVisible();
    await expect(page.locator('[data-slot="estado-datos"] p')).toContainText("Solo lectura. Datos");
    const resumen = page.getByRole("region", { name: "Resumen del viaje" });
    await expect(resumen).toContainText("TN-48291");
    const tramo = page.getByRole("button", { name: "Tramo 1" });
    await tramo.click();
    await expect(tramo).toHaveAttribute("aria-pressed", "true");
    await page.getByRole("button", { name: /TN-48311/ }).click();
    await expect(resumen).toContainText("TN-48311");
    await expect(page.getByRole("main")).not.toContainText(/GEO-0|TN-48305|Ir a monitoreo/);
    await nonceDeLaPagina(page);
    await afirmarSinViolaciones(page, errores);

    const desborde = await page.evaluate(
      () => document.documentElement.scrollWidth - window.innerWidth,
    );
    expect(desborde).toBeLessThanOrEqual(1);
  });
});

test("R22 R23: la copia larga cabe entre la navegación y el encabezado sin mover el contenido", async ({
  page,
}) => {
  const { errores } = await vigilarConsola(page);
  await instalarApiSintetica(page);
  let continuar!: () => void;
  const pausa = new Promise<void>((resolver) => {
    continuar = resolver;
  });
  await page.route("**/api/v2/fase", async (ruta) => {
    await pausa;
    await ruta.fulfill({
      json: {
        escritura_nativa: false,
        solo_lectura: true,
        ultimo_refresco: "2024-09-25T15:42:00-06:00",
        atrasado: true,
      },
    });
  });
  await page.goto("/inicio");
  const linea = page.locator('[data-slot="estado-datos"]');
  const titulo = page.getByRole("heading", { level: 1 });
  await expect(titulo).toBeVisible();
  await expect(linea).toHaveText("");
  await page.evaluate(() => document.fonts.ready.then(() => true));
  const antes = await titulo.evaluate((el) => el.getBoundingClientRect().top);
  continuar();
  await expect(linea.locator("p")).toContainText("del 25 de septiembre a las 15:42");
  const caja = await linea.evaluate((el) => {
    const r = el.getBoundingClientRect();
    return {
      borde: r.bottom,
      sobra: el.scrollWidth - el.clientWidth,
      alto: el.scrollHeight - el.clientHeight,
    };
  });
  const despues = await titulo.evaluate((el) => el.getBoundingClientRect().top);
  expect(caja.sobra).toBeLessThanOrEqual(1);
  expect(caja.alto).toBeLessThanOrEqual(1);
  expect(caja.borde).toBeLessThanOrEqual(despues);
  expect(Math.abs(despues - antes), "el aviso debe reservar su altura").toBeLessThanOrEqual(1);
  await afirmarSinViolaciones(page, errores);
});

test("R23: el reintento recupera el aviso sin copia y mantiene la navegación", async ({ page }) => {
  await instalarApiSintetica(page);
  await instalarFase(page, { escritura_nativa: false, ultimo_refresco: null, atrasado: true });
  await page.route(
    "**/api/v2/fase",
    (ruta) =>
      ruta.fulfill({
        status: 503,
        json: { error: { code: "base_no_disponible", message: "No disponible" } },
      }),
    { times: 1 },
  );
  await page.goto("/inicio");
  const linea = page.locator('[data-slot="estado-datos"]');
  const boton = linea.getByRole("button", { name: "Reintentar" });
  await expect(boton).toBeVisible();
  const caja = await boton.boundingBox();
  expect(caja?.height).toBeGreaterThanOrEqual(44);
  expect(caja?.width).toBeGreaterThanOrEqual(44);
  await boton.click();
  await expect(linea.locator("p")).toContainText("Todavía no hay una copia");
  await expect(page.getByRole("navigation", { name: "Navegación principal" })).toBeVisible();
  await expect(boton).toHaveCount(0);
});
