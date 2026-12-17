// enlace-publico-seguimiento (19, parte 3, R11–R16 del diálogo): el diálogo
// «Compartir seguimiento» desde Mis viajes, con la API sintética compartida
// (sin editarla) y las rutas del enlace respondidas aquí (`page.route`).
// Playwright: E2E_PUERTO=4179, a 1440/1024/768/390 px con axe completo
// sobre el contenido y el diálogo, y capturas en 1440 y 390.
import AxeBuilder from "@axe-core/playwright";
import { expect, test, type Page } from "@playwright/test";

import type { components } from "../src/lib/api/tipos";
import { instalarApiSintetica, viajesDeOperacion } from "./api-sintetica";

const TOKEN = "token-de-prueba-0123456789-abcdefghij";

/** Respuesta simulada con la forma exacta del contrato (`EnlaceDelViaje`). */
const ENLACE_SIMULADO: components["schemas"]["EnlaceDelViaje"] = {
  url: `/s/${TOKEN}`,
  mostrar_mapa: true,
  mostrar_horarios: true,
  mostrar_operador: false,
  vence_el: "2026-12-23T12:00:00-06:00",
};

const respuestaSimulada = (
  enlace: components["schemas"]["EnlaceDelViaje"],
): components["schemas"]["RespuestaDeEnlace"] => ({ enlace });

async function instalarEnlace(
  page: Page,
  opciones: { rol?: "cliente_editor" | "cliente_lector" | "monitorista" } = {},
) {
  const peticiones: Array<{ metodo: string; cuerpo: string; cabeceras: Record<string, string> }> =
    [];
  let creado = false;
  await instalarApiSintetica(page, {
    rol: opciones.rol ?? "cliente_editor",
    viajes: [...viajesDeOperacion()],
  });
  await page.route("**/api/v2/fase", async (route) => {
    await route.fulfill({
      status: 200,
      contentType: "application/json",
      body: JSON.stringify({
        escritura_nativa: true,
        solo_lectura: false,
        ultimo_refresco: new Date().toISOString(),
        atrasado: false,
      }),
    });
  });
  await page.route("**/api/v2/viajes/*/enlaces", async (route) => {
    const peticion = route.request();
    peticiones.push({
      metodo: peticion.method(),
      cuerpo: peticion.postData() ?? "",
      cabeceras: peticion.headers(),
    });
    const responder = (estado: number, cuerpo: unknown) =>
      route.fulfill({
        status: estado,
        contentType: "application/json",
        body: JSON.stringify(cuerpo),
      });
    if (peticion.method() === "GET") {
      if (!creado) {
        await responder(404, {
          error: { code: "no_encontrado", message: "No encontramos ese enlace." },
        });
        return;
      }
      await responder(200, respuestaSimulada(ENLACE_SIMULADO));
      return;
    }
    if (peticion.method() === "POST") {
      creado = true;
      const cuerpo = (JSON.parse(peticion.postData() ?? "{}") ??
        {}) as components["schemas"]["EnlaceNuevo"];
      await responder(
        201,
        respuestaSimulada({
          ...ENLACE_SIMULADO,
          mostrar_mapa: cuerpo.mostrar_mapa ?? ENLACE_SIMULADO.mostrar_mapa,
          mostrar_horarios: cuerpo.mostrar_horarios ?? ENLACE_SIMULADO.mostrar_horarios,
          mostrar_operador: cuerpo.mostrar_operador ?? ENLACE_SIMULADO.mostrar_operador,
        }),
      );
      return;
    }
    if (peticion.method() === "PATCH") {
      const cuerpo = (JSON.parse(peticion.postData() ?? "{}") ??
        {}) as components["schemas"]["CambioDeEnlace"];
      await responder(
        200,
        respuestaSimulada({
          ...ENLACE_SIMULADO,
          mostrar_mapa: cuerpo.mostrar_mapa ?? ENLACE_SIMULADO.mostrar_mapa,
          mostrar_horarios: cuerpo.mostrar_horarios ?? ENLACE_SIMULADO.mostrar_horarios,
          mostrar_operador: cuerpo.mostrar_operador ?? ENLACE_SIMULADO.mostrar_operador,
        }),
      );
      return;
    }
    await responder(204, {});
  });
  return peticiones;
}

