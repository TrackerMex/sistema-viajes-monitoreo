// migracion-importar-informes (16), concordancia de conteos (encargo 3h):
// una sola función para «1 tramo nuevo y 1 fila con errores», también a 0 y 2.
import { describe, expect, it } from "vitest";

import { conConteo } from "./concordancia";

describe("conConteo", () => {
  it("singular solo con 1; el resto en plural, también el cero", () => {
    expect(conConteo(1, "tramo nuevo", "tramos nuevos")).toBe("1 tramo nuevo");
    expect(conConteo(0, "tramo nuevo", "tramos nuevos")).toBe("0 tramos nuevos");
    expect(conConteo(2, "tramo nuevo", "tramos nuevos")).toBe("2 tramos nuevos");
    expect(conConteo(1, "fila con errores", "filas con errores")).toBe("1 fila con errores");
    expect(conConteo(2, "fila con errores", "filas con errores")).toBe("2 filas con errores");
    expect(conConteo(1, "viaje creado", "viajes creados")).toBe("1 viaje creado");
  });
});
