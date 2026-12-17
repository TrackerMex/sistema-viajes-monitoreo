// enlace-publico-seguimiento (19, parte 4, R7–R10, R15–R18): la vista
// pública en /s/<token> sin sesión: solo sale `GET /api/v2/s/<token>` (sin
// Clerk, sin fase y sin Authorization) y cada estado dice qué pasó. Las
// respuestas se instalan aquí con `page.route`, sin tocar la API sintética.
import AxeBuilder from "@axe-core/playwright";
import { expect, test } from "@playwright/test";

const TOKEN = "aBcD0123".repeat(5) + "xYz";

const VIAJE_PUBLICO = {
  folio: "TN-48340",
  economico: "101",
  estado: "en_curso",
  con_retraso: true,
  mostrar_mapa: true,
  tramo_en_curso: 1,
  operador: "Juan Pérez",
  tramos: [
    {
      tramo_numero: 1,
      ruta: "León → Querétaro",
      origen: "Patio León",
      lugar_carga: "Planta Silao",
      destino: "Patio Querétaro",
      horarios: {
        salida_patio: "2026-12-16T08:40:00-06:00",
        cita_carga: "2026-12-16T09:00:00-06:00",
        salida_carga: "2026-12-16T10:00:00-06:00",
        descarga_programada: "2026-12-16T18:00:00-06:00",
        salida_patio_real: "2026-12-16T08:52:00-06:00",
        cita_carga_real: null,
        salida_carga_real: null,
        descarga_real: null,
        requiere_regreso_origen: false,
        regreso_origen_programado: null,
        regreso_origen_real: null,
        diferencia_descarga_minutos: null,
      },
    },
  ],
};

test("R7/R10/R18: la vista pública carga solo su ruta, sin sesión ni Authorization", async ({
  page,
}, testInfo) => {
  const peticionesApi: Array<{ metodo: string; ruta: string; autorizacion: string | undefined }> =
    [];
  const peticionesClerk: string[] = [];
  page.on("request", (peticion) => {
    const url = new URL(peticion.url());
    if (url.pathname.includes("con-clerk") || url.pathname.includes("@clerk"))
      peticionesClerk.push(url.pathname);
    if (url.pathname.startsWith("/api/v2/"))
      peticionesApi.push({
        metodo: peticion.method(),
        ruta: url.pathname,
        autorizacion: peticion.headers()["authorization"],
      });
  });
  await page.route("**/api/v2/s/**", async (route) => {
    await route.fulfill({
      status: 200,
      contentType: "application/json",
      body: JSON.stringify(VIAJE_PUBLICO),
    });
  });

  await page.goto(`/s/${TOKEN}`);

  await expect(page.getByRole("heading", { name: /Patio León → Patio Querétaro/ })).toBeVisible();
  await expect(page.getByText(/TN-48340 · 101/)).toBeVisible();
  await expect(page.getByText("Juan Pérez")).toBeVisible();
  await expect(page.getByText("Cita")).toBeVisible();
  await expect(page.getByText("El mapa en vivo todavía no está disponible.")).toBeVisible();
  await expect(page.getByText("Programado vs. real")).toBeVisible();
  await expect(page).toHaveTitle("Seguimiento del viaje");
  await expect(page.locator('meta[name="robots"]')).toHaveAttribute("content", "noindex, nofollow");
  await expect(page.locator('meta[name="referrer"]')).toHaveAttribute("content", "no-referrer");

  // En desarrollo el efecto puede montar dos veces: todas son ese GET, ninguna otra ruta.
  expect(peticionesApi.length).toBeGreaterThan(0);
  for (const peticion of peticionesApi) {
    expect(peticion).toEqual({
      metodo: "GET",
      ruta: `/api/v2/s/${TOKEN}`,
      autorizacion: undefined,
    });
  }

  // Correccion-4/H1: en la ruta pública no baja el paquete de Clerk.
  expect(peticionesClerk).toEqual([]);

  // R10 (tras la revisión): a 390 px la versión apilada queda dentro de la
  // pantalla sin desplazamiento lateral; en anchos mayores la tabla clásica
  // se lee completa desplazándola dentro de su tarjeta (correccion-4/H2).
  if (testInfo.project.name === "390") {
    const dentroDePantalla = await page.evaluate(() => {
      const ancho = window.innerWidth;
      const apilada = document.querySelector(
        '[aria-label="Programado, real y diferencia por hito"]',
      );
      if (!apilada) return false;
      const caja = apilada.getBoundingClientRect();
      return caja.right <= ancho + 1 && caja.left >= -1 && caja.width > 0;
    });
    expect(dentroDePantalla).toBe(true);
  } else {
    const ultimaColumnaAlcanzable = await page.evaluate(() => {
      const tabla = document.querySelector('table[aria-label="Horarios por hito"]');
      if (!tabla) return false;
      let contenedor: HTMLElement | null = tabla.parentElement;
      while (contenedor && getComputedStyle(contenedor).overflowX !== "auto") {
        contenedor = contenedor.parentElement;
      }
      if (!contenedor) return false;
      contenedor.scrollLeft = contenedor.scrollWidth;
      const celdas = tabla.querySelectorAll("th, td");
      const ultima = celdas[celdas.length - 1]?.getBoundingClientRect();
      const caja = contenedor.getBoundingClientRect();
      return Boolean(ultima && ultima.right <= caja.right + 1);
    });
    expect(ultimaColumnaAlcanzable).toBe(true);
  }

  const resultados = await new AxeBuilder({ page }).include("main").analyze();
  expect(resultados.violations).toEqual([]);
  expect(
    await page.evaluate(() => document.documentElement.scrollWidth - window.innerWidth),
  ).toBeLessThanOrEqual(1);
});

