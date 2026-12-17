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
});
