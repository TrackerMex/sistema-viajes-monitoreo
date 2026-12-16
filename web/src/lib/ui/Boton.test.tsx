// @vitest-environment happy-dom
// sistema-de-diseno, R7–R11: Boton sobre el button de shadcn.
import { readFileSync } from "node:fs";
import { join } from "node:path";

import { cleanup, render, screen } from "@testing-library/react";
import userEvent from "@testing-library/user-event";
import { Search } from "lucide-react";
import { afterEach, describe, expect, it, vi } from "vitest";

import { Boton, VARIANTES_BOTON, type VarianteBoton } from "./Boton";

afterEach(cleanup);

const clases = (elemento: Element) => elemento.getAttribute("class")?.split(/\s+/) ?? [];

/** La tabla de R7 (visual-direction §5): clases de cada variante. */
const TABLA: Record<VarianteBoton, string[]> = {
  principal: ["bg-acento", "text-blanco", "hover:bg-acento-hover"],
  negro: ["bg-negro", "text-blanco", "hover:bg-texto-2"],
  borde: ["bg-fondo", "text-texto", "border-borde-control", "hover:bg-control"],
  texto: ["text-texto-2", "hover:bg-control"],
  enlace: ["text-acento-hover", "hover:underline"],
  destructivo: ["bg-fondo", "text-retraso", "border-retraso", "hover:bg-retraso-bg"],
};
const VARIANTES = Object.keys(TABLA) as VarianteBoton[];

async function activarDeTresFormas(boton: HTMLElement) {
  const usuario = userEvent.setup();
  await usuario.click(boton);
  boton.focus();
  await usuario.keyboard("{Enter}");
  await usuario.keyboard(" ");
}

describe("R7: Boton y sus seis variantes", () => {
  it("R7: cada variante tiene el fondo, el texto, el borde y el hover de la tabla", () => {
    expect(Object.keys(VARIANTES_BOTON).sort()).toEqual([...VARIANTES].sort());
    for (const variante of VARIANTES) {
      render(<Boton variante={variante}>Guardar seguimiento {variante}</Boton>);
      const boton = screen.getByRole("button", { name: `Guardar seguimiento ${variante}` });
      expect(clases(boton), variante).toEqual(expect.arrayContaining(TABLA[variante]));
      if (variante === "borde" || variante === "destructivo") {
        expect(clases(boton)).not.toContain("border-transparent");
      }
      expect(clases(boton), variante).toEqual(
        expect.arrayContaining([
          "rounded-pildora",
          "min-h-11",
          "text-cuerpo-chico",
          "font-semibold",
        ]),
      );
      expect(VARIANTES_BOTON[variante].split(/\s+/)).toEqual(
        expect.arrayContaining(TABLA[variante]),
      );
    }
  });

  it("R7: principal por defecto y type=button", () => {
    render(<Boton>Ver viaje</Boton>);
    const boton = screen.getByRole("button", { name: "Ver viaje" });
    expect(boton.getAttribute("type")).toBe("button");
    expect(clases(boton)).toContain("bg-acento");
    render(<Boton type="submit">Enviar</Boton>);
    expect(screen.getByRole("button", { name: "Enviar" }).getAttribute("type")).toBe("submit");
  });

  it("R7: se activa con clic, Enter y Espacio", async () => {
    const accion = vi.fn();
    render(<Boton onClick={accion}>Guardar seguimiento</Boton>);
    await activarDeTresFormas(screen.getByRole("button", { name: "Guardar seguimiento" }));
    expect(accion).toHaveBeenCalledTimes(3);
  });

  it("R7: ningún tamaño de lib/ui/shadcn/button.tsx mide menos de 44 px", () => {
    const fuente = readFileSync(join(import.meta.dirname, "shadcn/button.tsx"), "utf8");
    const tamanos = /size:\s*\{([^}]*)\}/.exec(fuente)?.[1] ?? "";
    const entradas = [...tamanos.matchAll(/^\s*"?([\w-]+)"?:\s*"([^"]*)"/gm)];
    expect(entradas.map(([, nombre]) => nombre)).toEqual(["default", "icon"]);
    for (const [, nombre, valor = ""] of entradas) {
      expect(valor, nombre).toMatch(/(^|\s)(min-h-11|size-11)(\s|$)/);
      const alturas = [...valor.matchAll(/(?:^|\s)(?:h|min-h|size)-(\d+(?:\.\d+)?)(?=\s|$)/g)];
      for (const [, n = "0"] of alturas)
        expect(Number(n), `${nombre}: ${valor}`).toBeGreaterThanOrEqual(11);
    }
  });

  it("R7: el texto largo se parte en líneas, sin whitespace-nowrap", () => {
    render(<Boton>Guardar el seguimiento del viaje con un texto que no cabe en una línea</Boton>);
    const boton = screen.getByRole("button");
    expect(clases(boton)).not.toContain("whitespace-nowrap");
    expect(clases(boton)).not.toContain("truncate");
  });
});

describe("R8: foco visible en Boton", () => {
  it("R8: todas las variantes ponen el foco visible con focus-visible:foco", async () => {
    const usuario = userEvent.setup();
    for (const variante of VARIANTES) {
      render(<Boton variante={variante}>Foco {variante}</Boton>);
    }
    for (const variante of VARIANTES) {
      await usuario.tab();
      const boton = screen.getByRole("button", { name: `Foco ${variante}` });
      expect(document.activeElement).toBe(boton);
      expect(clases(boton)).toContain("focus-visible:foco");
    }
  });
});

