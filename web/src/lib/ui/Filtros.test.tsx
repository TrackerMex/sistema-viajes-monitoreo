// @vitest-environment happy-dom
// pantalla-despacho, R4, R7, R14 y R15: Filtros sobre el toggle-group de
// shadcn (variantes adaptadas en shadcn/toggle.tsx y toggle-group.tsx).
import { cleanup, render, screen } from "@testing-library/react";
import userEvent from "@testing-library/user-event";
import { afterEach, describe, expect, it, vi } from "vitest";

import { Filtros } from "./Filtros";

afterEach(cleanup);

const OPCIONES = [
  { valor: "todos", texto: "Todos" },
  { valor: "con-retraso", texto: "Con retraso" },
  { valor: "programados", texto: "Programados" },
] as const;

const clases = (elemento: Element | null | undefined) =>
  elemento?.getAttribute("class")?.split(/\s+/) ?? [];

describe("R4/R7: Filtros", () => {
  it("R4: dibuja el grupo con su etiqueta y marca solo la opción activa", () => {
    render(
      <Filtros
        opciones={OPCIONES}
        valor="con-retraso"
        alCambiar={() => {}}
        etiqueta="Filtrar viajes"
      />,
    );

    const grupo = screen.getByRole("group", { name: "Filtrar viajes" });
    expect(grupo).toBeTruthy();
    expect(screen.getByRole("button", { name: "Todos" }).getAttribute("aria-pressed")).toBe(
      "false",
    );
    expect(screen.getByRole("button", { name: "Con retraso" }).getAttribute("aria-pressed")).toBe(
      "true",
    );
    expect(screen.getByRole("button", { name: "Programados" }).getAttribute("aria-pressed")).toBe(
      "false",
    );
  });

  it("R4: la opción activa va en negro y las demás con borde, todas de 44 px", () => {
    render(
      <Filtros opciones={OPCIONES} valor="todos" alCambiar={() => {}} etiqueta="Filtrar viajes" />,
    );

    expect(clases(screen.getByRole("button", { name: "Todos" }))).toEqual(
      expect.arrayContaining(["aria-pressed:bg-negro", "aria-pressed:text-blanco", "min-h-11"]),
    );
    expect(clases(screen.getByRole("button", { name: "Con retraso" }))).toEqual(
      expect.arrayContaining(["border-borde-control", "bg-fondo", "text-texto", "min-h-11"]),
    );
  });

  it("R7: al pulsar otra opción avisa con su valor una sola vez", async () => {
    const usuario = userEvent.setup();
    const alCambiar = vi.fn();
    render(
      <Filtros opciones={OPCIONES} valor="todos" alCambiar={alCambiar} etiqueta="Filtrar viajes" />,
    );

    await usuario.click(screen.getByRole("button", { name: "Programados" }));
    expect(alCambiar).toHaveBeenCalledTimes(1);
    expect(alCambiar).toHaveBeenCalledWith("programados");
  });

  it("R7: pulsar la opción ya activa no avisa ni la deselecciona", async () => {
    const usuario = userEvent.setup();
    const alCambiar = vi.fn();
    render(
      <Filtros opciones={OPCIONES} valor="todos" alCambiar={alCambiar} etiqueta="Filtrar viajes" />,
    );

    await usuario.click(screen.getByRole("button", { name: "Todos" }));
    expect(alCambiar).not.toHaveBeenCalled();
    expect(screen.getByRole("button", { name: "Todos" }).getAttribute("aria-pressed")).toBe("true");
  });

  it("R14: se recorre con Tab y flechas, y se activa con Enter y Espacio", async () => {
    const usuario = userEvent.setup();
    const alCambiar = vi.fn();
    render(
      <Filtros opciones={OPCIONES} valor="todos" alCambiar={alCambiar} etiqueta="Filtrar viajes" />,
    );

    await usuario.tab();
    expect(document.activeElement).toBe(screen.getByRole("button", { name: "Todos" }));
    await usuario.keyboard("{Enter}");
    expect(alCambiar).not.toHaveBeenCalled();

    await usuario.keyboard("{ArrowRight}");
    expect(document.activeElement).toBe(screen.getByRole("button", { name: "Con retraso" }));
    await usuario.keyboard(" ");
    expect(alCambiar).toHaveBeenCalledWith("con-retraso");
  });

  it("R15: el foco visible marca el control con clase foco y sin texto truncado", () => {
    render(
      <Filtros
        opciones={[{ valor: "largo", texto: "Viajes con retraso acumulado de carga" }]}
        valor="largo"
        alCambiar={() => {}}
        etiqueta="Filtrar viajes"
      />,
    );

    const boton = screen.getByRole("button", { name: "Viajes con retraso acumulado de carga" });
    expect(clases(boton)).toEqual(
      expect.arrayContaining(["focus-visible:foco", "min-h-11", "wrap-break-word"]),
    );
    expect(clases(boton)).not.toContain("truncate");
  });
});
