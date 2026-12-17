// mapa-en-vivo (20, 4e/2): la conversión a grises del estilo es pura y
// siempre devuelve hexadecimal.
import { describe, expect, it } from "vitest";

import { desaturarValor, grisesDeCapas, valorAGris } from "./grisesDelEstiloMapa";

describe("valorAGris", () => {
  it("hex corto y largo se vuelven gris hexadecimal", () => {
    expect(valorAGris("#f00")).toBe("#363636");
    expect(valorAGris("#ff0000")).toBe("#363636");
    expect(valorAGris("#00ff00")).toBe("#b6b6b6");
    expect(valorAGris("#0000ff")).toBe("#121212");
  });

  it("rgb y rgba se vuelven hex, con alfa como canal hexadecimal", () => {
    expect(valorAGris("rgb(255, 0, 0)")).toBe("#363636");
    expect(valorAGris("rgba(255, 0, 0, 0.5)")).toBe("#36363680");
    expect(valorAGris("rgba(0, 0, 0, 1)")).toBe("#000000");
  });

  it("hsl y hsla usan la ligereza como gris", () => {
    expect(valorAGris("hsl(120, 100%, 50%)")).toBe("#808080");
    expect(valorAGris("hsla(240, 100%, 50%, 0.25)")).toBe("#80808040");
    expect(valorAGris("hsl(0, 0%, 20%)")).toBe("#333333");
  });

  it("lo que no es color pasa tal cual", () => {
    expect(valorAGris("auto")).toBe("auto");
    expect(valorAGris(3)).toBe(3);
    expect(valorAGris(undefined)).toBeUndefined();
  });
});

describe("desaturarValor y grisesDeCapas", () => {
  it("los stops se convierten entrada a entrada", () => {
    expect(
      desaturarValor([
        [0, "#ff0000"],
        [10, "rgb(0, 255, 0)"],
      ]),
    ).toEqual([
      [0, "#363636"],
      [10, "#b6b6b6"],
    ]);
    expect(desaturarValor([0, 10])).toEqual([0, 10]);
  });

  it("solo reporta las propiedades que cambian y respeta las capas propias", () => {
    const pintura: Record<string, unknown> = {
      "agua:fill-color": "#0000ff",
      "agua:fill-outline-color": "#808080",
      "traza-real-capa:line-color": "#ff0000",
    };
    const cambios = grisesDeCapas(
      [
        { id: "agua", type: "fill" },
        { id: "traza-real-capa", type: "line" },
        { id: "ruta", type: "line" },
      ],
      (capaId, propiedad) => pintura[`${capaId}:${propiedad}`],
    );
    expect(cambios).toEqual([{ capaId: "agua", propiedad: "fill-color", valor: "#121212" }]);
  });
});
