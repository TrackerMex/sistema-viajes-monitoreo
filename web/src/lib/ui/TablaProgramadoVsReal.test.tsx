// @vitest-environment happy-dom
import { cleanup, render, screen, within } from "@testing-library/react";
import userEvent from "@testing-library/user-event";
import { afterEach, describe, expect, it, vi } from "vitest";

import type { Tramo } from "../dominio/viajes";
import { TablaProgramadoVsReal } from "./TablaProgramadoVsReal";

afterEach(cleanup);

const activo: Tramo = {
  id: 501,
  viaje_id: 100,
  tramo_numero: 3,
  estado: "en_curso",
  con_retraso: true,
  requiere_regreso_origen: false,
  es_favorito: false,
  es_ruta_frecuente: false,
  veces_usada: 0,
  incidencias: [],
  created_at: "2026-12-14T09:00:00Z",
  updated_at: "2026-12-16T06:42:00Z",
  origen: "Patio León",
  lugar_carga: "Planta Silao",
  destino: "Querétaro",
  ruta: "57D",
  operador_monitoreo: "GEO-03",
  instrucciones: "Usar el acceso norte.",
  salida_patio: "2026-12-16T02:00:00Z",
  salida_patio_real: "2026-12-16T01:57:00Z",
  cita_carga: "2026-12-16T04:00:00Z",
  cita_carga_real: "2026-12-16T04:00:00Z",
  salida_carga: "2026-12-16T05:50:00Z",
  salida_carga_real: "2026-12-16T06:42:00Z",
  descarga_programada: "2026-12-16T09:00:00Z",
  descarga_real: null,
};
const cancelado: Tramo = {
  ...activo,
  id: 499,
  tramo_numero: 1,
  estado: "cancelado",
  origen: "Celaya",
  instrucciones: "  ",
  operador_monitoreo: "GEO-01",
};
const props = { tramos: [cancelado, activo], alCambiar: vi.fn(), ocultarMonitorista: false };

function fila(nombre: string) {
  return screen.getByRole("row", { name: new RegExp(nombre) });
}