test("R10: a 390 px programado, real y diferencia se ven apilados dentro de la pantalla, sin desplazar hacia los lados", async ({
  page,
}, testInfo) => {
  if (testInfo.project.name !== "390") {
    test.skip(true, "la versión apilada se mide a 390 px");
  }
  await page.route("**/api/v2/s/**", async (route) => {
    await route.fulfill({
      status: 200,
      contentType: "application/json",
      body: JSON.stringify(VIAJE_PUBLICO),
    });
  });
  await page.goto(`/s/${TOKEN}`);
  await expect(page.getByText("Programado vs. real")).toBeVisible();
  const medicion = await page.evaluate(() => {
    const ancho = window.innerWidth;
    const apilada = document.querySelector('[aria-label="Programado, real y diferencia por hito"]');
    const tabla = document.querySelector('table[aria-label="Horarios por hito"]');
    const cajaApilada = apilada?.getBoundingClientRect();
    const visible = (el: Element | null | undefined) => {
      if (!el) return false;
      const rect = el.getBoundingClientRect();
      const estilo = getComputedStyle(el);
      return rect.width > 0 && estilo.display !== "none" && estilo.visibility !== "hidden";
    };
    const hitos = apilada
      ? [...apilada.querySelectorAll("li")].map((li) => li.getBoundingClientRect())
      : [];
    return {
      ancho,
      apiladaVisible: visible(apilada),
      tablaVisible: visible(tabla),
      desbordePagina: document.documentElement.scrollWidth - ancho,
      fueraDePantalla: [...(cajaApilada ? [cajaApilada] : []), ...hitos].filter(
        (rect) => rect.right > ancho + 1 || rect.left < -1,
      ).length,
      etiquetas: apilada
        ? [...apilada.querySelectorAll("dt")].map((dt) => dt.textContent?.trim())
        : [],
    };
  });
  // La versión apilada es la visible a 390 px; la tabla clásica queda oculta.
  expect(medicion.apiladaVisible).toBe(true);
  expect(medicion.tablaVisible).toBe(false);
  expect(medicion.desbordePagina).toBeLessThanOrEqual(1);
  expect(medicion.fueraDePantalla).toBe(0);
  // La relación encabezado→valor se conserva en la versión apilada.
  expect(medicion.etiquetas).toContain("Programado");
  expect(medicion.etiquetas).toContain("Real");
  expect(medicion.etiquetas).toContain("Diferencia");
});

