import { describe, expect, it } from "vitest";

import { antiguedadDeDatos, formatearFechaHora, horaDeLosDatos } from "./fechas";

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

describe("R22: horaDeLosDatos", () => {
  it("devuelve «de las HH:mm» cuando es el mismo día en America/Mexico_City", () => {
    expect(horaDeLosDatos("2026-12-16T10:42:00-06:00", "2026-12-16T10:45:00-06:00")).toBe(
      "de las 10:42",
    );
  });

  it("devuelve «del D de <mes> a las HH:mm» cuando es de otro día en America/Mexico_City", () => {
    expect(horaDeLosDatos("2026-12-15T10:42:00-06:00", "2026-12-16T10:45:00-06:00")).toBe(
      "del 15 de diciembre a las 10:42",
    );
  });

  it("usa la fecha de America/Mexico_City aunque en UTC ya sea otro día", () => {
    // 2026-12-16T05:30:00Z es 2026-12-15 23:30 en México; 2026-12-16T06:05:00Z es 2026-12-16 00:05.
    expect(horaDeLosDatos("2026-12-16T05:30:00Z", "2026-12-16T06:05:00Z")).toBe(
      "del 15 de diciembre a las 23:30",
    );
  });
});

describe("R22: antiguedadDeDatos", () => {
  const ahora = "2026-12-16T12:00:00-06:00";

  it("devuelve «hace menos de 1 min» para menos de 60 s o fechas futuras", () => {
    expect(antiguedadDeDatos("2026-12-16T11:59:10-06:00", ahora)).toBe("hace menos de 1 min");
    expect(antiguedadDeDatos("2026-12-16T12:02:00-06:00", ahora)).toBe("hace menos de 1 min");
  });

  it("devuelve minutos entre 1 y 59", () => {
    expect(antiguedadDeDatos("2026-12-16T11:57:00-06:00", ahora)).toBe("hace 3 min");
    expect(antiguedadDeDatos("2026-12-16T11:01:00-06:00", ahora)).toBe("hace 59 min");
  });

  it("devuelve horas entre 1 y 23", () => {
    expect(antiguedadDeDatos("2026-12-16T11:00:00-06:00", ahora)).toBe("hace 1 h");
    expect(antiguedadDeDatos("2026-12-15T13:00:00-06:00", ahora)).toBe("hace 23 h");
  });

  it("devuelve días desde las 24 h", () => {
    expect(antiguedadDeDatos("2026-12-15T12:00:00-06:00", ahora)).toBe("hace 1 d");
    expect(antiguedadDeDatos("2026-12-13T12:00:00-06:00", ahora)).toBe("hace 3 d");
  });
});
