// migracion-mensajes-viaje (23, parte 2), R10/R11/R13: conversación del
// viaje en el detalle de monitoreo y en Mis viajes, y aviso al operador
// por WhatsApp. Las respuestas de mensajes se instalan aquí con page.route
// (sin tocar api-sintetica.ts) porque la API de la parte 1 aún no existe en
// esta rama. Capturas en progress/mensajes-viaje/mensajes-<ancho>.png.
import AxeBuilder from "@axe-core/playwright";
import { expect, test, type Locator, type Page } from "@playwright/test";
import { mkdirSync } from "node:fs";
import { join, resolve } from "node:path";

import { hoyEnCdmx, instalarApiSintetica, viajesDeOperacion } from "./api-sintetica";

test.use({ timezoneId: "UTC" });

interface MensajeFake {
  id: number;
  viaje_id: number;
  autor_nombre: string;
  origen: "monitoreo" | "cliente" | "regla";
  cuerpo: string;
  regla_proponente: string | null;
  created_at: string;
}

const PALABRA_LARGA = "x".repeat(400);
const URL_WA = "https://wa.me/521234567890?text=Aviso%20de%20prueba";

function mensajesIniciales(viajeId: number): MensajeFake[] {
  const hoy = hoyEnCdmx();
  return [
    {
      id: 1,
      viaje_id: viajeId,
      autor_nombre: "Ana Monitoreo",
      origen: "monitoreo",
      cuerpo: "Salió de patio a las 09:00.",
      regla_proponente: null,
      created_at: `${hoy}T15:30:00-06:00`,
    },
    {
      id: 2,
      viaje_id: viajeId,
      autor_nombre: "Eva Editora",
      origen: "cliente",
      cuerpo: '<img src=x onerror="alert(1)"> texto literal',
      regla_proponente: null,
      created_at: `${hoy}T16:05:00-06:00`,
    },
    {
      id: 3,
      viaje_id: viajeId,
      autor_nombre: "Motor de reglas",
      origen: "regla",
      cuerpo: PALABRA_LARGA,
      regla_proponente: "retraso>30",
      created_at: `${hoy}T16:40:00-06:00`,
    },
  ];
}

/**
 * Enciende la fase (la sintética la trae en solo lectura) y responde las
 * rutas de mensajes con un almacén en memoria de esta prueba.
 */
async function instalarMensajes(
  page: Page,
  opciones: {
    rol?: "monitorista" | "cliente_editor";
    fallarAviso?: () => boolean;
    inicial?: (viajeId: number) => MensajeFake[];
  } = {},
): Promise<{ mensajesDe: (id: number) => MensajeFake[]; enviosAviso: () => number }> {
  await instalarApiSintetica(page, {
    rol: opciones.rol ?? "monitorista",
    viajes: [...viajesDeOperacion()],
  });
  const almacenes = new Map<number, MensajeFake[]>();
  let envios = 0;
  await page.route("**/api/v2/**", async (route) => {
    const url = new URL(route.request().url());
    const ruta = url.pathname;
    const responder = (estado: number, cuerpo: unknown) =>
      route.fulfill({
        status: estado,
        contentType: "application/json",
        body: JSON.stringify(cuerpo),
      });

    if (ruta === "/api/v2/fase")
      return responder(200, {
        escritura_nativa: true,
        solo_lectura: false,
        ultimo_refresco: new Date().toISOString(),
        atrasado: false,
      });

    const deMensajes = /^\/api\/v2\/viajes\/(\d+)\/mensajes$/.exec(ruta);
    if (deMensajes) {
      const viajeId = Number(deMensajes[1]);
      const lista =
        almacenes.get(viajeId) ?? opciones.inicial?.(viajeId) ?? mensajesIniciales(viajeId);
      almacenes.set(viajeId, lista);
      if (route.request().method() === "POST") {
        const cuerpo = (route.request().postDataJSON() as { cuerpo: string }).cuerpo;
        const nuevo: MensajeFake = {
          id: 100 + lista.length,
          viaje_id: viajeId,
          autor_nombre: "Eva Editora",
          origen: "cliente",
          cuerpo,
          regla_proponente: null,
          created_at: `${hoyEnCdmx()}T17:00:00-06:00`,
        };
        lista.push(nuevo);
        return responder(201, nuevo);
      }
      // Contrato nuevo (R2 enmendado): los `limite` más recientes, o los
      // anteriores a `antes_de`, con `hay_anteriores`.
      const limite = Number(url.searchParams.get("limite") ?? 50);
      const antesDe = url.searchParams.get("antes_de");
      const pool = antesDe === null ? lista : lista.filter((m) => m.id < Number(antesDe));
      return responder(200, {
        mensajes: pool.slice(-limite),
        total: lista.length,
        hay_anteriores: pool.length > limite,
        limite,
      });
    }

    if (/^\/api\/v2\/viajes\/\d+\/avisos-operador$/.test(ruta)) {
      envios += 1;
      if (opciones.fallarAviso?.())
        return responder(400, {
          error: {
            code: "datos_invalidos",
            message: "Revisa «mensaje»: este viaje no tiene un teléfono válido para el operador.",
          },
        });
      return responder(201, { aviso: { id: 55 }, wa_me_url: URL_WA });
    }

    return route.fallback();
  });
  return {
    mensajesDe: (id) => almacenes.get(id) ?? mensajesIniciales(id),
    enviosAviso: () => envios,
  };
}

