// @vitest-environment happy-dom
// sistema-de-diseno, R35 y R27: la muestra con cada componente, variante y
// estado, y su recorrido con el teclado.
import { act, cleanup, render, screen, within } from "@testing-library/react";
import { RouterProvider, createMemoryHistory } from "@tanstack/react-router";
import userEvent from "@testing-library/user-event";
import { afterEach, describe, expect, it } from "vitest";

import { CLIENTE_LARGO, USUARIO_DE_MUESTRA } from "./Muestra";
import { DESTINOS_DE_MUESTRA, crearRouterDeMuestra } from "./router";

afterEach(cleanup);

const clases = (elemento: Element | null | undefined) =>
  elemento?.getAttribute("class")?.split(/\s+/) ?? [];

async function montarMuestra() {
  const router = crearRouterDeMuestra(createMemoryHistory({ initialEntries: ["/inicio"] }));
  await act(async () => {
    render(<RouterProvider router={router} />);
    await router.load();
  });
  return router;
}

const BOTONES = [
  ["principal", "Compartir seguimiento"],
  ["negro", "Revisar"],
  ["borde", "Registrar incidencia"],
  ["texto", "Cancelar"],
  ["enlace", "Ver bitácora"],
  ["destructivo", "Descartar"],
] as const;

const ESTADOS = [
  ["En tiempo", "bg-ok-bg", "lucide-check"],
  ["En riesgo", "bg-riesgo-bg", "lucide-triangle-alert"],
  ["Con retraso", "bg-retraso-bg", "lucide-clock-3"],
  ["Sin GPS", "bg-neutro-bg", "lucide-wifi-off"],
  ["En patio", "bg-neutro-bg", "lucide-warehouse"],
  ["Programado", "bg-acento-suave", "lucide-calendar-days"],
  ["Completado", "bg-ok-bg", "lucide-circle-check"],
  ["Cancelado", "bg-neutro-bg", "lucide-ban"],
] as const;

describe("R35: la muestra", () => {
  it("R35: el marco con siete destinos en dos grupos, uno activo y uno con contador", async () => {
    await montarMuestra();
    expect(DESTINOS_DE_MUESTRA).toHaveLength(2);
    expect(DESTINOS_DE_MUESTRA.flat()).toHaveLength(7);
    const nav = screen.getByRole("navigation", { name: "Navegación principal" });
    expect(within(nav).getAllByRole("separator")).toHaveLength(1);
    expect(within(nav).getByRole("link", { name: "Inicio" }).getAttribute("aria-current")).toBe(
      "page",
    );
    expect(within(nav).getByRole("link", { name: "Incidencias, 9 sin cerrar" })).toBeTruthy();
    expect(within(nav).getByRole("button", { name: "Más" })).toBeTruthy();
    expect(within(nav).getByRole("button", { name: "Menú de la cuenta" })).toBeTruthy();
  });

  it("R35: cada variante de Boton en normal, deshabilitado y cargando, y solo con ícono", async () => {
    await montarMuestra();
    const seccion = screen.getByRole("region", { name: "Botones" });
    for (const [variante, texto] of BOTONES) {
      const botones = within(seccion).getAllByRole("button", { name: texto });
      expect(botones, variante).toHaveLength(3);
      expect(
        botones.filter((b) => b.hasAttribute("disabled")),
        variante,
      ).toHaveLength(1);
      expect(
        botones.filter((b) => b.getAttribute("aria-busy") === "true"),
        variante,
      ).toHaveLength(1);
    }
    const buscar = within(seccion).getAllByRole("button", { name: "Buscar" });
    expect(buscar).toHaveLength(3);
    const conIcono = within(seccion).getAllByRole("button", { name: "Enviar a monitoreo" });
    expect(conIcono.map((b) => b.getAttribute("aria-busy"))).toEqual([null, "true"]);
  });

  it("R35: EnlaceBoton en cada variante y solo con ícono", async () => {
    await montarMuestra();
    const seccion = screen.getByRole("region", { name: "Enlaces con aspecto de botón" });
    expect(within(seccion).getAllByRole("link")).toHaveLength(BOTONES.length + 1);
    expect(within(seccion).getByRole("link", { name: "Volver a Viajes" })).toBeTruthy();
  });

  it("R35: los cinco tipos de Campo con ayuda, error, obligatorio, deshabilitado y búsqueda", async () => {
    await montarMuestra();
    const seccion = screen.getByRole("region", { name: "Campos" });
    expect(within(seccion).getByLabelText("Folio").getAttribute("aria-describedby")).toBeTruthy();
    expect(
      within(seccion)
        .getByLabelText(/Unidad/)
        .hasAttribute("required"),
    ).toBe(true);
    expect(within(seccion).getByLabelText("Fecha de carga").getAttribute("aria-invalid")).toBe(
      "true",
    );
    expect(within(seccion).getByLabelText("Cita de carga").hasAttribute("disabled")).toBe(true);
    expect(within(seccion).getByRole("searchbox", { name: "Buscar viaje" })).toBeTruthy();
    expect(within(seccion).getByLabelText("Unidad", { exact: false }).tagName).toBe("SELECT");
  });

  it("R35: los ocho estados de visual-direction §6 con su tono y su ícono", async () => {
    await montarMuestra();
    const seccion = screen.getByRole("region", { name: "Chips de estado" });
    for (const [texto, fondo, icono] of ESTADOS) {
      const chip = within(seccion).getByText(texto).closest('[data-slot="badge"]');
      expect(clases(chip), texto).toContain(fondo);
      expect(chip?.querySelector(`svg.${icono}`), texto).toBeTruthy();
    }
  });

  it("R35: tarjetas, avisos, avatar y logo", async () => {
    await montarMuestra();
    const tarjetas = screen.getByRole("region", { name: "Tarjetas" });
    for (const fondo of ["bg-tarjeta", "bg-tarjeta-acento", "bg-fondo"]) {
      expect(tarjetas.querySelector(`.${fondo}`), fondo).toBeTruthy();
    }
    const avisos = screen.getByRole("region", { name: "Avisos" });
    expect(within(avisos).getByRole("alert")).toBeTruthy();
    expect(within(avisos).getByRole("status")).toBeTruthy();
    expect(within(avisos).getByText("Esta sección es solo para clientes.")).toBeTruthy();
    const avatares = screen.getByRole("region", { name: "Avatar" });
    expect(within(avatares).getAllByRole("img").length).toBeGreaterThanOrEqual(2);
    expect(
      screen.getByRole("region", { name: "Logo" }).querySelector("img")?.getAttribute("alt"),
    ).toBe("TrackerMex");
  });

  it("R35: un ejemplo largo de título, miga, botón, chip, etiqueta y nombre de usuario", async () => {
    await montarMuestra();
    expect(screen.getByRole("heading", { level: 1 }).textContent).toContain(CLIENTE_LARGO);
    for (const texto of [
      `Compartir seguimiento con ${CLIENTE_LARGO}`,
      `En patio de ${CLIENTE_LARGO}`,
      `Contacto de ${CLIENTE_LARGO}`,
    ]) {
      expect(screen.getByText(texto)).toBeTruthy();
    }
    expect(USUARIO_DE_MUESTRA.length).toBeGreaterThan(40);
  });

  it("R25, R35: la muestra larga lleva la miga y el mismo destino al tooltip y a Más", async () => {
    const anterior = location.href;
    history.replaceState(null, "", "?largo=1");
    try {
      await montarMuestra();
      const destino = `Bitácora de ${CLIENTE_LARGO}`;
      expect(
        screen.getByText(`Muestra del sistema visual / Clientes / ${CLIENTE_LARGO}`),
      ).toBeTruthy();
      screen.getByRole("link", { name: destino }).focus();
      expect(
        await screen.findByText(destino, { selector: '[data-slot="tooltip-content"]' }),
      ).toBeTruthy();
      await userEvent.setup().click(screen.getByRole("button", { name: "Más" }));
      expect(within(await screen.findByRole("menu")).getByText(destino)).toBeTruthy();
    } finally {
      history.replaceState(null, "", anterior);
    }
  });

  it("R35: sin datos de operación inventados; el único número es el del contador", async () => {
    await montarMuestra();
    const numeros = new Set(document.body.textContent?.match(/\d+/g) ?? []);
    expect([...numeros]).toEqual(["9"]);
  });
});

