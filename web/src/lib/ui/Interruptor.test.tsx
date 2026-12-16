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
