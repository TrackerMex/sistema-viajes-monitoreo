// @vitest-environment happy-dom
// pantalla-detalle-viaje, R8, R12 y R13: BitacoraViaje en solo lectura, con
// una fila por incidencia agrupada por tramo; al cliente se le ocultan el
// monitorista asignado y las notas internas aunque vengan en la respuesta.
import { cleanup, render, screen, within } from "@testing-library/react";
import { afterEach, describe, expect, it } from "vitest";

import type { Tramo } from "../dominio/viajes";
import { BitacoraViaje } from "./BitacoraViaje";

afterEach(cleanup);

function crearTramo(parcial: Partial<Tramo> = {}): Tramo {
  return {
    id: 1001,
    viaje_id: 101,
    tramo_numero: 1,
    ruta: "LEO-QRO",
    origen: "Patio León",
    lugar_carga: "Planta Silao",
    destino: "Patio Querétaro",
    operador_monitoreo: "GEO-02",
    estado: "en_curso",
    con_retraso: false,
    es_favorito: false,
    es_ruta_frecuente: false,
    requiere_regreso_origen: false,
    veces_usada: 0,
    incidencias: [],
    created_at: "2026-12-16T06:00:00-06:00",
    updated_at: "2026-12-16T06:00:00-06:00",
    ...parcial,
  };
}

const INCIDENCIA = {
  id: 501,
  tramo_id: 1001,
  tipo: "Demora en carga",
  severidad: "alta" as const,
  fecha: "2026-12-16T09:52:00-06:00",
  direccion: "Planta Silao, andén 2",
  notas: "La unidad salió 52 minutos después de lo previsto.",
  created_at: "2026-12-16T09:53:00-06:00",
};

describe("R12: BitacoraViaje", () => {
  it("R12: una fila por incidencia, agrupada por tramo, con hora, tipo, severidad, fecha, dirección y notas", () => {
    render(
      <BitacoraViaje
        tramos={[
          crearTramo({ incidencias: [INCIDENCIA] }),
          crearTramo({ id: 1002, tramo_numero: 2, incidencias: [] }),
        ]}
        ocultarMonitorista={false}
      />,
    );

    expect(screen.getByRole("heading", { name: "Bitácora del viaje" })).toBeTruthy();
    expect(screen.getByText(/Tramo 1/)).toBeTruthy();
    expect(screen.getByText("Demora en carga")).toBeTruthy();
    expect(screen.getByText(/alta/)).toBeTruthy();
    expect(screen.getByText(/Planta Silao, andén 2/)).toBeTruthy();
    expect(screen.getByText("La unidad salió 52 minutos después de lo previsto.")).toBeTruthy();
    // El tramo sin incidencias no se agrupa.
    expect(screen.queryByText(/Tramo 2/)).toBeNull();
  });

  it("R12: es de solo lectura, sin botones ni enlaces ni estados", () => {
    render(
      <BitacoraViaje
        tramos={[crearTramo({ incidencias: [INCIDENCIA] })]}
        ocultarMonitorista={false}
      />,
    );

    const hoja = screen.getByRole("heading", { name: "Bitácora del viaje" }).closest("section");
    expect(hoja).toBeTruthy();
    if (!hoja) return;
    expect(within(hoja).queryAllByRole("button")).toEqual([]);
    expect(within(hoja).queryAllByRole("link")).toEqual([]);
    expect(within(hoja).queryByText(/abierta|en seguimiento|resuelta/i)).toBeNull();
  });

  it("R8: monitoreo ve el monitorista asignado y las notas", () => {
    render(
      <BitacoraViaje
        tramos={[crearTramo({ incidencias: [INCIDENCIA] })]}
        ocultarMonitorista={false}
      />,
    );

    expect(screen.getByText(/GEO-02/)).toBeTruthy();
    expect(screen.getByText("La unidad salió 52 minutos después de lo previsto.")).toBeTruthy();
  });

  it("R8: al cliente se ocultan el monitorista, la dirección y las notas aunque lleguen", () => {
    render(
      <BitacoraViaje
        tramos={[crearTramo({ incidencias: [INCIDENCIA] })]}
        ocultarMonitorista={true}
      />,
    );

    expect(screen.queryByText(/GEO-02/)).toBeNull();
    expect(screen.queryByText("La unidad salió 52 minutos después de lo previsto.")).toBeNull();
    // E3 solo permite tipo, severidad y fecha.
    expect(screen.getByText("Demora en carga")).toBeTruthy();
    expect(screen.queryByText(/Planta Silao, andén 2/)).toBeNull();
  });
});

describe("R13: BitacoraViaje vacía", () => {
  it("R13: sin incidencias muestra el vacío de la spec, sin ícono de éxito", () => {
    render(
      <BitacoraViaje
        tramos={[crearTramo({}), crearTramo({ id: 1002, tramo_numero: 2 })]}
        ocultarMonitorista={false}
      />,
    );

    expect(screen.getByRole("heading", { name: "Bitácora del viaje" })).toBeTruthy();
    expect(screen.getByText("No hay incidencias registradas en este viaje.")).toBeTruthy();
    expect(screen.queryByText(/Demora en carga/)).toBeNull();
  });

  it("R13: sin tramos también muestra el vacío", () => {
    render(<BitacoraViaje tramos={[]} ocultarMonitorista={true} />);

    expect(screen.getByText("No hay incidencias registradas en este viaje.")).toBeTruthy();
  });
});
