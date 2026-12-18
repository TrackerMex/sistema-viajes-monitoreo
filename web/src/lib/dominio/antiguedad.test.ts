// mapa-en-vivo (20, 4i/1): `antiguedad` (pantallas con mapa) delega en
// `antiguedadDeDatos`, la de la feature cerrada, sin cambiar sus límites.
import { describe, expect, it } from "vitest";

import { antiguedad } from "./fechas";

const ahora = new Date("2026-12-17T12:00:00-06:00");

describe("antiguedad", () => {
  it("sin valor o con fecha futura no dice nada", () => {
    expect(antiguedad(null, ahora)).toBeNull();
    expect(antiguedad(undefined, ahora)).toBeNull();
    expect(antiguedad("2026-12-17T12:02:00-06:00", ahora)).toBeNull();
  });

  it("usa los mismos límites que antiguedadDeDatos", () => {
    expect(antiguedad("2026-12-17T11:59:30-06:00", ahora)).toBe("hace menos de 1 min");
    expect(antiguedad("2026-12-17T11:57:00-06:00", ahora)).toBe("hace 3 min");
    expect(antiguedad("2026-12-17T11:00:00-06:00", ahora)).toBe("hace 1 h");
    expect(antiguedad("2026-12-16T13:00:00-06:00", ahora)).toBe("hace 23 h");
    expect(antiguedad("2026-12-16T12:00:00-06:00", ahora)).toBe("hace 1 d");
    expect(antiguedad("2026-12-14T12:00:00-06:00", ahora)).toBe("hace 3 d");
  });
});
