// @vitest-environment happy-dom
// migracion-importar-informes (16), R30/R37 (encargo 3h): bajo 768 px la
// misma tabla se lee como tarjetas —folio y económico de título (celdas 1
// y 2 con ese trato), el resto con su etiqueta (`data-etiqueta` + `::before`);
// desde 768 sigue la tabla y su marco se desplaza con foco de teclado.
import { cleanup, render, screen } from "@testing-library/react";
import { afterEach, describe, expect, it } from "vitest";

import { TablaDeInforme } from "./TablaDeInforme";

afterEach(cleanup);

const COLUMNAS = [
  { id: "folio", etiqueta: "Folio", anchoMinimo: true },
  { id: "economico", etiqueta: "Económico", anchoMinimo: true },
  { id: "tramo", etiqueta: "Tramo" },
  { id: "ruta", etiqueta: "Ruta" },
  { id: "salida", etiqueta: "Salida de patio", derecha: true },
  { id: "gps", etiqueta: "Validación GPS" },
];

const FOLIO_LARGO = `TN-${"A".repeat(40)}`;

describe("TablaDeInforme en celular", () => {
  it("R30: bajo md la tabla se vuelve tarjetas con folio y económico de título", () => {
    render(
      <TablaDeInforme
        titulo="Detalle del informe ejecutivo"
        columnas={COLUMNAS}
        tarjetas
        filas={[
          [FOLIO_LARGO, "101", "1", "León → Querétaro", "16/12/2026 08:40", "Validado"],
          ["TN-48341", "102", "1", "Silao → Celaya", "17/12/2026 08:40", "Sin fecha de validación"],
        ]}
      />,
    );
    const tabla = screen.getByRole("table", { name: "Detalle del informe ejecutivo" });
    expect(tabla.className).toContain("max-md:block");
    const encabezado = tabla.querySelector("thead");
    expect(encabezado?.className).toContain("max-md:hidden");

    const folio = screen.getByText(FOLIO_LARGO);
    expect(folio.textContent).toBe(FOLIO_LARGO);
    expect(folio.className).toContain("max-md:text-titulo-tarjeta");

    const tramo = document.querySelector('td[data-etiqueta="Tramo"]');
    expect(tramo?.textContent).toBe("1");
    expect(tramo?.className).toContain("celda-con-etiqueta");
  });

  it("R37: el encabezado no se parte y un folio normal cabe en una línea a 1440", () => {
    render(
      <TablaDeInforme
        titulo="Detalle del informe ejecutivo"
        columnas={COLUMNAS}
        tarjetas
        filas={[["TN-48340", "101", "1", "León → Querétaro", "16/12/2026 08:40", "Validado"]]}
      />,
    );
    const encabezadoEconomico = screen.getByRole("columnheader", { name: "Económico" });
    // Sin `wrap-anywhere` heredado: «Económico» es una palabra y se lee
    // entera en su columna (R25 prohíbe `nowrap`; el ancho mínimo la sostiene).
    expect(encabezadoEconomico.className).not.toContain("wrap-anywhere");
    expect(encabezadoEconomico.className).not.toContain("whitespace-nowrap");
    const folio = screen.getByText("TN-48340");
    // `break-word`: un folio normal no se parte, uno largo sí (R37).
    expect(folio.className).toContain("wrap-break-word");
    expect(folio.className).not.toContain("wrap-anywhere");
  });

  it("R37 (3j): ninguna celda usa wrap-anywhere y la última tarjeta conserva su borde", () => {
    render(
      <TablaDeInforme
        titulo="Detalle del informe ejecutivo"
        columnas={COLUMNAS}
        tarjetas
        filas={[["TN-48340", "101", "1", "León → Querétaro", "16/12/2026 08:40", "Validado"]]}
      />,
    );
    for (const celda of document.querySelectorAll("tbody td")) {
      expect(celda.className).toContain("wrap-break-word");
      expect(celda.className).not.toContain("wrap-anywhere");
    }
    const cuerpo = document.querySelector("tbody");
    expect(cuerpo?.className).toContain("max-md:[&_tr:last-child:nth-child(n)]:border");
  });

  it("R30: el contenedor de la tabla se desplaza con foco de teclado", () => {
    render(
      <TablaDeInforme
        titulo="Detalle del informe ejecutivo"
        columnas={COLUMNAS}
        tarjetas
        filas={[["TN-48340", "101", "1", "León → Querétaro", "16/12/2026 08:40", "Validado"]]}
      />,
    );
    const tabla = screen.getByRole("table", { name: "Detalle del informe ejecutivo" });
    // El marco desplazable es el `section` de la primitiva de shadcn.
    const contenedor = tabla.closest("section");
    expect(contenedor?.className).toContain("overflow-x-auto");
    expect(contenedor?.getAttribute("tabindex")).toBe("0");
    expect(contenedor?.getAttribute("aria-label")).toContain("Detalle del informe ejecutivo");
  });
});