describe("R9: Boton deshabilitado", () => {
  it("R9: disabled nativo, control y texto-tenue, sin hover ni opacidad", () => {
    for (const variante of VARIANTES) {
      render(
        <Boton variante={variante} disabled>
          Deshabilitado {variante}
        </Boton>,
      );
      const boton = screen.getByRole("button", { name: `Deshabilitado ${variante}` });
      expect(boton.hasAttribute("disabled"), variante).toBe(true);
      expect(clases(boton)).toEqual(
        expect.arrayContaining([
          "disabled:bg-control",
          "disabled:text-texto-tenue",
          "disabled:pointer-events-none",
        ]),
      );
      expect(clases(boton).filter((c) => c.includes("opacity"))).toEqual([]);
    }
  });

  it("R9: no llama a su acción con clic, Enter ni Espacio", async () => {
    const accion = vi.fn();
    render(
      <Boton onClick={accion} disabled>
        Guardar seguimiento
      </Boton>,
    );
    await activarDeTresFormas(screen.getByRole("button", { name: "Guardar seguimiento" }));
    expect(accion).not.toHaveBeenCalled();
  });
});

describe("R10: Boton cargando", () => {
  it("R10: conserva su texto, muestra el indicador oculto y marca aria-busy y aria-disabled", () => {
    render(
      <Boton cargando icono={Search}>
        Buscar viaje
      </Boton>,
    );
    const boton = screen.getByRole("button", { name: "Buscar viaje" });
    expect(boton.getAttribute("aria-busy")).toBe("true");
    expect(boton.getAttribute("aria-disabled")).toBe("true");
    expect(boton.hasAttribute("disabled")).toBe(false);
    const indicador = boton.querySelector('[data-slot="spinner"]');
    expect(indicador?.getAttribute("aria-hidden")).toBe("true");
    expect(indicador?.getAttribute("role")).toBeNull();
    expect(clases(indicador as Element)).toEqual(
      expect.arrayContaining(["animate-spin", "motion-reduce:animate-none"]),
    );
    // El indicador ocupa el lugar del ícono: el ícono no se dibuja.
    expect(boton.querySelectorAll("svg")).toHaveLength(1);
  });

  it("R10: sin ícono, el indicador va antes del texto visible y el relleno cede su ancho", () => {
    const { rerender } = render(<Boton>Guardar seguimiento</Boton>);
    const medida = (c: string[], prefijo: string) =>
      Number(c.find((x) => x.startsWith(prefijo))?.slice(prefijo.length) ?? Number.NaN);
    const normal = clases(screen.getByRole("button", { name: "Guardar seguimiento" }));
    rerender(<Boton cargando>Guardar seguimiento</Boton>);
    const boton = screen.getByRole("button", { name: "Guardar seguimiento" });
    const indicador = boton.querySelector('[data-slot="spinner"]') as Element;
    const texto = screen.getByText("Guardar seguimiento");
    // En flujo, antes del texto, que se sigue viendo.
    expect(indicador.nextElementSibling).toBe(texto);
    expect(clases(indicador)).not.toContain("absolute");
    expect(clases(indicador)).toEqual(expect.arrayContaining(["size-5", "shrink-0"]));
    expect(clases(texto).some((c) => c.startsWith("opacity-"))).toBe(false);
    expect(boton.textContent).toBe("Guardar seguimiento");
    // Mismo ancho: el relleno de los dos lados baja lo que miden el indicador y el espacio.
    const cargando = clases(boton);
    expect(medida(cargando, "px-")).toBeLessThan(medida(normal, "px-"));
    expect(
      2 * medida(cargando, "px-") + medida(clases(indicador), "size-") + medida(cargando, "gap-"),
    ).toBe(2 * medida(normal, "px-"));
  });

  it("R10, R7: el ícono y el indicador junto al texto llevan data-icon=inline-start", () => {
    const { rerender } = render(<Boton icono={Search}>Buscar viaje</Boton>);
    const boton = screen.getByRole("button", { name: "Buscar viaje" });
    expect(boton.querySelector("svg")?.getAttribute("data-icon")).toBe("inline-start");
    rerender(<Boton cargando>Buscar viaje</Boton>);
    expect(boton.querySelector('[data-slot="spinner"]')?.getAttribute("data-icon")).toBe(
      "inline-start",
    );
    rerender(<Boton icono={Search} etiqueta="Buscar" />);
    expect(
      screen
        .getByRole("button", { name: "Buscar" })
        .querySelector("svg")
        ?.hasAttribute("data-icon"),
    ).toBe(false);
  });

  it("R10: sigue siendo enfocable y no llama a su acción con clic, Enter ni Espacio", async () => {
    const accion = vi.fn();
    const usuario = userEvent.setup();
    render(
      <Boton onClick={accion} cargando>
        Guardar seguimiento
      </Boton>,
    );
    await usuario.tab();
    const boton = screen.getByRole("button", { name: "Guardar seguimiento" });
    expect(document.activeElement).toBe(boton);
    await activarDeTresFormas(boton);
    expect(accion).not.toHaveBeenCalled();
  });
});

describe("R11: Boton solo con ícono", () => {
  it("R11: etiqueta en aria-label, 44 × 44 e ícono de 20 px oculto", () => {
    render(<Boton icono={Search} etiqueta="Buscar" variante="borde" />);
    const boton = screen.getByRole("button", { name: "Buscar" });
    expect(boton.getAttribute("aria-label")).toBe("Buscar");
    expect(clases(boton)).toContain("size-11");
    const icono = boton.querySelector("svg");
    expect(icono?.getAttribute("aria-hidden")).toBe("true");
    expect(clases(icono as Element)).toContain("size-5");
  });

  it("R11: el tipo exige la etiqueta cuando no hay texto", () => {
    // @ts-expect-error: un Boton solo con ícono necesita `etiqueta`.
    render(<Boton icono={Search} />);
    // @ts-expect-error: ni texto ni ícono.
    render(<Boton />);
    expect(true).toBe(true);
  });
});
