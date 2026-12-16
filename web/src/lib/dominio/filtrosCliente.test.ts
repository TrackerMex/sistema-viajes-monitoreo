// pantalla-mis-viajes, R4 y R5: filtrosCliente, validarPortal y consultaPortal.
import { describe, expect, it } from "vitest";

import { consultaPortal, filtrosCliente, validarPortal } from "./filtrosCliente";

const comoRegistro = (valor: unknown) => valor as Record<string, unknown>;

describe("R4: filtrosCliente", () => {
  it("R4: son todos, hoy y proximos con sus textos", () => {
    expect(filtrosCliente).toEqual([
      { valor: "todos", texto: "Todos" },
      { valor: "hoy", texto: "Hoy" },
      { valor: "proximos", texto: "Próximos" },
    ]);
  });
});

describe("R4: validarPortal conserva solo claves validas", () => {
  it("R4: acepta viaje, filtro, q y tramo validos", () => {
    expect(validarPortal({ viaje: 7, filtro: "proximos", q: "TN-1", tramo: 2 })).toEqual({
      viaje: 7,
      filtro: "proximos",
      q: "TN-1",
      tramo: 2,
    });
  });

  it("R4: rechaza parametros extra de despacho (clientes, fechas, estado) dejandolos en undefined", () => {
    const resultado = comoRegistro(
      validarPortal({
        viaje: 7,
        clientes: "1,2",
        cliente_id: 3,
        desde: "2026-12-01",
        hasta: "2026-12-31",
        estado: "en_curso",
        solo_activos: true,
        con_retraso: true,
        con_incidencias: true,
        orden: "reciente",
      }),
    );
    expect(resultado.viaje).toBe(7);
    for (const clave of [
      "clientes",
      "cliente_id",
      "desde",
      "hasta",
      "estado",
      "solo_activos",
      "con_retraso",
      "con_incidencias",
      "orden",
    ]) {
      expect(clave in resultado, clave).toBe(true);
      expect(resultado[clave], clave).toBeUndefined();
    }
  });

  it("R4: rechaza viaje y tramo que no son enteros seguros positivos", () => {
    for (const invalido of [0, -1, 1.5, "7", Number.NaN, Number.POSITIVE_INFINITY, 2 ** 53]) {
      const resultado = validarPortal({ viaje: invalido, tramo: invalido });
      expect(resultado.viaje, String(invalido)).toBeUndefined();
      expect(resultado.tramo, String(invalido)).toBeUndefined();
    }
    expect(validarPortal({ viaje: Number.MAX_SAFE_INTEGER }).viaje).toBe(Number.MAX_SAFE_INTEGER);
  });

  it("R4: rechaza filtros que no son del portal", () => {
    for (const filtro of ["activos", "con_retraso", "programados", "", 42, null]) {
      expect(validarPortal({ filtro }).filtro, String(filtro)).toBeUndefined();
    }
  });

  it("R4: las claves rechazadas quedan presentes en undefined (TanStack las mezcla con el layout)", () => {
    const resultado = comoRegistro(validarPortal({ viaje: 0, filtro: "nope", q: "  " }));
    expect("viaje" in resultado).toBe(true);
    expect("filtro" in resultado).toBe(true);
    expect("q" in resultado).toBe(true);
    expect(resultado.viaje).toBeUndefined();
    expect(resultado.filtro).toBeUndefined();
    expect(resultado.q).toBeUndefined();
  });
});

describe("R4: validarPortal conserva la q numerica y sus ceros", () => {
  it("R4: q de solo digitos vuelve a numero y con ceros a la izquierda se conserva el texto", () => {
    expect(validarPortal({ q: "123" }).q).toBe(123);
    expect(validarPortal({ q: 123 }).q).toBe(123);
    expect(validarPortal({ q: 0 }).q).toBe(0);
    expect(validarPortal({ q: "007" }).q).toBe("007");
    expect(validarPortal({ q: "0" }).q).toBe(0);
  });

  it("R4: rechaza q vacia, con espacios solos, con controles o de mas de 100 caracteres", () => {
    expect(validarPortal({ q: "" }).q).toBeUndefined();
    expect(validarPortal({ q: "   " }).q).toBeUndefined();
    expect(validarPortal({ q: "a\nb" }).q).toBeUndefined();
    expect(validarPortal({ q: "x".repeat(101) }).q).toBeUndefined();
    expect(validarPortal({ q: "x".repeat(100) }).q).toBe("x".repeat(100));
  });
});

describe("R5: consultaPortal traduce el filtro del portal a la consulta de viajes", () => {
  // 18:00Z son las 12:00 en America/Mexico_City.
  const diciembre = new Date("2026-12-15T18:00:00Z");

  it("R5: todos no agrega fechas y conserva viaje y q", () => {
    expect(consultaPortal({ filtro: "todos", viaje: 7, q: "TN-1" }, diciembre)).toEqual({
      viaje: 7,
      q: "TN-1",
    });
    expect(consultaPortal({}, diciembre)).toEqual({});
  });

  it("R5: hoy fija desde y hasta en la fecha de hoy en CDMX", () => {
    expect(consultaPortal({ filtro: "hoy" }, diciembre)).toEqual({
      desde: "2026-12-15",
      hasta: "2026-12-15",
    });
  });

  it("R5: proximos fija desde en manana y sin hasta", () => {
    expect(consultaPortal({ filtro: "proximos" }, diciembre)).toEqual({
      desde: "2026-12-16",
    });
  });

  it("R5: el limite de mes y de anio en CDMX se resuelve por dia calendario", () => {
    // 2026-02-01T02:00Z son las 20:00 del 31 de enero en CDMX.
    const finDeEnero = new Date("2026-02-01T02:00:00Z");
    expect(consultaPortal({ filtro: "hoy" }, finDeEnero)).toEqual({
      desde: "2026-01-31",
      hasta: "2026-01-31",
    });
    expect(consultaPortal({ filtro: "proximos" }, finDeEnero)).toEqual({
      desde: "2026-02-01",
    });
    // 2027-01-01T02:00Z son las 20:00 del 31 de diciembre de 2026 en CDMX.
    const finDeAnio = new Date("2027-01-01T02:00:00Z");
    expect(consultaPortal({ filtro: "proximos" }, finDeAnio)).toEqual({
      desde: "2027-01-01",
    });
  });

  it("R5: el resultado no lleva filtro ni tramo y conserva la q numerica tal cual", () => {
    const resultado = comoRegistro(
      consultaPortal({ filtro: "hoy", viaje: 7, q: "007", tramo: 2 }, diciembre),
    );
    expect(resultado).toEqual({ viaje: 7, q: "007", desde: "2026-12-15", hasta: "2026-12-15" });
    expect("filtro" in resultado).toBe(false);
    expect("tramo" in resultado).toBe(false);
    expect(consultaPortal({ q: 123 }, diciembre).q).toBe(123);
  });
});