test("R17: capturas de la vista pública a 1440 y 390 px", async ({ page }, testInfo) => {
  if (testInfo.project.name !== "1440" && testInfo.project.name !== "390") {
    test.skip(true, "solo en los anchos de referencia");
  }
  await page.route("**/api/v2/s/**", async (route) => {
    await route.fulfill({
      status: 200,
      contentType: "application/json",
      body: JSON.stringify(VIAJE_PUBLICO),
    });
  });
  await page.goto(`/s/${TOKEN}`);
  await expect(page.getByText("Programado vs. real")).toBeVisible();
  await page.screenshot({
    path: `../progress/enlace-publico-seguimiento/enlace-publico-${testInfo.project.name}.png`,
    fullPage: true,
  });
});

test("R8/R16: el 404 muestra el Vacio de enlace vencido", async ({ page }) => {
  await page.route("**/api/v2/s/**", async (route) => {
    await route.fulfill({
      status: 404,
      contentType: "application/json",
      body: JSON.stringify({
        error: { code: "no_encontrado", message: "Este enlace venció o no está disponible." },
      }),
    });
  });
  await page.goto(`/s/${TOKEN}`);
  await expect(page.getByText("Este enlace venció o no está disponible.")).toBeVisible();
  await expect(page.getByRole("heading", { level: 1 })).toBeVisible();
});

test("R9/R16: el 429 dice cuánto esperar y «Reintentar» se habilita al terminar la espera", async ({
  page,
}) => {
  let peticiones = 0;
  await page.route("**/api/v2/s/**", async (route) => {
    peticiones++;
    await route.fulfill({
      status: 429,
      contentType: "application/json",
      headers: { "Retry-After": "2" },
      body: JSON.stringify({
        error: { code: "limite", message: "Espera un minuto y vuelve a intentarlo." },
      }),
    });
  });
  await page.goto(`/s/${TOKEN}`);
  await expect(page.getByText(/Espera un minuto y vuelve a intentarlo\./)).toBeVisible();
  await expect(page.getByRole("heading", { level: 1 })).toBeVisible();
  const boton = page.getByRole("button", { name: /Reintentar en \d+ s/ });
  await expect(boton).toBeVisible();
  await expect(boton).toBeDisabled();
  const antesDelClic = peticiones;
  await boton.click({ force: true });
  // En desarrollo el efecto monta dos veces y la petición inicial se duplica;
  // lo que no debe pasar es una más por el clic con el botón deshabilitado.
  expect(peticiones).toBe(antesDelClic);
  await expect(page.getByRole("button", { name: "Reintentar" })).toBeEnabled();
});

test("correccion-4/H3: un token con formato inválido muestra el aviso del 404 sin llamar a la API", async ({
  page,
}) => {
  let peticiones = 0;
  page.on("request", (peticion) => {
    if (new URL(peticion.url()).pathname.startsWith("/api/v2/")) peticiones++;
  });
  await page.route("**/api/v2/s/**", async (route) => {
    peticiones++;
    await route.fulfill({ status: 200, contentType: "application/json", body: "{}" });
  });
  await page.goto(`/s/abc`);
  await expect(page.getByText("Este enlace venció o no está disponible.")).toBeVisible();
  expect(peticiones).toBe(0);
});

test("R16: la caída de red ofrece reintentar", async ({ page }) => {
  await page.route("**/api/v2/s/**", async (route) => {
    await route.abort("failed");
  });
  await page.goto(`/s/${TOKEN}`);
  await expect(page.getByText(/No se pudo cargar el seguimiento/)).toBeVisible();
  await expect(page.getByRole("button", { name: "Reintentar" })).toBeVisible();
  await expect(page.getByRole("heading", { level: 1 })).toBeVisible();
});

