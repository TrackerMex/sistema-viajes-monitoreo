// @vitest-environment happy-dom
// sistema-de-diseno, R24, R39, R40 y R41: MarcoApp (riel y barra inferior en
// un solo nav, destinos, «Más» y menú de la cuenta) y PantallaDePaso.
import { cleanup, render, screen, within } from "@testing-library/react";
import userEvent from "@testing-library/user-event";
import {
  BookOpen,
  ChartColumn,
  FileText,
  LayoutGrid,
  MapPinned,
  OctagonAlert,
  Package,
  Send,
} from "lucide-react";
import { afterEach, describe, expect, it, vi } from "vitest";

import { MarcoApp, type Destino } from "./MarcoApp";
import { valorDeToken } from "./tokens";
import { PantallaDePaso } from "./PantallaDePaso";
import { montarConRouter } from "./prueba/router";

afterEach(cleanup);

const clases = (elemento: Element | null | undefined) =>
  elemento?.getAttribute("class")?.split(/\s+/) ?? [];

/** Los siete destinos de monitoreo de la muestra, en dos grupos. */
const SIETE: Destino[][] = [
  [
    { nombre: "Inicio", a: "/inicio", icono: LayoutGrid },
    { nombre: "Viajes", a: "/viajes", icono: Package },
    { nombre: "Despacho", a: "/despacho", icono: Send },
    { nombre: "Seguimiento en vivo", a: "/seguimiento", icono: MapPinned },
  ],
  [
    {
      nombre: "Incidencias",
      a: "/incidencias",
      icono: OctagonAlert,
      contador: { valor: 9, texto: "9 sin cerrar" },
    },
    { nombre: "Bitácora", a: "/bitacora", icono: BookOpen },
    { nombre: "KPIs", a: "/kpis", icono: ChartColumn },
  ],
];

async function montarMarco(
  destinos: Destino[][] = SIETE,
  inicial = "/inicio",
  nombre = "Ana Pérez",
  acciones = { alAbrirMiCuenta: vi.fn(), alCerrarSesion: vi.fn() },
) {
  const router = await montarConRouter(
    () => (
      <MarcoApp usuario={{ nombre }} destinos={destinos} {...acciones}>
        <h1>Contenido de la página</h1>
      </MarcoApp>
    ),
    inicial,
  );
  return { router, ...acciones };
}

