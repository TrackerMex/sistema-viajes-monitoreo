// @vitest-environment happy-dom
// sistema-de-diseno, R21: Tarjeta sobre el card de shadcn.
import { cleanup, render, screen } from "@testing-library/react";
import { afterEach, describe, expect, it } from "vitest";

import { Tarjeta, TONOS_TARJETA } from "./Tarjeta";

afterEach(cleanup);

const clases = (elemento: Element | null | undefined) =>
  elemento?.getAttribute("class")?.split(/\s+/) ?? [];

describe("R21: Tarjeta", () => {
  it("R21: normal, acento y hoja con su fondo, radio tarjeta, relleno 16/24 y sin sombra", () => {
    const esperado = {
      normal: ["bg-tarjeta"],
      acento: ["bg-tarjeta-acento"],
      hoja: ["bg-fondo", "border", "border-borde"],
    };
    expect(Object.keys(TONOS_TARJETA).sort()).toEqual(Object.keys(esperado).sort());
    for (const [tono, propias] of Object.entries(esperado) as [keyof typeof esperado, string[]][]) {
      render(
        <Tarjeta tono={tono} aria-label={`Tarjeta ${tono}`}>
          Contenido
        </Tarjeta>,
      );
      const tarjeta = screen.getByRole("region", { name: `Tarjeta ${tono}` });
      expect(clases(tarjeta), tono).toEqual(
        expect.arrayContaining([...propias, "rounded-tarjeta", "p-4", "lg:p-6"]),
      );
      expect(
        clases(tarjeta).filter((c) => c.includes("shadow") || c.includes("ring")),
        tono,
      ).toEqual([]);
    }
  });

  it("R21: normal por defecto, como section, article o div, con el nombre que reciba", () => {
    render(
      <>
        <Tarjeta aria-label="Viaje destacado">A</Tarjeta>
        <Tarjeta como="article" aria-labelledby="titulo-tarjeta">
          <h2 id="titulo-tarjeta">Programado vs. real</h2>
        </Tarjeta>
        <Tarjeta como="div">C</Tarjeta>
      </>,
    );
    const seccion = screen.getByRole("region", { name: "Viaje destacado" });
    expect(seccion.tagName).toBe("SECTION");
    expect(clases(seccion)).toContain("bg-tarjeta");
    expect(screen.getByRole("article", { name: "Programado vs. real" }).tagName).toBe("ARTICLE");
    expect(screen.getByText("C").tagName).toBe("DIV");
  });
});