describe("TablaProgramadoVsReal", () => {
  it("R9: usa el tramo activo por omisión o número inválido, la vía y los lugares de cada hito", () => {
    const { rerender } = render(<TablaProgramadoVsReal {...props} />);
    expect(screen.getByRole("heading", { name: "Programado vs. real" })).toBeTruthy();
    expect(screen.getByText(/Patio León → Querétaro/)).toBeTruthy();
    expect(screen.getByText(/57D/)).toBeTruthy();
    expect(screen.getAllByRole("columnheader").map((th) => th.textContent)).toEqual([
      "Hito",
      "Programado",
      "Real",
      "Diferencia",
    ]);
    expect(screen.getAllByRole("rowheader")).toHaveLength(4);
    for (const nombre of [
      "Salida de patio Patio León",
      "Llegada a carga Planta Silao",
      "Salida de carga Planta Silao",
      "Descarga Querétaro",
    ]) {
      expect(screen.getByRole("rowheader", { name: nombre })).toBeTruthy();
    }
    rerender(<TablaProgramadoVsReal {...props} tramo={2} />);
    expect(screen.getByText(/Patio León → Querétaro/)).toBeTruthy();
    expect(screen.queryByText("Cancelado")).toBeNull();
  });

  it("R9: cambiar por teclado comunica el número real y conserva el foco al recibir el nuevo tramo", async () => {
    const usuario = userEvent.setup();
    const alCambiar = vi.fn();
    const { rerender } = render(<TablaProgramadoVsReal {...props} alCambiar={alCambiar} />);
    const opcion = screen.getByRole("button", { name: "Tramo 1" });
    expect(screen.getByRole("button", { name: "Tramo 3" }).getAttribute("aria-pressed")).toBe(
      "true",
    );
    opcion.focus();
    await usuario.keyboard("{Enter}");
    expect(alCambiar).toHaveBeenCalledWith(1);
    rerender(<TablaProgramadoVsReal {...props} alCambiar={alCambiar} tramo={1} />);
    expect(document.activeElement).toBe(opcion);
    expect(opcion.getAttribute("aria-pressed")).toBe("true");
    expect(screen.getByText(/Celaya → Querétaro/)).toBeTruthy();
  });

  it("R9 R10: regreso a origen solo cuando se requiere, sin segmentado para un único tramo", () => {
    const regreso = {
      ...activo,
      requiere_regreso_origen: true,
      regreso_origen_programado: "2026-12-16T13:00:00Z",
      regreso_origen_real: "2026-12-17T13:00:00Z",
    };
    const { rerender } = render(<TablaProgramadoVsReal {...props} tramos={[regreso]} />);
    expect(screen.queryByRole("button")).toBeNull();
    const ultima = within(fila("Regreso a origen"));
    expect(ultima.getByText("Patio León")).toBeTruthy();
    expect(ultima.getByText("+1440 min")).toBeTruthy();
    rerender(<TablaProgramadoVsReal {...props} tramos={[activo]} />);
    expect(screen.queryByText("Regreso a origen")).toBeNull();
  });

  it("R10: fecha y hora de CDMX, diferencia real menos programado incluso al cruzar medianoche", () => {
    render(<TablaProgramadoVsReal {...props} />);
    const [plan, real, diferencia] = within(fila("Salida de carga")).getAllByRole("cell");
    expect(plan?.textContent).toContain("15/12/2026");
    expect(plan?.textContent).toContain("23:50");
    expect(real?.textContent).toContain("16/12/2026");
    expect(real?.textContent).toContain("00:42");
    expect(diferencia?.textContent).toBe("+52 min");
    expect(diferencia?.classList.contains("text-retraso")).toBe(true);
    for (const valor of ["−3 min", "0 min"]) {
      expect(screen.getByText(valor).classList.contains("text-ok")).toBe(true);
    }
    const descarga = within(fila("Descarga"));
    expect(descarga.getAllByRole("cell")[1]?.textContent).toBe("—");
    expect(descarga.getByText("Pendiente").classList.contains("text-texto-tenue")).toBe(true);
    expect(screen.getByText("Usar el acceso norte.")).toBeTruthy();
    expect(screen.queryByRole("alert")).toBeNull();
  });

  it("R8 R10: solo monitoreo ve el GEO, ningún campo vacío ni aviso de instrucciones en blanco", () => {
    const sinDatos = {
      ...activo,
      instrucciones: "   ",
      lugar_carga: null,
      descarga_programada: null,
    };
    const { rerender, container } = render(
      <TablaProgramadoVsReal {...props} tramos={[sinDatos]} />,
    );
    expect(screen.getByText(/GEO-03/)).toBeTruthy();
    rerender(<TablaProgramadoVsReal {...props} tramos={[sinDatos]} ocultarMonitorista />);
    expect(container.innerHTML).not.toContain("GEO-03");
    expect(screen.getByText("+52 min")).toBeTruthy();
    expect(container.querySelector('[data-slot="alert"]')).toBeNull();
    expect(
      within(fila("Descarga"))
        .getAllByRole("cell")
        .map((td) => td.textContent),
    ).toEqual(["—", "—", "Pendiente"]);
    for (const celda of container.querySelectorAll("th,td"))
      expect(celda.textContent?.trim()).toBeTruthy();
  });

  it("R11: cancelado conserva sus horas y el chip neutro incluso con retraso", () => {
    render(<TablaProgramadoVsReal {...props} tramo={1} />);
    expect(screen.getByText("Cancelado").classList.contains("text-neutro")).toBe(true);
    expect(screen.getByText("GEO-01")).toBeTruthy();
    expect(screen.queryByText(/GEO-03/)).toBeNull();
    expect(within(fila("Salida de carga")).getByText("+52 min")).toBeTruthy();
    expect(screen.queryByText("Usar el acceso norte.")).toBeNull();
  });

  it("R9 R17 R18: cabeceras con scope, cifras tabulares y desplazamiento dentro de la hoja", () => {
    render(<TablaProgramadoVsReal {...props} />);
    const tabla = screen.getByRole("table");
    expect(tabla.parentElement?.classList.contains("overflow-x-auto")).toBe(true);
    // detalles-4/1: un solo desplazamiento (el de shadcn/table por dentro);
    // el contenedor de la tarjeta regresa a overflow-hidden, sin segunda
    // barra ni foco de más en ninguna pantalla que usa esta tabla.
    const contenedor = tabla.parentElement?.parentElement;
    expect(contenedor?.classList.contains("overflow-hidden")).toBe(true);
    expect(contenedor?.classList.contains("overflow-x-auto")).toBe(false);
    for (const th of screen.getAllByRole("columnheader"))
      expect(th.getAttribute("scope")).toBe("col");
    for (const th of screen.getAllByRole("rowheader")) expect(th.getAttribute("scope")).toBe("row");
    for (const td of screen.getAllByRole("cell")) {
      expect(td.classList.contains("text-right")).toBe(true);
      expect(td.classList.contains("tabular-nums")).toBe(true);
    }
    expect(tabla.querySelector(".truncate")).toBeNull();
  });
});
