// @vitest-environment happy-dom
// pantalla-despacho, R8, R13, R14, R15: Tabla de viajes con columnas Folio,
// Ruta, Operador, Unidad, Cita y Estado; la fila no es el control; texto
// largo sin truncar y desplazamiento horizontal interno.
import { cleanup, screen, within } from "@testing-library/react";
import { afterEach, describe, expect, it } from "vitest";

import type { Viaje } from "../dominio/viajes";
import { Tabla } from "./Tabla";
import { montarConRouter } from "./prueba/router";

afterEach(cleanup);

function crearViaje(parcial: Partial<Viaje> = {}): Viaje {
  return {
    id: 101,
    folio: "TRK-2026-0101",
    cliente_id: 1,
    cliente_nombre: "Alimentos del Bajío S.A. de C.V.",
    unidad_id: 11,
    economico: "TN-101",
    operador: "Carlos Mendoza",
    estado: "en_curso",
    con_retraso: false,
    con_incidencias: false,
    es_multi_dia: false,
    fecha_inicio: "2026-12-16",
    fecha_fin: null,
    primera_salida: "2026-12-16T08:00:00-06:00",
    ultima_descarga: "2026-12-16T18:30:00-06:00",
    total_tramos: 1,
    tramos_completados: 0,
    created_at: "2026-12-16T07:00:00-06:00",
    updated_at: "2026-12-16T09:00:00-06:00",
    tramos: [
      {
        id: 1001,
        viaje_id: 101,
        tramo_numero: 1,
        estado: "en_curso",
        con_retraso: false,
        origen: "Monterrey",
        destino: "Guadalajara",
        ruta: "Monterrey → Guadalajara",
        descarga_programada: "2026-12-16T16:45:00-06:00",
        salida_patio_real: "2026-12-16T08:15:00-06:00",
        gps_timestamp: new Date().toISOString(),
        es_favorito: false,
        es_ruta_frecuente: false,
        requiere_regreso_origen: false,
        incidencias: [],
        veces_usada: 1,
        created_at: "2026-12-16T07:00:00-06:00",
        updated_at: "2026-12-16T09:00:00-06:00",
      },
    ],
    ...parcial,
  };
}

const clases = (elemento: Element | null | undefined) =>
  elemento?.getAttribute("class")?.split(/\s+/) ?? [];

describe("R8, R13–R15: Tabla", () => {
  it("R8: muestra las 7 columnas con ETA siempre presente, con encabezado en tarjeta, separadores y folio como único enlace", async () => {
    const viaje = crearViaje();
    await montarConRouter(() => <Tabla viajes={[viaje]} />);

    const tabla = screen.getByRole("table");
    const encabezados = within(tabla)
      .getAllByRole("columnheader")
      .map((th) => th.textContent?.trim());
    expect(encabezados).toEqual(["Folio", "Ruta", "Operador", "Unidad", "Cita", "ETA", "Estado"]);

    const thead = tabla.querySelector("thead");
    expect(clases(thead)).toContain("bg-tarjeta");

    const filas = within(tabla).getAllByRole("row");
    const filaDatos = filas[1]!;
    expect(clases(filaDatos)).toContain("border-separador");
    expect(filaDatos.getAttribute("role")).toBeNull();
    expect(filaDatos.onclick).toBeNull();

    const enlace = within(filaDatos).getByRole("link", { name: "TRK-2026-0101" });
    expect(enlace.getAttribute("href")).toBe("/viajes/101");
    expect(clases(enlace)).toContain("min-w-11");
    expect(clases(enlace)).toEqual(expect.arrayContaining(["min-h-11", "focus-visible:foco"]));
    expect(within(filaDatos).getByText("16/12/2026")).toBeTruthy();

    expect(within(filaDatos).getByText("Monterrey → Guadalajara")).toBeTruthy();
    expect(within(filaDatos).getByText("Alimentos del Bajío S.A. de C.V.")).toBeTruthy();
    expect(within(filaDatos).getByText("Carlos Mendoza")).toBeTruthy();
    expect(within(filaDatos).getByText("CM")).toBeTruthy();
    expect(within(filaDatos).getByText("TN-101")).toBeTruthy();

    const cita = within(filaDatos).getByText("16:45");
    expect(clases(cita.closest("td"))).toEqual(
      expect.arrayContaining(["text-right", "tabular-nums"]),
    );

    expect(within(filaDatos).getByText("Sin GPS")).toBeTruthy();
  });

  it("R8: usa ultima_descarga si concluyó o «—» si no hay cita", async () => {
    const conUltima = crearViaje({
      id: 102,
      folio: "TRK-2026-0102",
      estado: "completado",
      ultima_descarga: "2026-12-16T20:15:00-06:00",
      tramos: [
        {
          ...crearViaje().tramos![0]!,
          estado: "completado",
          descarga_programada: "2026-12-16T21:15:00-06:00",
        },
      ],
    });
    const sinCita = crearViaje({
      id: 103,
      folio: "TRK-2026-0103",
      operador: null,
      ultima_descarga: null,
      tramos: [],
    });

    await montarConRouter(() => <Tabla viajes={[conUltima, sinCita]} />);

    expect(screen.getByText("20:15")).toBeTruthy();
    expect(screen.getByText("Completado")).toBeTruthy();
    expect(screen.getAllByText("—").length).toBeGreaterThanOrEqual(2);
    expect(screen.getByText("Sin asignar")).toBeTruthy();
    expect(screen.queryByText("SA")).toBeNull();
    expect(screen.getByText("Sin ruta registrada")).toBeTruthy();
  });

  it("R13: parte textos largos sin truncar y usa desplazamiento horizontal interno", async () => {
    const largo = crearViaje({
      cliente_nombre: "Distribuidora Logística Internacional del Centro y Norte S.A. de C.V.",
      operador: "María Fernanda Guadalupe Hernández Villalobos",
      tramos: [
        {
          ...crearViaje().tramos![0]!,
          origen: "Parque Industrial Querétaro Norte",
          destino: "Centro de Distribución Metropolitano Sur",
        },
      ],
    });

    await montarConRouter(() => <Tabla viajes={[largo]} />);

    const tabla = screen.getByRole("table");
    const contenedor = tabla.closest('[data-slot="table-container"]') ?? tabla.parentElement;
    expect(clases(contenedor)).toContain("overflow-x-auto");

    for (const elemento of tabla.querySelectorAll("td, th, p, span")) {
      expect(clases(elemento)).not.toContain("truncate");
    }
    expect(screen.getByText(/Parque Industrial Querétaro Norte/)).toBeTruthy();
  });
  it("R12: con `etas` muestra la columna ETA opcional sin romper la llamada sin ella", async () => {
    const viaje = crearViaje();
    await montarConRouter(() => (
      <Tabla viajes={[viaje]} etas={{ 101: "2026-12-16T19:10:00-06:00" }} />
    ));
    const tabla = screen.getByRole("table");
    expect(within(tabla).getByRole("columnheader", { name: "ETA" })).toBeTruthy();
    expect(within(tabla).getByText(/19:10|13:10/)).toBeTruthy();
  });
  it("R12 (4b/6): la columna ETA está siempre, con «—» mientras carga o sin dato", async () => {
    const viaje = crearViaje();
    await montarConRouter(() => <Tabla viajes={[viaje]} />);
    const tabla = screen.getByRole("table");
    expect(within(tabla).getByRole("columnheader", { name: "ETA" })).toBeTruthy();
    expect(within(tabla).getAllByRole("row")[1]?.querySelectorAll("td")[5]?.textContent).toContain(
      "—",
    );
  });
});
