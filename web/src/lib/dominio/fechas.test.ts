import { describe, expect, it } from "vitest";

import {
  aRfc3339,
  antiguedadDeDatos,
  desplazamientoCdmx,
  diferenciaDias,
  formatearFechaHora,
  horaDeLosDatos,
  hoyEnCdmx,
  partesEnCdmx,
  sumarDias,
} from "./fechas";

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

describe("R53/R56: RFC 3339 con la zona de la fecha (America/Mexico_City)", () => {
  it("R53: arma el RFC 3339 con el desplazamiento de CDMX de esa fecha", () => {
    expect(aRfc3339("2026-12-17", "08:40")).toBe("2026-12-17T08:40:00-06:00");
    expect(desplazamientoCdmx("2026-12-17")).toBe("-06:00");
  });

  it("R53: el desplazamiento sale de la fecha (horario de verano histórico, UTC-5)", () => {
    expect(aRfc3339("2022-06-15", "10:30")).toBe("2022-06-15T10:30:00-05:00");
  });

  it("R55/REV-B: una hora fuera de 00:00–23:59 no arma un instante válido", () => {
    expect(aRfc3339("2026-12-16", "24:00")).toBeNull();
    expect(aRfc3339("2026-12-16", "99:99")).toBeNull();
    expect(aRfc3339("2026-12-16", "23:59")).toBe("2026-12-16T23:59:00-06:00");
    expect(aRfc3339("2026-12-16", "00:00")).toBe("2026-12-16T00:00:00-06:00");
  });

  it("R53: fecha u hora incompleta no arma un instante", () => {
    expect(aRfc3339("", "08:40")).toBeNull();
    expect(aRfc3339("2026-12-17", "")).toBeNull();
    expect(aRfc3339("17/12/2026", "08:40")).toBeNull();
  });

  it("R56: «hoy» es el día en CDMX aunque el equipo esté en otra zona (medianoche)", () => {
    // 05:30 UTC del 16 es 23:30 del 15 en CDMX; en un equipo al este de UTC ya es 16.
    expect(hoyEnCdmx(new Date("2026-12-16T05:30:00Z"))).toBe("2026-12-15");
    expect(hoyEnCdmx(new Date("2026-12-16T06:05:00Z"))).toBe("2026-12-16");
  });

  it("R61: partir un instante en fecha y hora de CDMX, también cruzando medianoche", () => {
    expect(partesEnCdmx("2026-12-17T01:30:00Z")).toEqual({ fecha: "2026-12-16", hora: "19:30" });
    expect(partesEnCdmx("2026-12-17T08:40:00-06:00")).toEqual({
      fecha: "2026-12-17",
      hora: "08:40",
    });
  });

  it("R61: sumar días mueve la fecha civil sin tocar la hora", () => {
    expect(sumarDias("2026-12-31", 1)).toBe("2027-01-01");
    expect(sumarDias("2026-12-17", -2)).toBe("2026-12-15");
    expect(diferenciaDias("2026-12-15", "2026-12-18")).toBe(3);
    expect(diferenciaDias("2026-12-18", "2026-12-15")).toBe(-3);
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
