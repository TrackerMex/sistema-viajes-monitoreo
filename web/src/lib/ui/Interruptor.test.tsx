// @vitest-environment happy-dom
import { cleanup, fireEvent, render, screen } from "@testing-library/react";
import { afterEach, describe, expect, it, vi } from "vitest";

import { Interruptor } from "./Interruptor";

afterEach(cleanup);

describe("R13: Interruptor", () => {
  it("R13: se lee como interruptor con su etiqueta y cambia al pulsarlo", () => {
    const alCambiar = vi.fn();
    render(<Interruptor etiqueta="Mapa de la ruta" marcada alCambiar={alCambiar} />);
    const interruptor = screen.getByRole("switch", { name: "Mapa de la ruta" });
    expect(interruptor.getAttribute("aria-checked")).toBe("true");
    fireEvent.click(interruptor);
    expect(alCambiar).toHaveBeenCalledWith(false);
  });

  it("R13: apagado lleva borde-control, encendido acento, área de 44 × 44 y foco visible", () => {
    const alCambiar = vi.fn();
    const { rerender } = render(
      <Interruptor etiqueta="Mapa de la ruta" marcada={false} alCambiar={alCambiar} />,
    );
    let interruptor = screen.getByRole("switch", { name: "Mapa de la ruta" });
    // Apagado: borde de control (el fondo de acento va solo en data-checked).
    expect(interruptor.className).toContain("border-borde-control");
    // El área completa (etiqueta + control) es el objetivo de 44 × 44 (R13):
    // el label envuelve al switch y es quien mide al menos 44 en ambos ejes.
    const area = interruptor.closest("label");
    expect(area).toBeTruthy();
    expect(area?.className).toContain("min-h-11");
    expect(area?.className).toContain("min-w-11");
    // Foco visible de 2 px en acento (la utilidad `foco` de tokens.css).
    expect(interruptor.className).toContain("focus-visible:foco");

    rerender(<Interruptor etiqueta="Mapa de la ruta" marcada alCambiar={alCambiar} />);
    interruptor = screen.getByRole("switch", { name: "Mapa de la ruta" });
    // Encendido: fondo de acento (data-checked) y su borde.
    expect(interruptor.className).toContain("data-checked:bg-acento");
    expect(interruptor.className).toContain("data-checked:border-borde");
  });

  it("R13: deshabilitado no cambia y conserva su etiqueta visible", () => {
    const alCambiar = vi.fn();
    render(
      <Interruptor
        etiqueta="Nombre del operador"
        marcada={false}
        deshabilitado
        alCambiar={alCambiar}
      />,
    );
    const interruptor = screen.getByRole("switch", { name: "Nombre del operador" });
    expect(
      interruptor.hasAttribute("data-disabled") ||
        interruptor.getAttribute("aria-disabled") === "true",
    ).toBe(true);
    fireEvent.click(interruptor);
    expect(alCambiar).not.toHaveBeenCalled();
  });
});