test("R11–R16: el diálogo crea el enlace, lo muestra para copiar y pasa axe", async ({
  page,
}, testInfo) => {
  const peticiones = await instalarEnlace(page);
  await page.goto("/mis-viajes?viaje=102");

  await page.getByRole("button", { name: "Compartir seguimiento" }).click();
  const dialogo = page.getByRole("dialog");
  await expect(dialogo.getByRole("heading", { name: "Compartir seguimiento" })).toBeVisible();
  await expect(dialogo.getByRole("switch", { name: "Mapa de la ruta" })).toBeVisible();
  await expect(
    dialogo.getByRole("switch", { name: "Horarios programados y reales" }),
  ).toBeVisible();
  await expect(dialogo.getByRole("switch", { name: "Nombre del operador" })).toBeVisible();
  await expect(dialogo.getByLabel(/Vigencia del enlace/)).toBeVisible();
  await expect(dialogo).not.toContainText("Destinatarios");

  await dialogo.getByRole("switch", { name: "Nombre del operador" }).click();
  await dialogo.getByRole("button", { name: "Crear enlace" }).click();

  await expect(page.getByText("Enlace creado. Cópialo y compártelo por tu cuenta.")).toBeVisible();
  const campoEnlace = dialogo.getByLabel(/Enlace público/);
  await expect(campoEnlace).toHaveValue(new RegExp(`/s/${TOKEN}$`));
  const alta = peticiones.find((p) => p.metodo === "POST");
  expect(alta).toBeTruthy();
  expect(alta?.cabeceras["idempotency-key"]).toMatch(/^[0-9a-f-]{36}$/);
  expect(alta?.cabeceras["if-match"]).toBeUndefined();
  expect(JSON.parse(alta?.cuerpo ?? "{}")).toMatchObject({ mostrar_operador: true });

  const resultados = await new AxeBuilder({ page })
    .include('[data-slot="dialog-content"]')
    .analyze();
  expect(resultados.violations).toEqual([]);
  expect(
    await page.evaluate(() => document.documentElement.scrollWidth - window.innerWidth),
  ).toBeLessThanOrEqual(1);

  if (testInfo.project.name === "1440" || testInfo.project.name === "390") {
    await dialogo.screenshot({
      path: `../progress/enlace-publico-seguimiento/enlace-dialogo-${testInfo.project.name}.png`,
    });
  }
});

test("R14: cliente_lector no ve el botón de compartir", async ({ page }) => {
  await instalarEnlace(page, { rol: "cliente_lector" });
  await page.goto("/mis-viajes");
  await expect(page.getByRole("button", { name: "Compartir seguimiento" })).toHaveCount(0);
});

test("R11/R14: desde el detalle de monitoreo el botón abre el diálogo con el subtítulo del tramo elegido", async ({
  page,
}) => {
  await instalarEnlace(page, { rol: "monitorista" });
  await page.goto("/viajes/101");
  const boton = page.getByRole("button", { name: "Compartir seguimiento" });
  await expect(boton).toBeVisible();
  await boton.click();
  const dialogo = page.getByRole("dialog");
  await expect(dialogo.getByRole("heading", { name: "Compartir seguimiento" })).toBeVisible();
  await expect(dialogo.getByText("TN-48291 · Patio Querétaro → Bodega Celaya")).toBeVisible();
  await expect(dialogo.getByRole("switch", { name: "Mapa de la ruta" })).toBeVisible();
  await expect(dialogo.getByRole("button", { name: "Crear enlace" })).toBeVisible();
});

async function medir44(page: Page, nombre: string, caja: { width: number; height: number } | null) {
  expect(caja, nombre).toBeTruthy();
  expect(caja!.width, nombre).toBeGreaterThanOrEqual(44);
  expect(caja!.height, nombre).toBeGreaterThanOrEqual(44);
}