test("detalles-4/3: con diagonal final también abre la vista pública sin sesión ni Clerk", async ({
  page,
}) => {
  const peticionesClerk: string[] = [];
  page.on("request", (peticion) => {
    const url = new URL(peticion.url());
    if (url.pathname.includes("con-clerk") || url.pathname.includes("@clerk"))
      peticionesClerk.push(url.pathname);
  });
  await page.route("**/api/v2/s/**", async (route) => {
    await route.fulfill({
      status: 200,
      contentType: "application/json",
      body: JSON.stringify(VIAJE_PUBLICO),
    });
  });
  await page.goto(`/s/${TOKEN}/`);
  await expect(page.getByText(/TN-48340 · 101/)).toBeVisible();
  await expect(page.getByText("Programado vs. real")).toBeVisible();
  expect(peticionesClerk).toEqual([]);
});

const VIAJE_DE_DOS_TRAMOS = {
  ...VIAJE_PUBLICO,
  tramos: [
    VIAJE_PUBLICO.tramos[0],
    {
      ...VIAJE_PUBLICO.tramos[0],
      tramo_numero: 2,
      ruta: "Querétaro → Toluca",
      origen: "Patio Querétaro",
      lugar_carga: "Planta Celaya",
      destino: "Bodega Toluca",
      horarios: {
        ...VIAJE_PUBLICO.tramos[0].horarios,
        cita_carga: "2026-12-16T15:30:00-06:00",
        salida_patio_real: null,
      },
    },
  ],
};

test("R15/R17: los objetivos de la vista pública miden al menos 44 × 44, con pestañas de tramo", async ({
  page,
}, testInfo) => {
  await page.route("**/api/v2/s/**", async (route) => {
    await route.fulfill({
      status: 200,
      contentType: "application/json",
      body: JSON.stringify(VIAJE_DE_DOS_TRAMOS),
    });
  });
  await page.goto(`/s/${TOKEN}`);
  await expect(page.getByText("Programado vs. real")).toBeVisible();
  for (const nombre of ["Tramo 1", "Tramo 2"]) {
    const caja = await page.getByRole("button", { name: nombre }).boundingBox();
    expect(caja, nombre).toBeTruthy();
    expect(caja!.width, nombre).toBeGreaterThanOrEqual(44);
    expect(caja!.height, nombre).toBeGreaterThanOrEqual(44);
  }
  // Al alternar de tramo, la pestaña sigue siendo el objetivo medido.
  await page.getByRole("button", { name: "Tramo 2" }).click();
  // La versión apilada (R10) también trae el lugar: a 390 px se ve la apilada
  // y en los demás anchos, la tabla.
  if (testInfo.project.name === "390") {
    await expect(
      page
        .locator('[aria-label="Programado, real y diferencia por hito"]')
        .getByText("Bodega Toluca", { exact: true }),
    ).toBeVisible();
  } else {
    await expect(
      page.locator('table[aria-label="Horarios por hito"]').getByText("Bodega Toluca", {
        exact: true,
      }),
    ).toBeVisible();
  }
});

test("R15: el foco con teclado se ve de 2 px en acento en la vista pública", async ({ page }) => {
  await page.route("**/api/v2/s/**", async (route) => {
    await route.fulfill({
      status: 200,
      contentType: "application/json",
      body: JSON.stringify(VIAJE_DE_DOS_TRAMOS),
    });
  });
  await page.goto(`/s/${TOKEN}`);
  await expect(page.getByText("Programado vs. real")).toBeVisible();
  await page.getByRole("button", { name: "Tramo 1" }).focus();
  await page.keyboard.press("Tab");
  await page.keyboard.press("Shift+Tab");
  const obtenerEstilo = () =>
    page.evaluate(() => {
      const el = document.activeElement as HTMLElement;
      const e = getComputedStyle(el);
      const sonda = document.createElement("span");
      sonda.style.color = "var(--color-acento)";
      document.body.appendChild(sonda);
      const acento = getComputedStyle(sonda).color;
      sonda.remove();
      return {
        ancho: e.outlineWidth,
        estilo: e.outlineStyle,
        color: e.outlineColor,
        acento,
        rol: el.getAttribute("role"),
        nombre: el.textContent?.trim(),
      };
    });
  const estilo = await obtenerEstilo();
  expect(estilo.nombre).toContain("Tramo 1");
  expect(estilo.ancho).toBe("2px");
  expect(estilo.estilo).toBe("solid");
  // El color del contorno puede venir animándose al recibir el foco.
  await expect.poll(async () => (await obtenerEstilo()).color).toBe(estilo.acento);
});

