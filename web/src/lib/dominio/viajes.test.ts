import { describe, it, expect } from "vitest";
import { diferenciaMinutos, tramoEnCurso } from "./viajes";
import { estadoViaje, estadoTramo } from "./estados";
import { hoyEnCdmx, encabezadoDeHoy, saludo } from "./fechas";

const ahora = new Date("2026-12-15T17:58:00Z");
describe("Inicio y estados compartidos", () => {
  it("R2 usa la fecha y el saludo de CDMX aun cuando UTC ya cambió de día", () => {
    expect(hoyEnCdmx(new Date("2026-12-16T05:59:00Z"))).toBe("2026-12-15");
    expect(encabezadoDeHoy(ahora)).toBe("MARTES, 15 DE DICIEMBRE · 11:58 H · CDMX");
    expect(saludo(ahora)).toBe("Buenos días");
    expect(saludo(new Date("2026-12-15T18:00:00Z"))).toBe("Buenas tardes");
    expect(saludo(new Date("2026-12-16T02:00:00Z"))).toBe("Buenas noches");
  });
  it("R7 elige por orden de tramo, luego pendiente y finalmente el último", () => {
    const lista = ["completado", "pendiente", "en_curso", "en_curso", "cancelado"] as const;
    const tramos = lista.map((estado, i) => ({ estado, tramo_numero: i + 1 })).reverse();
    expect(tramoEnCurso(tramos)?.tramo_numero).toBe(3);
    expect(tramoEnCurso(tramos.filter((t) => t.estado !== "en_curso"))?.tramo_numero).toBe(2);
    expect(tramoEnCurso([tramos[0]!, tramos[4]!])?.tramo_numero).toBe(5);
    expect(tramoEnCurso([])).toBeUndefined();
  });
  it("R7 R17 distingue validación manual de reporte del proveedor y el límite de 30 minutos", () => {
    const viaje = { estado: "en_curso", con_retraso: false } as const;
    const tramo = { salida_patio_real: ahora.toISOString(), gps_timestamp: ahora.toISOString() };
    expect(estadoViaje(viaje, tramo, ahora).texto).toBe("Sin GPS");
    for (const segundos of [1799, 1800, 1801]) {
      const reporte = new Date(ahora.getTime() - segundos * 1000);
      expect(estadoViaje(viaje, tramo, ahora, reporte).texto).toBe(
        segundos < 1800 ? "En tiempo" : "Sin GPS",
      );
    }
    expect(estadoViaje(viaje, {}, ahora, ahora).texto).toBe("En patio");
    expect(estadoViaje({ ...viaje, con_retraso: true }, tramo, ahora).texto).toBe("Con retraso");
    for (const [estado, texto] of [
      ["planificado", "Programado"],
      ["cancelado", "Cancelado"],
      ["completado", "Completado"],
    ] as const) {
      expect(estadoViaje({ ...viaje, estado }, tramo, ahora).texto).toBe(texto);
    }
    expect(estadoTramo(viaje).texto).toBe("En tiempo");
    expect(estadoTramo({ ...viaje, estado: "pendiente" }).texto).toBe("Programado");
  });
  it("R8 diferencia real con signo, medianoche y varios días", () => {
    expect(diferenciaMinutos("23:50", "00:10")).toBe(20);
    expect(diferenciaMinutos("09:00", "08:57")).toBe(-3);
    expect(diferenciaMinutos("09:00", "09:00")).toBe(0);
    expect(diferenciaMinutos("2026-12-14T09:00:00Z", "2026-12-16T09:52:00Z")).toBe(2932);
  });
});
