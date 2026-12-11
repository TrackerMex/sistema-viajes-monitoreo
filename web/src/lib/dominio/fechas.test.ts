import { describe, expect, it } from "vitest";

import { formatearFechaHora } from "./fechas";

describe("formatearFechaHora", () => {
  it("R12: muestra un timestamptz en America/Mexico_City (2026-12-11T15:30:00Z → 11/12/2026 09:30)", () => {
    expect(formatearFechaHora("2026-12-11T15:30:00Z")).toBe("11/12/2026 09:30");
  });

  it("R12: acepta un Date además del texto ISO que manda la API", () => {
    expect(formatearFechaHora(new Date("2026-12-11T15:30:00Z"))).toBe("11/12/2026 09:30");
  });

  it("R12: usa la zona horaria real y no un desfase fijo (horario de verano de 2022, UTC-5)", () => {
    expect(formatearFechaHora("2022-06-15T15:30:00Z")).toBe("15/06/2022 10:30");
  });

  it("R12: la medianoche se muestra como 00:05 y no como 24:05", () => {
    expect(formatearFechaHora("2026-01-05T06:05:00Z")).toBe("05/01/2026 00:05");
  });

  it("R12: respeta el desfase que trae el texto (-06:00 de los DATETIME legacy)", () => {
    expect(formatearFechaHora("2026-12-11T09:30:00-06:00")).toBe("11/12/2026 09:30");
  });
});
