// @vitest-environment happy-dom
// mapa-en-vivo (20), R10 (hueco de la revisión cruzada, encargo 11): la
// variante flotante de la ficha lleva su sombra; la fija, no.
import { cleanup, render, screen } from "@testing-library/react";
import { afterEach, describe, expect, it, vi } from "vitest";

import type { ClienteApi } from "../auth/api";
import type { ReactNode } from "react";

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
import { FichaUnidad, type UnidadFicha } from "./FichaUnidad";

afterEach(cleanup);

const UNIDAD: UnidadFicha = {
  unidadId: 11,
  economico: "TN-101",
  viajeId: 101,
  folio: "TN-48291",
  operador: "Juan Pérez",
  estadoTexto: "En tiempo",
  tono: "ok",
  velocidad: 72.5,
  detenido: false,
  ultimoGpsTexto: "hace 2 min",
  avancePct: 64,
  etaTexto: "17:10",
};

describe("R10: sombra según la variante", () => {
  it("R10: flotante lleva shadow-flotante y la fija no", () => {
    const { rerender } = render(
      <FichaUnidad unidad={UNIDAD} api={{} as ClienteApi} variante="flotante" alCerrar={vi.fn()} />,
    );
    const flotante = screen.getByRole("region", { name: "Ficha de unidad TN-101" });
    expect(flotante.className).toContain("shadow-flotante");

    rerender(
      <FichaUnidad unidad={UNIDAD} api={{} as ClienteApi} variante="fija" alCerrar={vi.fn()} />,
    );
    const fija = screen.getByRole("region", { name: "Ficha de unidad TN-101" });
    expect(fija.className).not.toContain("shadow-flotante");
  });

  it("R10: sin variante declarada, la ficha es flotante (modo Mapa)", () => {
    render(<FichaUnidad unidad={UNIDAD} api={{} as ClienteApi} alCerrar={vi.fn()} />);
    expect(screen.getByRole("region", { name: "Ficha de unidad TN-101" }).className).toContain(
      "shadow-flotante",
    );
  });
});