test("R15/R17: los objetivos del diálogo miden al menos 44 × 44", async ({ page }) => {
  await instalarEnlace(page);
  await page.goto("/mis-viajes?viaje=102");
  await page.getByRole("button", { name: "Compartir seguimiento" }).click();
  const dialogo = page.getByRole("dialog");
  await expect(dialogo.getByRole("heading", { name: "Compartir seguimiento" })).toBeVisible();

  await medir44(
    page,
    "Cerrar",
    await dialogo.getByRole("button", { name: "Cerrar" }).boundingBox(),
  );
  await medir44(
    page,
    "Crear enlace",
    await dialogo.getByRole("button", { name: "Crear enlace" }).boundingBox(),
  );
  await medir44(page, "Vigencia", await dialogo.getByLabel(/Vigencia del enlace/).boundingBox());
  for (const nombre of [
    "Mapa de la ruta",
    "Horarios programados y reales",
    "Nombre del operador",
  ]) {
    const area = dialogo.locator("label").filter({ hasText: nombre });
    await medir44(page, nombre, await area.boundingBox());
  }

  await dialogo.getByRole("button", { name: "Crear enlace" }).click();
  await expect(dialogo.getByLabel(/Enlace público/)).toBeVisible();
  await medir44(
    page,
    "Copiar enlace",
    await dialogo.getByRole("button", { name: "Copiar enlace" }).boundingBox(),
  );
  await medir44(
    page,
    "Vista previa",
    await dialogo.getByRole("button", { name: "Vista previa" }).boundingBox(),
  );
  await medir44(
    page,
    "Guardar cambios",
    await dialogo.getByRole("button", { name: "Guardar cambios" }).boundingBox(),
  );
});

test("R15: el foco con teclado se ve de 2 px en acento y recorre el diálogo en orden del documento", async ({
  page,
}) => {
  await instalarEnlace(page);
  await page.goto("/mis-viajes?viaje=102");
  await page.getByRole("button", { name: "Compartir seguimiento" }).click();
  const dialogo = page.getByRole("dialog");
  await expect(dialogo.getByRole("heading", { name: "Compartir seguimiento" })).toBeVisible();

  // Enfocables de verdad: fuera los ocultos de Base UI (tabindex -1) y los
  // deshabilitados (atributo, aria-disabled o data-disabled).
  const indiceActual = () =>
    page.evaluate(() => {
      const nodo = document.querySelector('[data-slot="dialog-content"]');
      if (!nodo) return -1;
      const els = [...nodo.querySelectorAll("button, select, input, a[href], [tabindex]")].filter(
        (el) =>
          el.getClientRects().length > 0 &&
          el.getAttribute("tabindex") !== "-1" &&
          !(el as HTMLButtonElement).disabled &&
          el.getAttribute("aria-disabled") !== "true" &&
          !el.hasAttribute("data-disabled"),
      );
      return els.indexOf(document.activeElement as Element);
    });
  const total = await page.evaluate(() => {
    const nodo = document.querySelector('[data-slot="dialog-content"]');
    return nodo
      ? [...nodo.querySelectorAll("button, select, input, a[href], [tabindex]")].filter(
          (el) =>
            el.getClientRects().length > 0 &&
            el.getAttribute("tabindex") !== "-1" &&
            !(el as HTMLButtonElement).disabled &&
            el.getAttribute("aria-disabled") !== "true" &&
            !el.hasAttribute("data-disabled"),
        ).length
      : 0;
  });
  expect(total).toBeGreaterThan(3);

  let anterior = await indiceActual();
  expect(anterior).toBeGreaterThanOrEqual(0);
  const describir = () =>
    page.evaluate(() => {
      const el = document.activeElement as HTMLElement | null;
      return `${el?.tagName ?? "null"}[${el?.getAttribute("role") ?? ""}] "${(el?.getAttribute("aria-label") ?? el?.textContent ?? "").trim().slice(0, 40)}"`;
    });
  for (let paso = 0; paso < total - 1; paso++) {
    await page.keyboard.press("Tab");
    const esperado = (anterior + 1) % total;
    await expect
      .poll(indiceActual, { message: `paso ${paso}: ${await describir()}` })
      .toBe(esperado);
    anterior = esperado;
  }

  // El interruptor con foco de teclado lleva el contorno de 2 px en acento.
  const enUnInterruptor = () =>
    page.evaluate(() => document.activeElement?.getAttribute("role") === "switch");
  for (let paso = 0; paso < total && !(await enUnInterruptor()); paso++) {
    await page.keyboard.press("Tab");
    // Al dar la vuelta, el foco pasa un instante por el centinela de Base UI,
    // que no está en la lista: se espera a que llegue a un control.
    await expect.poll(indiceActual).toBeGreaterThanOrEqual(0);
  }
  expect(await enUnInterruptor()).toBe(true);
  const obtenerEstilo = () =>
    page.evaluate(() => {
      const el = document.activeElement as HTMLElement;
      const e = getComputedStyle(el);
      const sonda = document.createElement("span");
      sonda.style.color = "var(--color-acento)";
      document.body.appendChild(sonda);
      const acento = getComputedStyle(sonda).color;
      sonda.remove();
      return { ancho: e.outlineWidth, estilo: e.outlineStyle, color: e.outlineColor, acento };
    });
  const estilo = await obtenerEstilo();
  expect(estilo.ancho).toBe("2px");
  expect(estilo.estilo).toBe("solid");
  // `transition-colors` anima el color del contorno al recibir el foco: se
  // compara ya asentado, no a mitad de la transición.
  await expect.poll(async () => (await obtenerEstilo()).color).toBe(estilo.acento);
});