test("R15: con prefers-reduced-motion no hay transiciones en la vista pública", async ({
  page,
}) => {
  await page.emulateMedia({ reducedMotion: "reduce" });
  await page.route("**/api/v2/s/**", async (route) => {
    await route.fulfill({
      status: 200,
      contentType: "application/json",
      body: JSON.stringify(VIAJE_DE_DOS_TRAMOS),
    });
  });
  await page.goto(`/s/${TOKEN}`);
  await expect(page.getByText("Programado vs. real")).toBeVisible();
  const duraciones = await page.evaluate(() => {
    const els = [
      ...document.querySelectorAll('[role="tablist"] button, [aria-pressed]'),
      ...document.querySelectorAll("table *"),
    ];
    // Sin movimiento: la propiedad queda en `none` (motion-reduce) o la
    // duración calculada es 0; la duración sola no basta, porque con la
    // propiedad en `none` el navegador conserva el valor declarado.
    return els.map((el) => {
      const e = getComputedStyle(el);
      const quieto =
        (e.transitionProperty === "none" || e.transitionDuration === "0s") &&
        (e.animationName === "none" || e.animationDuration === "0s");
      return `${quieto ? "quieto" : "MOVIENDO"} ${el.tagName}[${el.getAttribute("role") ?? ""}] "${(el.textContent ?? "").trim().slice(0, 30)}" ${e.transitionProperty}/${e.animationName} ${e.transitionDuration}/${e.animationDuration}`;
    });
  });
  expect(duraciones.length).toBeGreaterThan(0);
  for (const duracion of duraciones) {
    expect(duracion).toMatch(/^quieto /);
  }
});

test("R18: la lista de peticiones a la API es exactamente la de la vista pública", async ({
  page,
}) => {
  const rutas: string[] = [];
  page.on("request", (peticion) => {
    const url = new URL(peticion.url());
    if (url.pathname.startsWith("/api/v2/")) rutas.push(`${peticion.method()} ${url.pathname}`);
  });
  await page.route("**/api/v2/s/**", async (route) => {
    await route.fulfill({
      status: 200,
      contentType: "application/json",
      body: JSON.stringify(VIAJE_PUBLICO),
    });
  });
  await page.goto(`/s/${TOKEN}`);
  await expect(page.getByText("Programado vs. real")).toBeVisible();
  // Sin fase, sin sesión y sin ninguna otra ruta: el conjunto exacto de
  // rutas pedidas es solo la pública (en desarrollo puede repetirse).
  expect([...new Set(rutas)]).toEqual([`GET /api/v2/s/${TOKEN}`]);
});

