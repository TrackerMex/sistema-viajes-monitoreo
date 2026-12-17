// @vitest-environment happy-dom
// mapa-en-vivo no; migracion-importar-informes (16), R30/R37 (encargo 3h):
// bajo 768 px cada tramo es una tarjeta (folio y económico de título, el
// resto con su etiqueta); desde 768 la tabla se desplaza en su marco con
// foco de teclado.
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
  it("R30: bajo 768 cada tramo es una tarjeta con folio y económico de título", () => {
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
    const lista = screen.getByRole("list", { name: /en tarjetas/i });
    expect(lista.className).toContain("md:hidden");
    // El folio se lee completo en el título de su tarjeta, sin partirse
    // letra por renglón en el título (la clase lo permite pero el nodo
    // trae el texto entero).
    expect(lista.textContent).toContain(FOLIO_LARGO);
    // El resto va con su etiqueta.
    expect(lista.textContent).toContain("Salida de patio");
    expect(lista.textContent).toContain("Validado");

    // La tabla sigue presente para pantallas anchas, oculta bajo md.
    const tabla = screen.getByRole("table", { name: "Detalle del informe ejecutivo" });
    const contenedorTabla = tabla.parentElement?.parentElement;
    expect(contenedorTabla?.className).toContain("hidden");
    expect(contenedorTabla?.className).toContain("md:block");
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
