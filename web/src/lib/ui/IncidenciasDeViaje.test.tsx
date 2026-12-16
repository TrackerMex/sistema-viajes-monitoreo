// @vitest-environment happy-dom
// pantalla-detalle-viaje, R8, R12 y R13: IncidenciasDeViaje en solo lectura, con
// una fila por incidencia agrupada por tramo; al cliente se le ocultan el
// monitorista asignado y las notas internas aunque vengan en la respuesta.
import { cleanup, render, screen, within } from "@testing-library/react";
import { afterEach, describe, expect, it } from "vitest";

import type { Tramo } from "../dominio/viajes";
import { IncidenciasDeViaje } from "./IncidenciasDeViaje";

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
  estado: "abierta" as const,
  importada: true,
  severidad: "alta" as const,
  fecha: "2026-12-16T09:52:00-06:00",
  direccion: "Planta Silao, andén 2",
  notas: "La unidad salió 52 minutos después de lo previsto.",
  created_at: "2026-12-16T09:53:00-06:00",
};

describe("R12: IncidenciasDeViaje", () => {
  it("R12: una fila por incidencia, agrupada por tramo, con hora, tipo, severidad, fecha, dirección y notas", () => {
    render(
      <IncidenciasDeViaje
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

  it("R12 R32: muestra estado y procedencia sin acciones cuando no hay versión", () => {
    render(
      <IncidenciasDeViaje
        tramos={[crearTramo({ incidencias: [INCIDENCIA] })]}
        ocultarMonitorista={false}
      />,
    );

    const hoja = screen.getByRole("heading", { name: "Bitácora del viaje" }).closest("section");
    expect(hoja).toBeTruthy();
    if (!hoja) return;
    expect(within(hoja).queryAllByRole("button")).toEqual([]);
    expect(within(hoja).queryAllByRole("link")).toEqual([]);
    expect(within(hoja).getByText("Abierta")).toBeTruthy();
    expect(within(hoja).getByText("Importada")).toBeTruthy();
  });

  it("R8: monitoreo ve el monitorista asignado y las notas", () => {
    render(
      <IncidenciasDeViaje
        tramos={[crearTramo({ incidencias: [INCIDENCIA] })]}
        ocultarMonitorista={false}
      />,
    );

    expect(screen.getByText(/GEO-02/)).toBeTruthy();
    expect(screen.getByText("La unidad salió 52 minutos después de lo previsto.")).toBeTruthy();
  });

  it("R8: al cliente se ocultan el monitorista, la dirección y las notas aunque lleguen", () => {
    render(
      <IncidenciasDeViaje
        tramos={[crearTramo({ incidencias: [INCIDENCIA] })]}
        ocultarMonitorista={true}
      />,
    );

    expect(screen.queryByText(/GEO-02/)).toBeNull();
    expect(screen.queryByText("La unidad salió 52 minutos después de lo previsto.")).toBeNull();
    expect(screen.getByText("Abierta")).toBeTruthy();
    expect(screen.queryByText("Importada")).toBeNull();
    // R9 solo permite tipo, severidad, fecha y estado.
    expect(screen.getByText("Demora en carga")).toBeTruthy();
    expect(screen.queryByText(/Planta Silao, andén 2/)).toBeNull();
  });
});

describe("R13: IncidenciasDeViaje vacía", () => {
  it("R13: sin incidencias muestra el vacío de la spec, sin ícono de éxito", () => {
    render(
      <IncidenciasDeViaje
        tramos={[crearTramo({}), crearTramo({ id: 1002, tramo_numero: 2 })]}
        ocultarMonitorista={false}
      />,
    );

    expect(screen.getByRole("heading", { name: "Bitácora del viaje" })).toBeTruthy();
    expect(screen.getByText("No hay incidencias registradas en este viaje.")).toBeTruthy();
    expect(screen.queryByText(/Demora en carga/)).toBeNull();
  });

  it("R13: sin tramos también muestra el vacío", () => {
    render(<IncidenciasDeViaje tramos={[]} ocultarMonitorista={true} />);

    expect(screen.getByText("No hay incidencias registradas en este viaje.")).toBeTruthy();
  });
});

it("R17 R32: las abiertas del viaje no incluyen las de seguimiento ni las resueltas", () => {
  render(
    <IncidenciasDeViaje
      ocultarMonitorista={false}
      tramos={[
        crearTramo({
          incidencias: [
            INCIDENCIA,
            { ...INCIDENCIA, id: 502, estado: "en_seguimiento", importada: false },
          ],
        }),
        crearTramo({
          id: 1002,
          tramo_numero: 2,
          incidencias: [{ ...INCIDENCIA, id: 503, estado: "resuelta", importada: true }],
        }),
      ]}
    />,
  );
  expect(screen.getByText("1 abierta")).toBeTruthy();
  expect(screen.getAllByText("Importada")).toHaveLength(2);
  expect(screen.getByText("Registrada en Tracker")).toBeTruthy();
  const iconos = ["Abierta", "En seguimiento", "Resuelta"].map(
    (estado) => screen.getByText(estado).querySelector("svg")?.outerHTML,
  );
  expect(iconos.every(Boolean)).toBe(true);
  expect(new Set(iconos).size).toBe(3);
});
