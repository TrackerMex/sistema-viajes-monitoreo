// @vitest-environment happy-dom
// sistema-de-diseno, R23: Aviso sobre el alert de shadcn.
import { cleanup, render, screen } from "@testing-library/react";
import { afterEach, describe, expect, it } from "vitest";

import { Aviso, TONOS_AVISO } from "./Aviso";
import { Boton } from "./Boton";

afterEach(cleanup);

const clases = (elemento: Element | null | undefined) =>
  elemento?.getAttribute("class")?.split(/\s+/) ?? [];

describe("R23: Aviso", () => {
  it("R23: error con retraso-bg, CircleAlert en retraso y role=alert", () => {
    render(<Aviso tono="error">No se pudo cargar tu sesión.</Aviso>);
    const aviso = screen.getByRole("alert");
    const contenedor = aviso.closest('[data-slot="alert"]');
    expect(clases(contenedor)).toEqual(
      expect.arrayContaining(["bg-retraso-bg", "text-texto", "rounded-chip"]),
    );
    const icono = contenedor?.querySelector("svg");
    // 16 px, como todo ícono de aviso (visual-direction §3).
    expect(clases(icono)).toEqual(
      expect.arrayContaining(["lucide-circle-alert", "text-retraso", "size-4"]),
    );
    expect(icono?.getAttribute("aria-hidden")).toBe("true");
    expect(aviso.textContent).toContain("No se pudo cargar tu sesión.");
  });

  it("R23: informativo con tarjeta, Info en texto-2 y sin región viva", () => {
    const { container } = render(<Aviso tono="info">Esta sección es solo para clientes.</Aviso>);
    expect(screen.queryByRole("alert")).toBeNull();
    expect(screen.queryByRole("status")).toBeNull();
    expect(container.querySelector("[aria-live]")).toBeNull();
    const contenedor = container.querySelector('[data-slot="alert"]');
    expect(clases(contenedor)).toContain("bg-tarjeta");
    expect(clases(contenedor?.querySelector("svg") ?? null)).toEqual(
      expect.arrayContaining(["lucide-info", "text-texto-2"]),
    );
  });

  it("R23: éxito con ok-bg, CircleCheck en ok y role=status", () => {
    render(
      <Aviso tono="exito" titulo="Seguimiento guardado">
        Quedó en la bitácora del viaje.
      </Aviso>,
    );
    const aviso = screen.getByRole("status");
    const contenedor = aviso.closest('[data-slot="alert"]');
    expect(clases(contenedor)).toContain("bg-ok-bg");
    expect(clases(contenedor?.querySelector("svg") ?? null)).toEqual(
      expect.arrayContaining(["lucide-circle-check", "text-ok"]),
    );
    expect(aviso.textContent).toContain("Seguimiento guardado");
  });

  it("R23: tiene un espacio para acciones y los mapas de tonos", () => {
    render(
      <Aviso tono="error" acciones={<Boton>Reintentar</Boton>}>
        No se pudo cargar tu sesión.
      </Aviso>,
    );
    expect(screen.getByRole("button", { name: "Reintentar" })).toBeTruthy();
    expect(Object.keys(TONOS_AVISO).sort()).toEqual(["error", "exito", "info"]);
  });
});
