// @vitest-environment happy-dom
// R37: la tabla de informes conserva encabezados reales, parte el texto largo
// sin espacios y se desplaza dentro de su contenedor, no de la página.
import { cleanup, render, screen } from "@testing-library/react";
import { afterEach, describe, expect, it } from "vitest";

import { TablaDeInforme } from "./TablaDeInforme";

afterEach(cleanup);

describe("TablaDeInforme", () => {
  it("R37: encabezados con scope, celdas partidas y contenedor con desplazamiento propio", () => {
    const largo = "x".repeat(400);
    render(
      <TablaDeInforme
        titulo="Detalle del informe"
        columnas={[
          { id: "folio", etiqueta: "Folio" },
          { id: "ruta", etiqueta: "Ruta" },
          { id: "hora", etiqueta: "Salida de patio", derecha: true },
        ]}
        filas={[[`TN-${largo}`, "Patio León → Patio Querétaro", "08:40"]]}
      />,
    );
    const tabla = screen.getByRole("table", { name: "Detalle del informe" });
    const encabezados = screen.getAllByRole("columnheader");
    expect(encabezados.map((th) => th.textContent)).toEqual(["Folio", "Ruta", "Salida de patio"]);
    for (const th of encabezados) expect(th.getAttribute("scope")).toBe("col");
    expect(screen.getByText(`TN-${largo}`)).toBeTruthy();
    const contenedor = tabla.parentElement;
    expect(contenedor?.className).toContain("overflow-x-auto");
    expect(screen.getByText("08:40").className).toContain("tabular-nums");
  });

  it("R37: el folio lleva ancho mínimo con nombre y se parte sin truncar", () => {
    render(
      <TablaDeInforme
        titulo="Detalle con folio"
        columnas={[
          { id: "folio", etiqueta: "Folio", anchoMinimo: true },
          { id: "ruta", etiqueta: "Ruta" },
        ]}
        filas={[["TN-48340", "Patio León → Patio Querétaro"]]}
      />,
    );
    const folio = screen.getByText("TN-48340");
    // Un folio normal cabe en una línea a 1440 (encargo 3i) con
    // `wrap-break-word` (R25 prohíbe `nowrap`); uno largo sí se parte
    // dentro de su celda (R37), sin truncarse.
    expect(folio.className).toContain("ancho-minimo-dato");
    expect(folio.className).toContain("wrap-break-word");
    expect(folio.className).not.toContain("whitespace-nowrap");

    cleanup();
    render(
      <TablaDeInforme
        titulo="Detalle con folio largo"
        columnas={[
          { id: "folio", etiqueta: "Folio", anchoMinimo: true },
          { id: "ruta", etiqueta: "Ruta" },
        ]}
        filas={[[`TN-${"A".repeat(40)}`, "Patio León → Patio Querétaro"]]}
      />,
    );
    const largo = screen.getByText(`TN-${"A".repeat(40)}`);
    expect(largo.className).toContain("wrap-break-word");
    expect(largo.className).not.toContain("whitespace-nowrap");
  });
});