async function medir44(alCance: Locator): Promise<void> {
  const medidas = await alCance
    .locator("a:visible, button:visible, input:visible, select:visible, textarea:visible")
    .evaluateAll((els) =>
      els.map((el) => {
        const r = el.getBoundingClientRect();
        return {
          texto: `${el.tagName.toLowerCase()} '${(el.getAttribute("aria-label") ?? el.textContent ?? "").trim().slice(0, 40)}'`,
          w: r.width,
          h: r.height,
        };
      }),
    );
  for (const medida of medidas) {
    expect(medida.w, `ancho 44 px para ${medida.texto}`).toBeGreaterThanOrEqual(44);
    expect(medida.h, `alto 44 px para ${medida.texto}`).toBeGreaterThanOrEqual(44);
  }
}

async function axeSinLoAjeno(page: Page): Promise<void> {
  await page.evaluate(() => document.fonts.ready.then(() => true));
  const axe = await new AxeBuilder({ page }).analyze();
  // Única violación preexistente y ajena (la misma que excluye planificar):
  // el botón del menú de cuenta del marco. Se excluye solo ese nodo.
  const propias = axe.violations.filter(
    (violacion) =>
      !(
        violacion.id === "label-content-name-mismatch" &&
        violacion.nodes.every((nodo) => nodo.html.includes("Menú de la cuenta"))
      ),
  );
  expect(propias.map((v) => [v.id, v.nodes.map((n) => n.target)])).toEqual([]);
}

test("R10 R13: conversación en el detalle a 1440 y 390, envío, 44 px, axe y captura", async ({
  page,
}, testInfo) => {
  test.skip(
    testInfo.project.name !== "1440" && testInfo.project.name !== "390",
    "R13 se prueba a 1440 y 390 px",
  );
  await instalarMensajes(page);
  await page.goto("/viajes/101?tramo=2");

  const conversacion = page.getByRole("region", { name: "Mensajes del viaje" });
  await expect(conversacion).toBeVisible();
  await expect(conversacion).toContainText("Ana Monitoreo");
  await expect(conversacion).toContainText("Monitoreo");
  await expect(conversacion).toContainText("Cliente");
  await expect(conversacion).toContainText("Aviso de monitoreo");
  await expect(conversacion).toContainText(PALABRA_LARGA);

  // El cuerpo con HTML se ve como texto literal: no crea nodos dentro del panel.
  await expect(
    conversacion.getByText('<img src=x onerror="alert(1)"> texto literal'),
  ).toBeVisible();
  expect(await conversacion.locator("script, img").count()).toBe(0);

  // El botón de WhatsApp sí existe en el detalle de monitoreo.
  await expect(
    page.getByRole("button", { name: "Avisar al operador por WhatsApp", exact: true }),
  ).toBeVisible();

  // Enviar un mensaje válido: Toast y el mensaje entra en la lista.
  const campo = conversacion.getByLabel("Mensaje", { exact: true });
  await campo.fill("¿Llega a tiempo a Celaya?");
  await expect(conversacion.getByText("25/2000")).toBeVisible();
  await conversacion.getByRole("button", { name: "Enviar mensaje" }).click();
  await expect(page.getByText("Mensaje enviado.")).toBeVisible();
  await expect(conversacion).toContainText("¿Llega a tiempo a Celaya?");
  await expect(campo).toHaveValue("");

  // Foco al área de texto y objetivos de 44 × 44 dentro del panel.
  await campo.focus();
  expect(await campo.evaluate((nodo) => document.activeElement === nodo)).toBe(true);
  await medir44(conversacion);

  await axeSinLoAjeno(page);
  expect(
    await page.evaluate(() => document.documentElement.scrollWidth - innerWidth),
  ).toBeLessThanOrEqual(1);

  const carpeta = resolve(process.cwd(), "../progress/mensajes-viaje");
  mkdirSync(carpeta, { recursive: true });
  await conversacion.scrollIntoViewIfNeeded();
  await conversacion.screenshot({
    path: join(carpeta, `mensajes-${testInfo.project.name}.png`),
  });
});

