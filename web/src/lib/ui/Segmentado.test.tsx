// @vitest-environment happy-dom
// pantalla-detalle-viaje, R9-R17: Segmentado sobre shadcn/tabs.
import { cleanup, render, screen } from "@testing-library/react";
import userEvent from "@testing-library/user-event";
import { afterEach, describe, expect, it, vi } from "vitest";

import { Segmentado } from "./Segmentado";

afterEach(cleanup);

const OPCIONES = [
  { valor: 1, texto: "Tramo 1" },
  { valor: 2, texto: "Tramo 2" },
  { valor: 3, texto: "Tramo 3" },
];

const clases = (elemento: Element | null | undefined) =>
  elemento?.getAttribute("class")?.split(/\s+/) ?? [];

describe("Segmentado", () => {
  it("R9: dibuja un boton por opcion, la elegida con aria-pressed=true", () => {
    render(<Segmentado opciones={OPCIONES} valor={2} alCambiar={vi.fn()} />);
    expect(screen.getByRole("button", { name: "Tramo 1" }).getAttribute("aria-pressed")).toBe(
      "false",
    );
    expect(screen.getByRole("button", { name: "Tramo 2" }).getAttribute("aria-pressed")).toBe(
      "true",
    );
    expect(screen.getByRole("button", { name: "Tramo 3" }).getAttribute("aria-pressed")).toBe(
      "false",
    );
  });

  it("R9: sin problemas de roles de tabs (sin tablist ni tab): son botones toggle", () => {
    render(<Segmentado opciones={OPCIONES} valor={1} alCambiar={vi.fn()} />);
    expect(screen.queryByRole("tablist")).toBeNull();
    expect(screen.queryByRole("tab")).toBeNull();
    expect(screen.queryByRole("tabpanel")).toBeNull();
  });

  it("R9: pulsar una opcion llama a alCambiar con su numero y no con el ya elegido", async () => {
    const alCambiar = vi.fn();
    render(<Segmentado opciones={OPCIONES} valor={1} alCambiar={alCambiar} />);
    await userEvent.setup().click(screen.getByRole("button", { name: "Tramo 3" }));
    expect(alCambiar).toHaveBeenCalledTimes(1);
    expect(alCambiar).toHaveBeenCalledWith(3);
    await userEvent.setup().click(screen.getByRole("button", { name: "Tramo 1" }));
    expect(alCambiar).toHaveBeenCalledTimes(1);
  });

  it("R9: las flechas mueven el foco entre opciones en orden", async () => {
    render(<Segmentado opciones={OPCIONES} valor={1} alCambiar={vi.fn()} />);
    const primero = screen.getByRole("button", { name: "Tramo 1" });
    const segundo = screen.getByRole("button", { name: "Tramo 2" });
    const tercero = screen.getByRole("button", { name: "Tramo 3" });
    primero.focus();
    expect(document.activeElement).toBe(primero);
    await userEvent.setup().keyboard("{ArrowRight}");
    expect(document.activeElement).toBe(segundo);
    await userEvent.setup().keyboard("{ArrowRight}");
    expect(document.activeElement).toBe(tercero);
  });

  it("R17: cada opcion mide al menos 44 px y tiene foco visible", () => {
    render(<Segmentado opciones={OPCIONES} valor={1} alCambiar={vi.fn()} />);
    for (const opcion of OPCIONES) {
      const boton = screen.getByRole("button", { name: opcion.texto });
      expect(clases(boton), opcion.texto).toEqual(
        expect.arrayContaining(["min-h-11", "focus-visible:foco"]),
      );
    }
  });

  it("R17: la opcion elegida se distingue con fondo y borde acento, no solo con color", () => {
    render(<Segmentado opciones={OPCIONES} valor={2} alCambiar={vi.fn()} />);
    const elegida = screen.getByRole("button", { name: "Tramo 2" });
    expect(clases(elegida)).toEqual(
      expect.arrayContaining(["aria-pressed:bg-fondo", "aria-pressed:border-acento"]),
    );
    const otra = screen.getByRole("button", { name: "Tramo 1" });
    expect(otra.getAttribute("aria-pressed")).toBe("false");
  });

  it("R9: sin opciones no dibuja botones", () => {
    render(<Segmentado opciones={[]} valor={1} alCambiar={vi.fn()} />);
    expect(screen.queryByRole("button")).toBeNull();
  });
});
