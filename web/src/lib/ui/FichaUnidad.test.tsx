// @vitest-environment happy-dom
// mapa-en-vivo (20), R10: FichaUnidad con datos, barra de avance, Ver viaje,
// Compartir seguimiento y cierre por Esc / botón 44×44 devolviendo el foco.
import { cleanup, fireEvent, render, screen } from "@testing-library/react";
import type { ReactNode } from "react";
import { afterEach, describe, expect, it, vi } from "vitest";

import type { ClienteApi } from "../auth/api";
import { FichaUnidad, type UnidadFicha } from "./FichaUnidad";

vi.mock("@tanstack/react-router", async () => {
  const real =
    await vi.importActual<typeof import("@tanstack/react-router")>("@tanstack/react-router");
  return {
    ...real,
    Link: ({
      children,
      to,
      className,
    }: {
      children: ReactNode;
      to: string;
      className?: string;
    }) => (
      <a href={to} className={className}>
        {children}
      </a>
    ),
  };
});

vi.mock("./EnlaceBoton", () => ({
  EnlaceBoton: ({
    children,
    to,
    params,
    className,
  }: {
    children: ReactNode;
    to: string;
    params?: Record<string, string>;
    className?: string;
  }) => {
    const href = Object.entries(params ?? {}).reduce((acc, [k, v]) => acc.replace(`$${k}`, v), to);
    return (
      <a href={href} className={className}>
        {children}
      </a>
    );
  },
}));

vi.mock("./DialogoCompartir", () => ({
  DialogoCompartir: ({ folio }: { folio: string }) => (
    <button type="button">Compartir seguimiento ({folio})</button>
  ),
}));

afterEach(() => {
  cleanup();
  vi.restoreAllMocks();
});

const UNIDAD: UnidadFicha = {
  unidadId: 11,
  economico: "TN-101",
  viajeId: 420,
  folio: "TR-2026-0420",
  operador: "Juan Pérez",
  ruta: "León → Querétaro",
  estadoTexto: "En tiempo",
  tono: "ok",
  velocidad: 72,
  detenido: false,
  ultimoGpsTexto: "hace 2 min",
  avancePct: 64,
  etaTexto: "17:10",
};

describe("R10: FichaUnidad", () => {
  it("muestra datos, chips, porcentaje en texto, enlaces y cierra con Esc devolviendo foco", () => {
    const origen = document.createElement("button");
    origen.textContent = "Marcador TN-101";
    document.body.appendChild(origen);
    origen.focus();
    const devolverFoco = { current: origen };
    const alCerrar = vi.fn();

    render(
      <FichaUnidad
        unidad={UNIDAD}
        api={{} as ClienteApi}
        variante="flotante"
        devolverFoco={devolverFoco}
        alCerrar={alCerrar}
      />,
    );

    expect(screen.getAllByText(/TR-2026-0420/).length).toBeGreaterThanOrEqual(1);
    expect(screen.getByText("TN-101")).toBeTruthy();
    expect(screen.getByText("Juan Pérez")).toBeTruthy();
    expect(screen.getByText("72 km/h")).toBeTruthy();
    expect(screen.getAllByText(/64\s*%/).length).toBeGreaterThanOrEqual(1);
    expect(screen.getByText("17:10")).toBeTruthy();

    const img = document.querySelector('img[src="/tracto.webp"]');
    expect(img?.getAttribute("alt")).toBe("");

    const verViaje = screen.getByRole("link", { name: "Ver viaje" });
    expect(verViaje.getAttribute("href")).toContain("420");
    expect(screen.getByRole("button", { name: /Compartir seguimiento/ })).toBeTruthy();

    const cerrar = screen.getByRole("button", { name: "Cerrar ficha" });
    expect(cerrar.className).toContain("size-11");

    fireEvent.keyDown(document, { key: "Escape" });
    expect(alCerrar).toHaveBeenCalledTimes(1);
    expect(document.activeElement).toBe(origen);
    origen.remove();
  });

  it("R10: Esc no cierra la ficha si hay un diálogo abierto", () => {
    const alCerrar = vi.fn();
    const dialogo = document.createElement("div");
    dialogo.setAttribute("role", "dialog");
    document.body.appendChild(dialogo);

    render(<FichaUnidad unidad={UNIDAD} api={{} as ClienteApi} alCerrar={alCerrar} />);
    fireEvent.keyDown(document, { key: "Escape" });
    expect(alCerrar).not.toHaveBeenCalled();
    dialogo.remove();
  });
  it("R10 (4d/2): al abrir, el foco va al título de la ficha", () => {
    const origen = document.createElement("button");
    origen.textContent = "Marcador TN-101";
    document.body.appendChild(origen);
    origen.focus();
    render(
      <FichaUnidad
        unidad={UNIDAD}
        api={{} as ClienteApi}
        variante="flotante"
        devolverFoco={{ current: origen }}
        alCerrar={vi.fn()}
      />,
    );
    expect(document.activeElement?.textContent).toContain("TN-101");
    expect(document.activeElement).not.toBe(origen);
    origen.remove();
  });
});
