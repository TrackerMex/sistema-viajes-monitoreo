// @vitest-environment happy-dom
// pantalla-mis-viajes, R8 y R11: ResumenMisViajes (tarjeta del viaje
// seleccionado, sin tracto ni mapa, con LineaAvance y slot de acciones) y
// AvisoIncidenciasCliente (resumen de solo lectura para el cliente: tipo,
// severidad, fecha y estado, sin dirección, notas, GEO ni ids).
import { cleanup, render, screen, within } from "@testing-library/react";
import { afterEach, describe, expect, it } from "vitest";

import type { Tramo, Viaje } from "../dominio/viajes";
import { AvisoIncidenciasCliente, ResumenMisViajes } from "./ResumenMisViajes";

afterEach(cleanup);

const AHORA = new Date("2026-12-16T12:00:00-06:00");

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
    con_retraso: true,
    es_favorito: false,
    es_ruta_frecuente: false,
    requiere_regreso_origen: false,
    veces_usada: 0,
    incidencias: [],
    salida_patio: "2026-12-16T08:00:00-06:00",
    cita_carga: "2026-12-16T09:00:00-06:00",
    salida_carga: "2026-12-16T10:00:00-06:00",
    descarga_programada: "2026-12-16T12:30:00-06:00",
    salida_patio_real: "2026-12-16T08:12:00-06:00",
    cita_carga_real: "2026-12-16T09:41:00-06:00",
    created_at: "2026-12-16T06:00:00-06:00",
    updated_at: "2026-12-16T06:00:00-06:00",
    ...parcial,
  };
}

function crearViaje(parcial: Partial<Viaje> = {}): Viaje {
  return {
    id: 101,
    folio: "TN-48291",
    cliente_id: 1,
    cliente_nombre: "Transportes del Norte",
    unidad_id: 11,
    economico: "TN-101",
    operador: "Juan Pérez",
    estado: "en_curso",
    con_retraso: true,
    con_incidencias: false,
    es_multi_dia: false,
    fecha_inicio: "2026-12-16",
    fecha_fin: "2026-12-16",
    total_tramos: 1,
    tramos_completados: 0,
    created_at: "2026-12-16T06:00:00-06:00",
    updated_at: "2026-12-16T06:00:00-06:00",
    tramos: [crearTramo()],
    ...parcial,
  };
}

describe("R8: ResumenMisViajes", () => {
  it("R8: tarjeta «Resumen del viaje» con miga, ruta, estado, operador y Cita del tramo activo", () => {
    render(<ResumenMisViajes viaje={crearViaje()} ahora={AHORA} />);

    const tarjeta = screen.getByRole("region", { name: "Resumen del viaje" });
    expect(within(tarjeta).getByText(/TN-48291 · TN-101/)).toBeTruthy();
    expect(
      within(tarjeta).getByRole("heading", { name: "Patio León → Patio Querétaro" }),
    ).toBeTruthy();
    expect(within(tarjeta).getAllByText("Con retraso").length).toBeGreaterThan(0);
    expect(within(tarjeta).getByText("Juan Pérez", { exact: false })).toBeTruthy();
    expect(within(tarjeta).getByText("Cita", { exact: true })).toBeTruthy();
    expect(within(tarjeta).getByText("12:30")).toBeTruthy();
  });

  it("R8: sin ETA, sin porcentaje de avance, sin tracto ni mapa", () => {
    render(<ResumenMisViajes viaje={crearViaje()} ahora={AHORA} />);

    const tarjeta = screen.getByRole("region", { name: "Resumen del viaje" });
    expect(within(tarjeta).queryByText(/ETA/i)).toBeNull();
    expect(within(tarjeta).queryByText(/%/)).toBeNull();
    expect(within(tarjeta).queryByRole("img", { name: /tracto|unidad/i })).toBeNull();
    expect(document.querySelector("img")).toBeNull();
  });

  it("R8: la línea de avance marca reales, programados y la diferencia con retraso", () => {
    render(<ResumenMisViajes viaje={crearViaje()} ahora={AHORA} />);

    const tarjeta = screen.getByRole("region", { name: "Resumen del viaje" });
    expect(within(tarjeta).getByText(/Salida de patio · real 08:12/)).toBeTruthy();
    expect(within(tarjeta).getByText(/Descarga · programada 12:30/)).toBeTruthy();
    expect(within(tarjeta).getByText("+12 min")).toBeTruthy();
  });

  it("R8: con regreso requerido la línea incluye el regreso a origen", () => {
    render(
      <ResumenMisViajes
        viaje={crearViaje({
          tramos: [
            crearTramo({
              requiere_regreso_origen: true,
              regreso_origen_programado: "2026-12-16T15:00:00-06:00",
            }),
          ],
        })}
        ahora={AHORA}
      />,
    );

    expect(screen.getByText(/Regreso a origen · programada 15:00/)).toBeTruthy();
  });

  it("R8: con regreso requerido y hora nula la línea dice Pendiente", () => {
    render(
      <ResumenMisViajes
        viaje={crearViaje({
          tramos: [
            crearTramo({
              requiere_regreso_origen: true,
              regreso_origen_programado: null,
              regreso_origen_real: null,
            }),
          ],
        })}
        ahora={AHORA}
      />,
    );

    expect(screen.getByText(/Regreso a origen · Pendiente/)).toBeTruthy();
  });

  it("R8: sin regreso requerido el hito no aparece aunque traiga fecha heredada", () => {
    render(
      <ResumenMisViajes
        viaje={crearViaje({
          tramos: [
            crearTramo({
              requiere_regreso_origen: false,
              regreso_origen_programado: "2026-12-16T15:00:00-06:00",
              regreso_origen_real: "2026-12-16T15:20:00-06:00",
            }),
          ],
        })}
        ahora={AHORA}
      />,
    );

    expect(screen.queryByText(/Regreso a origen/)).toBeNull();
  });

  it("R8: las acciones pasan al slot de la tarjeta y sin acciones no hay botones", () => {
    render(
      <ResumenMisViajes
        viaje={crearViaje()}
        ahora={AHORA}
        acciones={<button type="button">Compartir seguimiento</button>}
      />,
    );

    const tarjeta = screen.getByRole("region", { name: "Resumen del viaje" });
    expect(within(tarjeta).getByRole("button", { name: "Compartir seguimiento" })).toBeTruthy();
  });

  it("R8: sin acciones el slot no dibuja nada", () => {
    render(<ResumenMisViajes viaje={crearViaje()} ahora={AHORA} />);

    const tarjeta = screen.getByRole("region", { name: "Resumen del viaje" });
    expect(within(tarjeta).queryAllByRole("button")).toEqual([]);
  });
});