test("E: el encabezado enfocado tras reintentar lleva el contorno de 2 px en acento", async ({
  page,
}) => {
  let caida = true;
  await page.route("**/api/v2/s/**", async (route) => {
    if (caida) {
      await route.abort("failed");
      return;
    }
    await route.fulfill({
      status: 200,
      contentType: "application/json",
      body: JSON.stringify(VIAJE_PUBLICO),
    });
  });
  await page.goto(`/s/${TOKEN}`);
  await expect(page.getByText(/No se pudo cargar el seguimiento/)).toBeVisible();
  caida = false;
  const reintentar = page.getByRole("button", { name: "Reintentar" });
  await reintentar.focus();
  // Por teclado: el foco programático del encabezado solo se pinta con :focus-visible.
  await page.keyboard.press("Enter");
  const encabezado = page.getByRole("heading", { level: 1 });
  await expect(encabezado).toBeFocused();
  const estilo = await page.evaluate(() => {
    const el = document.activeElement as HTMLElement;
    const e = getComputedStyle(el);
    const sonda = document.createElement("span");
    sonda.style.color = "var(--color-acento)";
    document.body.appendChild(sonda);
    const acento = getComputedStyle(sonda).color;
    sonda.remove();
    return { ancho: e.outlineWidth, estilo: e.outlineStyle, color: e.outlineColor, acento };
  });
  expect(estilo.ancho).toBe("2px");
  expect(estilo.estilo).toBe("solid");
  // El color del contorno puede venir animándose al recibir el foco.
  await expect
    .poll(async () =>
      page.evaluate(() => getComputedStyle(document.activeElement as HTMLElement).outlineColor),
    )
    .toBe(estilo.acento);
});

test("R12 (20, 4d/7): con `mapa` el enlace dibuja el mapa sin velocidad, rumbo ni detenido aunque la respuesta los trajera", async ({
  page,
}) => {
  await page.route("https://tiles.openfreemap.org/**", async (route) => {
    await route.fulfill({
      status: 200,
      contentType: "application/json",
      body: JSON.stringify({
        version: 8,
        sources: {},
        layers: [{ id: "fondo", type: "background", paint: { "background-color": "#f4f4f5" } }],
      }),
    });
  });
  await page.route("**/api/v2/s/**", async (route) => {
    await route.fulfill({
      status: 200,
      contentType: "application/json",
      body: JSON.stringify({
        ...VIAJE_PUBLICO,
        mapa: {
          geocodificado: true,
          aviso_ruta: null,
          gps: {
            lat: 21.1236,
            lng: -101.6821,
            ts: new Date(Date.now() - 5 * 60_000).toISOString(),
            velocidad: 88,
            rumbo: 200,
            detenido: true,
          },
          eta: new Date(Date.now() + 2 * 60 * 60_000).toISOString(),
          km_restantes: 184.2,
          avance_pct: 64,
          paradas: [{ tipo: "destino", etiqueta: "Patio Querétaro", lat: 20.5888, lng: -100.3899 }],
        },
      }),
    });
  });

  await page.goto(`/s/${TOKEN}`);

  const mapa = page.getByRole("region", { name: "Mapa del viaje" });
  await expect(mapa).toBeVisible();
  await expect(mapa).toContainText("ETA");
  const lienzo = page.locator("canvas.maplibregl-canvas").first();
  await expect(lienzo).toBeVisible();
  const marcador = page.getByRole("button", { name: "101, Con retraso" });
  await expect(marcador).toBeVisible();
  const cajaLienzo = await lienzo.boundingBox();
  const cajaMarcador = await marcador.boundingBox();
  expect(cajaLienzo).toBeTruthy();
  expect(cajaMarcador).toBeTruthy();
  expect(cajaMarcador!.x).toBeGreaterThanOrEqual(cajaLienzo!.x);
  expect(cajaMarcador!.x + cajaMarcador!.width).toBeLessThanOrEqual(
    cajaLienzo!.x + cajaLienzo!.width,
  );
  const leyenda = mapa.getByRole("list", { name: "Leyenda del mapa" });
  await expect(leyenda).toContainText("En tiempo");
  await expect(leyenda).toContainText("Con retraso");
  await expect(leyenda).not.toContainText("Sin GPS");
  await expect(leyenda).not.toContainText("Detenido");
  await expect(leyenda).not.toContainText("En riesgo");
  await expect(page.locator("body")).not.toContainText(/km\/h|88 km|Sin GPS/);
  await expect(page.getByText("Detenido", { exact: true })).toHaveCount(0);
});