test("R11: el aviso abre wa.me solo tras el 201, con noopener,noreferrer y sin enseñar el teléfono", async ({
  page,
}, testInfo) => {
  test.skip(testInfo.project.name !== "1440", "el flujo completo se prueba a 1440 px");
  let fallar = true;
  const { enviosAviso } = await instalarMensajes(page, { fallarAviso: () => fallar });
  await page.addInitScript(() => {
    const registro = (window as unknown as { __avisos: unknown[][] }).__avisos ?? [];
    (window as unknown as { __avisos: unknown[][] }).__avisos = registro;
    window.open = ((url?: string | URL, target?: string, features?: string) => {
      registro.push([String(url), target, features]);
      return null;
    }) as typeof window.open;
  });
  await page.goto("/viajes/101?tramo=2");
  await expect(page.getByRole("region", { name: "Mensajes del viaje" })).toBeVisible();

  await page.getByRole("button", { name: "Avisar al operador por WhatsApp", exact: true }).click();
  const dialogo = page.getByRole("dialog");
  await expect(dialogo).toBeVisible();
  const campo = dialogo.getByLabel("Mensaje para el operador", { exact: true });
  await campo.fill("¿Cómo va la ruta?");

  // Con 400 no se abre pestaña y el texto se conserva en el diálogo abierto.
  await dialogo.getByRole("button", { name: "Enviar aviso" }).click();
  await expect(dialogo).toContainText("no tiene un teléfono válido");
  expect(
    await page.evaluate(() => (window as unknown as { __avisos: unknown[][] }).__avisos),
  ).toEqual([]);
  await expect(campo).toHaveValue("¿Cómo va la ruta?");
  // Sin 201 no hay enlace de respaldo.
  await expect(dialogo.getByRole("link", { name: "Abrir WhatsApp" })).toHaveCount(0);

  // Con el 201: pestaña nueva con noopener,noreferrer y Toast. El diálogo no
  // se cierra: queda el enlace de respaldo por si el navegador bloqueó la
  // pestaña automática.
  fallar = false;
  await dialogo.getByRole("button", { name: "Enviar aviso" }).click();
  await expect
    .poll(() => page.evaluate(() => (window as unknown as { __avisos: unknown[][] }).__avisos))
    .toEqual([[URL_WA, "_blank", "noopener,noreferrer"]]);
  await expect(dialogo.getByText("Aviso registrado en la bitácora")).toBeVisible();
  await expect(page.getByText("Aviso registrado en la bitácora").first()).toBeVisible();
  await expect(dialogo).toBeVisible();
  const enlace = dialogo.getByRole("link", { name: "Abrir WhatsApp" });
  await expect(enlace).toHaveAttribute("href", URL_WA);
  await expect(enlace).toHaveAttribute("target", "_blank");
  await expect(enlace).toHaveAttribute("rel", "noopener noreferrer");
  // Dos peticiones al servidor: el 400 y el 201.
  expect(enviosAviso()).toBe(2);

  // El respaldo abre la misma URL en una pestaña nueva y no re-registra nada.
  // La pestaña no llega a WhatsApp: ninguna prueba sale a internet.
  await page.context().route("https://wa.me/**", (ruta) => ruta.fulfill({ body: "WhatsApp" }));
  const [popup] = await Promise.all([page.waitForEvent("popup"), enlace.click()]);
  await expect(popup).toHaveURL(URL_WA);
  await popup.close();
  expect(enviosAviso()).toBe(2);
  expect(await page.locator("body").innerText()).not.toContain("521234567890");

  // Al cerrar, el diálogo desaparece y el respaldo se limpia al reabrir.
  await dialogo.getByRole("button", { name: "Cancelar" }).click();
  await expect(dialogo).toBeHidden();
  await medir44(page.getByRole("region", { name: "Mensajes del viaje" }));
});