test("R13: el círculo del interruptor se distingue de su fondo, encendido y apagado", async ({
  page,
}) => {
  await instalarEnlace(page);
  await page.goto("/mis-viajes?viaje=102");
  await page.getByRole("button", { name: "Compartir seguimiento" }).click();
  const dialogo = page.getByRole("dialog");
  for (const [nombre, encendido] of [
    ["Mapa de la ruta", "true"],
    ["Nombre del operador", "false"],
  ] as const) {
    const interruptor = dialogo.getByRole("switch", { name: nombre });
    await expect(interruptor).toHaveAttribute("aria-checked", encendido);
    const contraste = await interruptor.evaluate((pista) => {
      const luminancia = (el: Element) => {
        const lienzo = document.createElement("canvas").getContext("2d")!;
        lienzo.fillStyle = getComputedStyle(el).backgroundColor;
        lienzo.fillRect(0, 0, 1, 1);
        const [r, g, b] = [...lienzo.getImageData(0, 0, 1, 1).data].map((canal) => {
          const c = canal / 255;
          return c <= 0.04045 ? c / 12.92 : ((c + 0.055) / 1.055) ** 2.4;
        });
        return 0.2126 * r! + 0.7152 * g! + 0.0722 * b!;
      };
      const [claro, oscuro] = [luminancia(pista), luminancia(pista.firstElementChild!)].sort(
        (a, b) => b - a,
      );
      return (claro! + 0.05) / (oscuro! + 0.05);
    });
    expect(contraste, nombre).toBeGreaterThanOrEqual(3);
  }
});

test("R15: <Esc> cierra el diálogo y devuelve el foco al botón en Mis viajes", async ({ page }) => {
  await instalarEnlace(page);
  await page.goto("/mis-viajes?viaje=102");
  const boton = page.getByRole("button", { name: "Compartir seguimiento" });
  await boton.click();
  const dialogo = page.getByRole("dialog");
  await expect(dialogo).toBeVisible();
  await page.keyboard.press("Escape");
  await expect(dialogo).toBeHidden();
  await expect(boton).toBeFocused();
});

test("R15: <Esc> cierra el diálogo y devuelve el foco al botón en el detalle de monitoreo", async ({
  page,
}) => {
  await instalarEnlace(page, { rol: "monitorista" });
  await page.goto("/viajes/101");
  const boton = page.getByRole("button", { name: "Compartir seguimiento" });
  await expect(boton).toBeVisible();
  await boton.click();
  const dialogo = page.getByRole("dialog");
  await expect(dialogo).toBeVisible();
  await page.keyboard.press("Escape");
  await expect(dialogo).toBeHidden();
  await expect(boton).toBeFocused();
});