describe("R24: MarcoApp y PantallaDePaso", () => {
  it("R24: un solo nav «Navegación principal», barra abajo en celular y riel de 80 px desde md", async () => {
    await montarMarco();
    const navs = screen.getAllByRole("navigation");
    expect(navs).toHaveLength(1);
    const nav = screen.getByRole("navigation", { name: "Navegación principal" });
    expect(clases(nav)).toEqual(
      expect.arrayContaining([
        "fixed",
        "bottom-0",
        "barra-segura",
        "border-t",
        "border-borde",
        "bg-fondo",
        "md:w-riel",
        "md:bg-tarjeta",
        "md:border-r",
        "md:border-t-0",
        "md:flex-col",
      ]),
    );
    expect(clases(nav.closest(".min-h-dvh"))).toContain("bg-fondo");
  });

  it("R24: en el riel, el logo en un enlace «TrackerMex» al primer destino, luego los destinos y el menú", async () => {
    await montarMarco();
    const nav = screen.getByRole("navigation");
    const logo = within(nav).getByRole("link", { name: "TrackerMex" });
    expect(logo.getAttribute("href")).toBe("/inicio");
    expect(clases(logo)).toContain("max-md:hidden");
    expect(logo.querySelector("img")?.getAttribute("alt")).toBe("");
    const enlaces = within(nav).getAllByRole("link");
    expect(enlaces[0]).toBe(logo);
    const menu = within(nav).getByRole("button", { name: "Menú de la cuenta" });
    const ultimoDestino = enlaces.at(-1) as HTMLElement;
    expect(
      ultimoDestino.compareDocumentPosition(menu) & Node.DOCUMENT_POSITION_FOLLOWING,
    ).toBeTruthy();
  });

  it("R24: el contenido va en main#contenido, sin quedar tapado por el riel ni la barra", async () => {
    await montarMarco();
    const main = screen.getByRole("main");
    expect(main.id).toBe("contenido");
    expect(clases(main)).toEqual(
      expect.arrayContaining([
        "md:pl-riel",
        "relleno-barra-inferior",
        "md:pb-0",
        "max-md:**:margen-barra-inferior",
      ]),
    );
    expect(within(main).getByRole("heading", { name: "Contenido de la página" })).toBeTruthy();
  });

  it("R24: el aviso opcional va al principio del main, antes de los hijos", async () => {
    await montarConRouter(
      () => (
        <MarcoApp
          usuario={{ nombre: "Ana Pérez" }}
          destinos={SIETE}
          alAbrirMiCuenta={() => {}}
          alCerrarSesion={() => {}}
          aviso={<p>Datos de prueba: la copia se importó ayer.</p>}
        >
          <h1>Contenido de la página</h1>
        </MarcoApp>
      ),
      "/inicio",
    );
    const main = screen.getByRole("main");
    const aviso = within(main).getByText("Datos de prueba: la copia se importó ayer.");
    const titulo = within(main).getByRole("heading", { name: "Contenido de la página" });
    expect(aviso.compareDocumentPosition(titulo) & Node.DOCUMENT_POSITION_FOLLOWING).toBeTruthy();
    // El primer hijo del contenedor de la página, con su espacio debajo.
    const contenedor = titulo.parentElement;
    expect(contenedor?.firstElementChild?.contains(aviso)).toBe(true);
    expect(clases(contenedor?.firstElementChild)).toContain("mb-6");
  });

  it("R24: sin aviso, el main solo tiene a los hijos", async () => {
    await montarMarco();
    const contenedor = screen.getByRole("heading", {
      name: "Contenido de la página",
    }).parentElement;
    expect(contenedor?.children).toHaveLength(1);
  });

  it("R24: «Ir al contenido» es el primer elemento enfocable y solo se ve con el foco", async () => {
    await montarMarco();
    await userEvent.setup().tab();
    const salto = screen.getByRole("link", { name: "Ir al contenido" });
    expect(document.activeElement).toBe(salto);
    expect(salto.getAttribute("href")).toBe("#contenido");
    expect(clases(salto)).toEqual(
      expect.arrayContaining([
        "sr-only",
        "focus:not-sr-only",
        "focus:min-h-11",
        "focus-visible:foco",
      ]),
    );
  });

  it("R24: PantallaDePaso en fondo, con el logo arriba como imagen y el contenido en ancho de lectura", () => {
    render(
      <PantallaDePaso>
        <p>No se pudo cargar tu sesión.</p>
      </PantallaDePaso>,
    );
    const logo = screen.getByRole("img", { name: "TrackerMex" });
    expect(logo.closest("a")).toBeNull();
    expect(screen.queryAllByRole("link")).toHaveLength(0);
    const contenido = screen.getByText("No se pudo cargar tu sesión.").parentElement;
    expect(clases(contenido)).toEqual(expect.arrayContaining(["max-w-prose", "mx-auto"]));
    expect(
      logo.compareDocumentPosition(screen.getByText("No se pudo cargar tu sesión.")) &
        Node.DOCUMENT_POSITION_FOLLOWING,
    ).toBeTruthy();
    expect(clases(contenido?.closest(".min-h-dvh"))).toContain("bg-fondo");
  });
});