describe("R27: recorrido con el teclado", () => {
  const ENFOCABLES =
    'a[href], button:not([disabled]), input:not([disabled]), select:not([disabled]), [tabindex]:not([tabindex="-1"]):not([disabled])';

  it("R27: el foco recorre cada control en el orden del documento y vuelve al principio", async () => {
    await montarMuestra();
    expect(
      document.querySelectorAll("[tabindex]:not([tabindex='-1']):not([tabindex='0'])"),
    ).toHaveLength(0);
    const esperados = [...document.querySelectorAll<HTMLElement>(ENFOCABLES)];
    const usuario = userEvent.setup();
    const recorridos: Element[] = [];
    for (let i = 0; i < esperados.length; i++) {
      await usuario.tab();
      recorridos.push(document.activeElement as Element);
    }
    expect(recorridos).toEqual(esperados);
    await usuario.tab();
    if (document.activeElement === document.body) await usuario.tab();
    expect(document.activeElement).toBe(esperados[0]);
  });

  it("R27: cada control interactivo mide 44 × 44 como mínimo", async () => {
    await montarMuestra();
    const chicos = [...document.querySelectorAll<HTMLElement>(ENFOCABLES)]
      .filter((e) => !/(^|\s)(min-h-11|size-11|focus:min-h-11)(\s|$)/.test(e.className))
      .map((e) => e.outerHTML.slice(0, 120));
    expect(chicos).toEqual([]);
  });

  it("R27: el menú de la cuenta se abre con el teclado, se recorre con flechas y Esc devuelve el foco", async () => {
    await montarMuestra();
    const usuario = userEvent.setup();
    const disparador = screen.getByRole("button", { name: "Menú de la cuenta" });
    disparador.focus();
    await usuario.keyboard("{Enter}");
    const menu = await screen.findByRole("menu");
    expect(within(menu).getByText(USUARIO_DE_MUESTRA)).toBeTruthy();
    expect(document.activeElement?.textContent).toBe("Mi cuenta");
    await usuario.keyboard("{ArrowDown}");
    expect(document.activeElement?.textContent).toBe("Cerrar sesión");
    await usuario.keyboard("{Escape}");
    expect(screen.queryByRole("menu")).toBeNull();
    expect(document.activeElement).toBe(disparador);
  });
});
