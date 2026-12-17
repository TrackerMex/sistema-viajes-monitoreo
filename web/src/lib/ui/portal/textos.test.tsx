// @vitest-environment happy-dom
import { render } from "@testing-library/react";
import type { ReactNode } from "react";
import { describe, expect, it } from "vitest";

import { Entero, partible, Telefonos } from "./textos";

const textos = (contenido: ReactNode, clase: string) => {
  const { container } = render(<p>{contenido}</p>);
  return {
    completo: container.textContent,
    marcados: [...container.querySelectorAll(`.${clase}`)].map((el) => el.textContent),
  };
};

describe("R65 R67: dónde cambian de línea los datos del catálogo", () => {
  it("R67: una palabra va entera y solo la cadena larga sin espacios se puede partir", () => {
    expect(partible("Coordinadora administrativa")).toBe("Coordinadora administrativa");
    const correo = "guadalupe.villasenor@logistica-bajio.example.com";
    expect(textos(partible(`Escribir a ${correo} o llamar`), "wrap-anywhere")).toEqual({
      completo: `Escribir a ${correo} o llamar`,
      marcados: [correo],
    });
  });

  it("R65: cada teléfono va en una línea y el texto queda tal cual vino", () => {
    const varios = "477 111 2233, (477) 444 5566 / preguntar por Ana";
    expect(textos(<Telefonos>{varios}</Telefonos>, "min-w-max")).toEqual({
      completo: varios,
      marcados: ["477 111 2233", "(477) 444 5566 "],
    });
  });

  it("R65: un económico corto va entero; uno larguísimo se puede partir", () => {
    expect(textos(<Entero>TRACTO-0208</Entero>, "min-w-max").marcados).toEqual(["TRACTO-0208"]);
    const largo = "X".repeat(60);
    expect(textos(<Entero>{largo}</Entero>, "min-w-max").marcados).toEqual([]);
    expect(textos(<Entero>{largo}</Entero>, "wrap-anywhere").marcados).toEqual([largo]);
  });
});