describe("R11: AvisoIncidenciasCliente", () => {
  const tramoConIncidencia = crearTramo({
    incidencias: [
      {
        id: 501,
        tramo_id: 1001,
        tipo: "Demora en carga",
        estado: "abierta",
        severidad: "alta",
        fecha: "2026-12-16T09:52:00-06:00",
        direccion: "Planta Silao, andén 2",
        notas: "Nota interna que el cliente no debe ver.",
      },
    ],
  });

  it("R11: muestra tipo, severidad y fecha en un aviso informativo, sin controles", () => {
    render(<AvisoIncidenciasCliente tramo={tramoConIncidencia} />);

    expect(screen.getByText(/Demora en carga/)).toBeTruthy();
    expect(screen.getByText(/alta/)).toBeTruthy();
    expect(screen.getByText(/09:52/)).toBeTruthy();
    expect(screen.queryAllByRole("button")).toEqual([]);
    expect(screen.queryAllByRole("link")).toEqual([]);
  });

  it("R11/E3: no muestra dirección, notas, GEO ni ids aunque vengan en la respuesta", () => {
    render(<AvisoIncidenciasCliente tramo={tramoConIncidencia} />);

    expect(screen.queryByText(/Planta Silao/)).toBeNull();
    expect(screen.queryByText(/Nota interna/)).toBeNull();
    expect(screen.queryByText(/GEO-02/)).toBeNull();
    expect(screen.queryByText(/\b501\b/)).toBeNull();
    expect(screen.queryByText(/\b1001\b/)).toBeNull();
  });

  it("R11: no simula un estado si llega una respuesta anterior al cambio de contrato", () => {
    const incidencias = tramoConIncidencia.incidencias.map(({ tipo, severidad, fecha }) => ({
      tipo,
      severidad,
      fecha,
    }));
    // @ts-expect-error: una respuesta antigua carece del estado obligatorio de R9.
    render(<AvisoIncidenciasCliente tramo={{ ...tramoConIncidencia, incidencias }} />);

    expect(screen.queryByText(/abierta|en seguimiento|resuelta/i)).toBeNull();
  });

  it.each([
    ["abierta", "Abierta"],
    ["en_seguimiento", "En seguimiento"],
    ["resuelta", "Resuelta"],
  ] as const)("R11: si llega el estado %s lo presenta en español", (estado, etiqueta) => {
    const incidencias = tramoConIncidencia.incidencias.map((i) => ({ ...i, estado }));
    render(<AvisoIncidenciasCliente tramo={{ ...tramoConIncidencia, incidencias }} />);
    expect(screen.getByText(etiqueta)).toBeTruthy();
  });

  it("R11: no refleja estados ajenos al contrato en el portal", () => {
    const incidencias = tramoConIncidencia.incidencias.map((i) => ({
      ...i,
      estado: "GEO-02" as const,
    }));
    // @ts-expect-error: simula una respuesta dañada con información interna en el estado.
    render(<AvisoIncidenciasCliente tramo={{ ...tramoConIncidencia, incidencias }} />);
    expect(screen.queryByText(/GEO-02/)).toBeNull();
  });

  it("R11: sin tramo o sin incidencias no dibuja nada", () => {
    const { container, rerender } = render(<AvisoIncidenciasCliente tramo={undefined} />);
    expect(container.firstChild).toBeNull();

    rerender(<AvisoIncidenciasCliente tramo={crearTramo({ incidencias: [] })} />);
    expect(container.firstChild).toBeNull();
  });
});

it("R8 una cita sin programar no deja un hueco ni inventa hora", () => {
  const viaje = crearViaje({ tramos: [crearTramo({ descarga_programada: null })] });
  render(<ResumenMisViajes viaje={viaje} ahora={AHORA} />);
  expect(screen.getByText("Cita")).toBeTruthy();
  expect(screen.getByText("—")).toBeTruthy();
});