test("R10: en Mis viajes el panel existe, el cliente envía y nunca aparece el botón de WhatsApp", async ({
  page,
}, testInfo) => {
  test.skip(testInfo.project.name !== "1440", "la vista huésped se prueba a 1440 px");
  await instalarMensajes(page, { rol: "cliente_editor" });
  await page.goto("/mis-viajes");

  const conversacion = page.getByRole("region", { name: "Mensajes del viaje" });
  await expect(conversacion).toBeVisible();
  await expect(
    page.getByRole("button", { name: "Avisar al operador por WhatsApp", exact: true }),
  ).toHaveCount(0);

  await conversacion.getByLabel("Mensaje", { exact: true }).fill("Consulta desde Mis viajes");
  await conversacion.getByRole("button", { name: "Enviar mensaje" }).click();
  await expect(page.getByText("Mensaje enviado.")).toBeVisible();
  await expect(conversacion).toContainText("Consulta desde Mis viajes");
});

test("R10/R13: con 60 mensajes abre al final y «Ver mensajes anteriores» no mueve lo leído", async ({
  page,
}, testInfo) => {
  test.skip(
    testInfo.project.name !== "1440" && testInfo.project.name !== "390",
    "la conversación larga se prueba a 1440 y 390 px",
  );
  const hoy = hoyEnCdmx();
  await instalarMensajes(page, {
    inicial: (viajeId) =>
      Array.from({ length: 60 }, (_, i) => ({
        id: i + 1,
        viaje_id: viajeId,
        autor_nombre: i % 2 === 0 ? "Ana Monitoreo" : "Eva Editora",
        origen: i % 2 === 0 ? "monitoreo" : "cliente",
        cuerpo: `Mensaje ${i + 1}`,
        regla_proponente: null,
        created_at: `${hoy}T15:30:${String(i).padStart(2, "0")}-06:00`,
      })),
  });
  await page.goto("/viajes/101?tramo=2");

  const conversacion = page.getByRole("region", { name: "Mensajes del viaje" });
  await expect(conversacion).toBeVisible();
  const contenedor = page.getByRole("region", { name: "Lista de mensajes" });
  await expect(contenedor).toBeVisible();
  await expect(page.getByText("Mensaje 60", { exact: true })).toBeVisible();

  // Al abrir, el contenedor quedó al final: el último mensaje está a la vista.
  const alAbrir = await contenedor.evaluate((el) => {
    const ultimo = el.querySelector("li:last-child")?.getBoundingClientRect();
    const caja = el.getBoundingClientRect();
    return {
      alFinal: el.scrollTop + el.clientHeight >= el.scrollHeight - 1,
      ultimoDentro:
        ultimo !== undefined && ultimo.bottom <= caja.bottom + 1 && ultimo.top < caja.bottom,
    };
  });
  expect(alAbrir.alFinal).toBe(true);
  expect(alAbrir.ultimoDentro).toBe(true);

  // Lo que se está leyendo (Mensaje 58) no se mueve al agregar anteriores.
  // Se mide relativo al contenedor: clicar el botón puede desplazar la
  // página, pero eso no cuenta como mover la lectura dentro de la lista.
  const leido = page.getByText("Mensaje 58", { exact: true });
  const posicionRelativa = () =>
    leido.evaluate((el) => {
      const caja = el.closest('[aria-label="Lista de mensajes"]');
      if (!caja) throw new Error("sin contenedor de lista");
      return el.getBoundingClientRect().y - caja.getBoundingClientRect().y;
    });
  const antes = await posicionRelativa();
  await conversacion.getByRole("button", { name: "Ver mensajes anteriores" }).click();
  await expect(page.getByText("Mensaje 1", { exact: true })).toBeAttached();
  await page.waitForFunction(() => {
    const el = document.querySelector('[aria-label="Lista de mensajes"]');
    return el !== null && el.scrollTop > 10;
  });
  const despues = await posicionRelativa();
  expect(Math.abs(despues - antes)).toBeLessThanOrEqual(2);
  // Sin duplicados tras agregar: un solo «Mensaje 60» y un solo «Mensaje 1».
  expect(await page.getByText("Mensaje 60", { exact: true }).count()).toBe(1);
  expect(await page.getByText("Mensaje 1", { exact: true }).count()).toBe(1);

  await axeSinLoAjeno(page);
  expect(
    await page.evaluate(() => document.documentElement.scrollWidth - innerWidth),
  ).toBeLessThanOrEqual(1);

  const carpeta = resolve(process.cwd(), "../progress/mensajes-viaje");
  mkdirSync(carpeta, { recursive: true });
  await conversacion.scrollIntoViewIfNeeded();
  await conversacion.screenshot({
    path: join(carpeta, `mensajes-60-${testInfo.project.name}.png`),
  });
});