describe("R39: destinos del marco", () => {
  it("R39: cada destino es un enlace con su nombre, ícono de 20 px oculto, 44 × 44, radio icono y foco", async () => {
    await montarMarco();
    for (const destino of SIETE.flat()) {
      const nombre = destino.contador
        ? `${destino.nombre}, ${destino.contador.texto}`
        : destino.nombre;
      const enlace = screen.getByRole("link", { name: nombre });
      expect(enlace.getAttribute("href")).toBe(destino.a);
      expect(clases(enlace), destino.nombre).toEqual(
        expect.arrayContaining(["size-11", "rounded-icono", "focus-visible:foco"]),
      );
      const icono = enlace.querySelector("svg");
      expect(icono?.getAttribute("aria-hidden")).toBe("true");
      expect(clases(icono)).toContain("size-5");
    }
  });

  it("R39: un separador entre grupos", async () => {
    await montarMarco();
    const nav = screen.getByRole("navigation");
    expect(within(nav).getAllByRole("separator")).toHaveLength(1);
  });

  it("R39: el activo lleva aria-current, fondo, ícono acento e indicador de 3 px; los demás no", async () => {
    await montarMarco(SIETE, "/viajes");
    const activo = screen.getByRole("link", { name: "Viajes" });
    expect(activo.getAttribute("aria-current")).toBe("page");
    const inactivo = screen.getByRole("link", { name: "Inicio" });
    expect(inactivo.getAttribute("aria-current")).toBeNull();
    for (const enlace of [activo, inactivo]) {
      expect(clases(enlace)).toEqual(
        expect.arrayContaining([
          "text-texto-2",
          "hover:bg-control",
          "aria-[current=page]:bg-fondo",
          "aria-[current=page]:text-acento",
          "aria-[current=page]:before:bg-acento",
          "md:aria-[current=page]:before:w-0.75",
          "max-md:aria-[current=page]:before:h-0.75",
        ]),
      );
    }
  });

  it("R39: el indicador cae justo en el borde izquierdo del riel y en el borde de arriba de la barra", async () => {
    await montarMarco(SIETE, "/viajes");
    const enlace = screen.getByRole("link", { name: "Viajes" });
    const nav = screen.getByRole("navigation", { name: "Navegación principal" });
    // El nav centra sus hijos sin relleno lateral en el riel y sin relleno
    // vertical en la barra; ni el ul ni el li tienen ancho ni alto propios.
    expect(clases(nav)).toEqual(expect.arrayContaining(["items-center", "md:px-0"]));
    expect(clases(nav).filter((c) => /^(?:md:)?py-/.test(c))).toEqual(["md:py-4"]);
    for (const contenedor of [enlace.closest("li"), enlace.closest("ul")]) {
      expect(clases(contenedor).filter((c) => /(?:^|:)(?:w|h|size|p[xy]?)-/.test(c))).toEqual([]);
    }
    expect(clases(enlace)).toContain("size-11");
    // El enlace (44 px) queda centrado: su borde está a (riel − 44) / 2 del
    // borde del riel y a (barra − 44) / 2 del borde de la barra. El indicador
    // se corre lo mismo hacia afuera.
    const rem = (token: string) => Number.parseFloat(valorDeToken(token));
    const paso = rem("--spacing");
    const enlaceRem = 11 * paso;
    const izquierda = (rem("--spacing-riel") - enlaceRem) / 2 / paso;
    const arriba = (rem("--spacing-barra-inferior") - enlaceRem) / 2 / paso;
    expect(clases(enlace)).toEqual(
      expect.arrayContaining([
        `md:aria-[current=page]:before:-left-${izquierda}`,
        `max-md:aria-[current=page]:before:-top-${arriba}`,
      ]),
    );
  });

  it("R39: el tooltip con el nombre aparece con el foco y al pasar el ratón, en negro y blanco, solo en el riel", async () => {
    await montarMarco();
    const usuario = userEvent.setup();
    const enlace = screen.getByRole("link", { name: "Despacho" });
    enlace.focus();
    const tooltip = await screen.findByText("Despacho", {
      selector: '[data-slot="tooltip-content"]',
    });
    expect(clases(tooltip)).toEqual(
      expect.arrayContaining(["bg-negro", "text-blanco", "max-md:hidden", "wrap-break-word"]),
    );
    await usuario.hover(screen.getByRole("link", { name: "Bitácora" }));
    expect(
      await screen.findByText("Bitácora", { selector: '[data-slot="tooltip-content"]' }),
    ).toBeTruthy();
  });

  it("R39: el contador va en blanco sobre retraso, en píldora, oculto y sumado al nombre; 99+ desde 100", async () => {
    const conCien: Destino[][] = [
      [
        { nombre: "Inicio", a: "/inicio", icono: LayoutGrid },
        {
          nombre: "Incidencias",
          a: "/incidencias",
          icono: OctagonAlert,
          contador: { valor: 120, texto: "120 sin cerrar" },
        },
      ],
    ];
    await montarMarco(conCien);
    const enlace = screen.getByRole("link", { name: "Incidencias, 120 sin cerrar" });
    const contador = enlace.querySelector('[data-slot="badge"]');
    expect(contador?.textContent).toBe("99+");
    expect(contador?.getAttribute("aria-hidden")).toBe("true");
    expect(clases(contador)).toEqual(
      expect.arrayContaining(["bg-retraso", "text-blanco", "rounded-pildora"]),
    );
  });
});

