// @vitest-environment happy-dom
// migracion-escritura-monitoreo, R30–R42, DISENO: Casilla sobre Base UI
// Checkbox con foco visible, objetivo 44x44 y tokens del sistema visual.
import { cleanup, fireEvent, render, screen } from "@testing-library/react";
import { afterEach, describe, expect, it, vi } from "vitest";

import { Casilla } from "./Casilla";

afterEach(cleanup);

const clases = (elemento: Element | null | undefined) =>
  elemento?.getAttribute("class")?.split(/\s+/) ?? [];

describe("R42: Casilla", () => {
  it("muestra la etiqueta asociada, alterna con clic y conserva foco visible y objetivo de 44 px", () => {
    const alCambiar = vi.fn();
    render(<Casilla etiqueta="Tramo 1 (León → Querétaro)" marcada={false} alCambiar={alCambiar} />);

    const casilla = screen.getByRole("checkbox", { name: "Tramo 1 (León → Querétaro)" });
    expect(casilla.getAttribute("aria-checked")).toBe("false");
    expect(clases(casilla)).toEqual(
      expect.arrayContaining([
        "border-borde-control",
        "bg-fondo",
        "focus-visible:foco",
        "data-checked:bg-acento",
      ]),
    );

    const contenedor = casilla.closest("label");
    expect(clases(contenedor)).toEqual(expect.arrayContaining(["min-h-11", "min-w-11"]));

    fireEvent.click(casilla);
    expect(alCambiar).toHaveBeenCalledWith(true);
  });

  it("muestra el indicador al estar marcada y respeta deshabilitado", () => {
    const alCambiar = vi.fn();
    const { rerender } = render(
      <Casilla etiqueta="Aceptar" marcada={true} alCambiar={alCambiar} />,
    );

    const casilla = screen.getByRole("checkbox", { name: "Aceptar" });
    expect(casilla.getAttribute("aria-checked")).toBe("true");
    expect(casilla.querySelector("svg")).toBeTruthy();

    rerender(<Casilla etiqueta="Aceptar" marcada={true} deshabilitado alCambiar={alCambiar} />);
    expect(casilla.getAttribute("aria-disabled")).toBe("true");
    fireEvent.click(casilla);
    expect(alCambiar).not.toHaveBeenCalled();
  });
});
