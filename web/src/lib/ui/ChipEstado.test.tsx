// @vitest-environment happy-dom
// sistema-de-diseno, R19 y R20: ChipEstado sobre el badge de shadcn.
import { cleanup, render, screen } from "@testing-library/react";
import { Check, Clock3 } from "lucide-react";
import { afterEach, describe, expect, it } from "vitest";

import { ChipEstado, TONOS_CHIP, type TonoChip } from "./ChipEstado";

afterEach(cleanup);

const clases = (elemento: Element | null | undefined) =>
  elemento?.getAttribute("class")?.split(/\s+/) ?? [];

const TABLA: Record<TonoChip, [string, string]> = {
  ok: ["bg-ok-bg", "text-ok"],
  riesgo: ["bg-riesgo-bg", "text-riesgo"],
  retraso: ["bg-retraso-bg", "text-retraso"],
  neutro: ["bg-neutro-bg", "text-neutro"],
  programado: ["bg-acento-suave", "text-acento"],
};

describe("R19: ChipEstado", () => {
  it("R19: cada tono usa su fondo y su texto, en píldora, etiqueta semibold, sin mayúsculas", () => {
    expect(Object.keys(TONOS_CHIP).sort()).toEqual(Object.keys(TABLA).sort());
    for (const [tono, esperadas] of Object.entries(TABLA) as [TonoChip, [string, string]][]) {
      render(
        <ChipEstado tono={tono} icono={Check}>
          {`Estado ${tono}`}
        </ChipEstado>,
      );
      const chip = screen.getByText(`Estado ${tono}`).closest('[data-slot="badge"]');
      expect(clases(chip), tono).toEqual(
        expect.arrayContaining([
          ...esperadas,
          "rounded-pildora",
          "text-etiqueta",
          "font-semibold",
          "normal-case",
          "tracking-normal",
        ]),
      );
      expect(TONOS_CHIP[tono].split(/\s+/)).toEqual(expect.arrayContaining(esperadas));
    }
  });

  it("R19: el ícono de 14 px va oculto y antes del texto", () => {
    render(
      <ChipEstado tono="riesgo" icono={Clock3}>
        En riesgo
      </ChipEstado>,
    );
    const chip = screen.getByText("En riesgo").closest('[data-slot="badge"]') as HTMLElement;
    const icono = chip.firstElementChild;
    expect(icono?.tagName.toLowerCase()).toBe("svg");
    expect(icono?.getAttribute("aria-hidden")).toBe("true");
    expect(clases(icono)).toContain("size-3.5");
    expect(chip.textContent).toBe("En riesgo");
  });

  it("R19: el tipo exige el ícono", () => {
    // @ts-expect-error: sin ícono un estado se comunicaría solo con color y texto.
    const sinIcono = () => <ChipEstado tono="ok">En tiempo</ChipEstado>;
    expect(typeof sinIcono).toBe("function");
  });

  it("R19: el texto largo se parte, sin truncar", () => {
    render(
      <ChipEstado tono="neutro" icono={Check}>
        Transportes y Logística del Bajío Norte, S.A. de C.V.
      </ChipEstado>,
    );
    const chip = screen.getByText(/Bajío Norte/).closest('[data-slot="badge"]');
    expect(clases(chip)).not.toContain("whitespace-nowrap");
    expect(clases(chip)).not.toContain("truncate");
    expect(clases(chip)).not.toContain("overflow-hidden");
  });
});

describe("R20: ChipEstado sin texto", () => {
  it("R20: vacío o solo espacios no se dibuja", () => {
    const { container } = render(
      <>
        <ChipEstado tono="ok" icono={Check}>
          {""}
        </ChipEstado>
        <ChipEstado tono="retraso" icono={Check}>
          {"   "}
        </ChipEstado>
      </>,
    );
    expect(container.innerHTML).toBe("");
  });
});