describe("R40: «Más» en la barra inferior", () => {
  it("R40: con siete destinos, del quinto en adelante se esconden en celular y «Más» los ofrece", async () => {
    const { router } = await montarMarco();
    const todos = SIETE.flat();
    todos.forEach((destino, i) => {
      const nombre = destino.contador
        ? `${destino.nombre}, ${destino.contador.texto}`
        : destino.nombre;
      const item = screen.getByRole("link", { name: nombre }).closest("li");
      expect(clases(item).includes("max-md:hidden"), destino.nombre).toBe(i >= 4);
    });
    const mas = screen.getByRole("button", { name: "Más" });
    expect(clases(mas)).toEqual(
      expect.arrayContaining(["md:hidden", "size-11", "focus-visible:foco"]),
    );
    expect(mas.querySelector("svg.lucide-ellipsis")).toBeTruthy();

    const usuario = userEvent.setup();
    await usuario.click(mas);
    const menu = await screen.findByRole("menu");
    const elementos = within(menu).getAllByRole("menuitem");
    expect(elementos.map((e) => e.getAttribute("aria-label") ?? e.textContent)).toEqual([
      "Incidencias, 9 sin cerrar",
      "Bitácora",
      "KPIs",
    ]);
    expect(within(menu).getByRole("menuitem", { name: "Incidencias, 9 sin cerrar" })).toBeTruthy();
    for (const elemento of elementos) {
      expect(clases(elemento)).toContain("min-h-11");
      expect(clases(elemento.querySelector("svg"))).toContain("size-4");
    }
    await usuario.click(within(menu).getByRole("menuitem", { name: /KPIs/ }));
    expect(router.state.location.pathname).toBe("/kpis");
  });

  it("R40: con cinco destinos o menos no hay «Más» y todos se ven en celular", async () => {
    await montarMarco([SIETE[0] ?? [], [{ nombre: "Informes", a: "/informes", icono: FileText }]]);
    expect(screen.queryByRole("button", { name: "Más" })).toBeNull();
    for (const item of screen.getByRole("navigation").querySelectorAll("li")) {
      expect(clases(item)).not.toContain("max-md:hidden");
    }
  });
});

describe("R41: menú de la cuenta", () => {
  it("R41: el disparador es un botón de 44 × 44 con el avatar decorativo", async () => {
    await montarMarco();
    const disparador = screen.getByRole("button", { name: "Menú de la cuenta" });
    expect(clases(disparador)).toEqual(
      expect.arrayContaining(["size-11", "rounded-pildora", "focus-visible:foco"]),
    );
    const avatar = disparador.querySelector('[data-slot="avatar"]');
    expect(avatar?.getAttribute("aria-hidden")).toBe("true");
    expect(avatar?.textContent).toBe("AP");
  });

  it("R41: se abre con clic, Enter, Espacio y flecha abajo; nombre como texto y dos elementos de 44 px", async () => {
    await montarMarco();
    const usuario = userEvent.setup();
    const disparador = screen.getByRole("button", { name: "Menú de la cuenta" });
    for (const abrir of [() => usuario.click(disparador), "{Enter}", " ", "{ArrowDown}"]) {
      if (typeof abrir === "string") {
        disparador.focus();
        await usuario.keyboard(abrir);
      } else {
        await abrir();
      }
      const menu = await screen.findByRole("menu");
      const nombre = within(menu).getByText("Ana Pérez");
      expect(nombre.closest('[role="menuitem"]')).toBeNull();
      const elementos = within(menu).getAllByRole("menuitem");
      expect(elementos.map((e) => e.textContent)).toEqual(["Mi cuenta", "Cerrar sesión"]);
      for (const elemento of elementos) {
        expect(clases(elemento)).toEqual(
          expect.arrayContaining([
            "min-h-11",
            "data-highlighted:bg-control",
            "data-highlighted:foco-dentro",
          ]),
        );
        // Íconos de 16 px en los menús (visual-direction §3).
        expect(clases(elemento.querySelector("svg"))).toContain("size-4");
      }
      await usuario.keyboard("{Escape}");
      expect(screen.queryByRole("menu")).toBeNull();
      expect(document.activeElement).toBe(disparador);
    }
  });

  it("R41: las flechas resaltan los elementos y cada uno llama a su acción", async () => {
    const { alAbrirMiCuenta, alCerrarSesion } = await montarMarco();
    const usuario = userEvent.setup();
    const disparador = screen.getByRole("button", { name: "Menú de la cuenta" });
    disparador.focus();
    await usuario.keyboard("{ArrowDown}");
    await screen.findByRole("menu");
    await usuario.keyboard("{ArrowDown}");
    expect(document.activeElement?.textContent).toBe("Cerrar sesión");
    expect(document.activeElement?.hasAttribute("data-highlighted")).toBe(true);
    await usuario.keyboard("{Enter}");
    expect(alCerrarSesion).toHaveBeenCalledTimes(1);
    await usuario.click(disparador);
    await usuario.click(await screen.findByRole("menuitem", { name: "Mi cuenta" }));
    expect(alAbrirMiCuenta).toHaveBeenCalledTimes(1);
  });

  it("R41, R25: el nombre largo del usuario se parte en el menú", async () => {
    const largo = "María Guadalupe de los Ángeles Hernández Villaseñor";
    await montarMarco(SIETE, "/inicio", largo);
    await userEvent.setup().click(screen.getByRole("button", { name: "Menú de la cuenta" }));
    const nombre = within(await screen.findByRole("menu")).getByText(largo);
    expect(clases(nombre)).toContain("wrap-break-word");
  });
});