test("R15: con prefers-reduced-motion no hay transiciones en el diálogo", async ({ page }) => {
  await page.emulateMedia({ reducedMotion: "reduce" });
  await instalarEnlace(page);
  await page.goto("/mis-viajes?viaje=102");
  await page.getByRole("button", { name: "Compartir seguimiento" }).click();
  const dialogo = page.getByRole("dialog");
  await expect(dialogo.getByRole("heading", { name: "Compartir seguimiento" })).toBeVisible();
  const duraciones = await dialogo.evaluate((nodo) => {
    const els = [
      ...nodo.querySelectorAll('[role="switch"], [role="switch"] *'),
      ...nodo.querySelectorAll("button"),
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

test("R14: el admin ve el botón de compartir en el detalle del viaje", async ({ page }) => {
  await instalarEnlace(page, { rol: "admin" });
  await page.goto("/viajes/101");
  await expect(page.getByRole("button", { name: "Compartir seguimiento" })).toBeVisible();
});

test("R14: un cliente_editor no ve el botón en un viaje de otro cliente (Mis viajes)", async ({
  page,
}) => {
  await instalarEnlace(page, { rol: "cliente_editor" });
  // La pantalla recibe (por la ruta) un viaje de cliente 1; la sesión del
  // editor solo trae el cliente 2 («Logística Bajío» en la API sintética).
  const ajeno = viajesDeOperacion()[0];
  await page.route("**/api/v2/viajes**", async (route) => {
    const url = new URL(route.request().url());
    if (url.pathname === "/api/v2/viajes") {
      await route.fulfill({
        status: 200,
        contentType: "application/json",
        body: JSON.stringify({
          viajes: [ajeno],
          total: 1,
          pagina: 1,
          limite: 50,
          orden: "reciente",
        }),
      });
      return;
    }
    await route.continue();
  });
  await page.goto("/mis-viajes");
  await expect(page.getByText(/TN-48291/).first()).toBeVisible();
  await expect(page.getByRole("button", { name: "Compartir seguimiento" })).toHaveCount(0);
});

test("R14: en la papelera no se dibuja el botón de compartir", async ({ page }) => {
  await instalarEnlace(page, { rol: "monitorista" });
  await page.route("**/api/v2/papelera**", async (route) => {
    await route.fulfill({
      status: 200,
      contentType: "application/json",
      body: JSON.stringify({
        elementos: [
          {
            id: 9001,
            viaje_id: 999,
            entidad: "viaje",
            operacion: "9001",
            folio: "TN-99999",
            cliente: "Transportes del Norte",
            economico: "TN-999",
            estado: "en_curso",
            total_tramos: 1,
            tramos: [9101],
            despachos: [],
            eliminado_at: "2026-12-16T10:00:00-06:00",
            eliminado_por: "GEO-01",
            eliminado_motivo: "Duplicado",
            puede_restaurar: true,
            version: "v1",
          },
        ],
        total: 1,
      }),
    });
  });
  await page.goto("/papelera");
  await expect(page.getByText(/TN-99999/)).toBeVisible();
  await expect(page.getByRole("button", { name: "Compartir seguimiento" })).toHaveCount(0);
});

test("R12/R15: dos Enter seguidos en «Desactivar enlace» no lo desactivan (foco a Cancelar)", async ({
  page,
}) => {
  const peticiones = await instalarEnlace(page);
  await page.goto("/mis-viajes?viaje=102");
  await page.getByRole("button", { name: "Compartir seguimiento" }).click();
  const dialogo = page.getByRole("dialog");
  await dialogo.getByRole("button", { name: "Crear enlace" }).click();
  await expect(dialogo.getByLabel(/Enlace público/)).toBeVisible();

  const disparador = dialogo.getByRole("button", { name: "Desactivar enlace" });
  await disparador.focus();
  await page.keyboard.press("Enter");
  // La confirmación se muestra y el foco queda en su «Cancelar».
  await expect(dialogo.getByText(/dejará de funcionar de inmediato/)).toBeVisible();
  await expect(dialogo.getByRole("button", { name: "Cancelar" })).toBeFocused();
  // Un segundo Enter pulsa ese Cancelar: no sale ningún DELETE.
  await page.keyboard.press("Enter");
  await expect(dialogo.getByText(/dejará de funcionar de inmediato/)).toBeHidden();
  expect(peticiones.some((p) => p.metodo === "DELETE")).toBe(false);
  await expect(dialogo.getByLabel(/Enlace público/)).toBeVisible();
});
