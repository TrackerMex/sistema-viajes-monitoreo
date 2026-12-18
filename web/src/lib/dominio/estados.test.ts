// @vitest-environment happy-dom
// R16 (web): «En riesgo» es alerta activa sin retraso; con retraso ya
// producido manda «Con retraso», y sin alertas el comportamiento es el de
// siempre.
import { describe, expect, it } from "vitest";

import { estadoViaje } from "./estados";
import type { Viaje } from "./viajes";

const ahora = new Date("2026-12-16T18:00:00Z");

function viaje(parcial: Partial<Viaje> = {}): Viaje {
  return {
    id: 1,
    folio: "TN-1",
    cliente_id: 1,
    cliente_nombre: "Cliente",
    unidad_id: 1,
    economico: "E-1",
    operador: null,
    estado: "en_curso",
    con_retraso: false,
    con_incidencias: false,
    es_multi_dia: false,
    fecha_inicio: "2026-12-16",
    total_tramos: 1,
    tramos_completados: 0,
    created_at: "2026-12-16T12:00:00Z",
    updated_at: "2026-12-16T12:00:00Z",
    tramos: [],
    ...parcial,
  } as Viaje;
}

describe("R16: estadoViaje con alertas del motor", () => {
  it("R16: con alertas activas y sin retraso dice «En riesgo» (tono riesgo)", () => {
    const estado = estadoViaje(viaje(), undefined, ahora, ahora, 30, 2);
    expect(estado.texto).toBe("En riesgo");
    expect(estado.tono).toBe("riesgo");
  });

  it("R16: con retraso ya producido manda «Con retraso» aunque haya alertas", () => {
    const estado = estadoViaje(viaje({ con_retraso: true }), undefined, ahora, ahora, 30, 2);
    expect(estado.texto).toBe("Con retraso");
  });

  it("R16: sin alertas conserva el comportamiento anterior y un cancelado nunca es riesgo", () => {
    expect(estadoViaje(viaje(), undefined, ahora, ahora, 30, 0).texto).toBe("En patio");
    expect(estadoViaje(viaje({ estado: "cancelado" }), undefined, ahora, ahora, 30, 3).texto).toBe(
      "Cancelado",
    );
    expect(estadoViaje(viaje(), undefined, ahora).texto).toBe("Sin GPS");
  });
});
