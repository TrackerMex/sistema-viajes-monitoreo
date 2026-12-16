// @vitest-environment happy-dom
// pantalla-despacho, R4, R5, R13, R14 y R15: ColaViajes.
import { cleanup, render, screen } from "@testing-library/react";
import userEvent from "@testing-library/user-event";
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";

import type { Tramo, Viaje } from "../dominio/viajes";
import { ColaViajes } from "./ColaViajes";

afterEach(cleanup);

const ahora = "2026-12-15T17:58:00Z"; // 11:58 en America/Mexico_City

beforeEach(() => {
  vi.setSystemTime(new Date(ahora));
});
afterEach(() => {
  vi.useRealTimers();
});

const tramoBase: Tramo = {
  id: 2,
  viaje_id: 7,
  tramo_numero: 1,
  estado: "en_curso",
  con_retraso: false,
  origen: "León",
  destino: "Puebla",
  created_at: ahora,
  updated_at: ahora,
  es_favorito: false,
  es_ruta_frecuente: false,
  veces_usada: 0,
  incidencias: [],
  requiere_regreso_origen: false,
  salida_patio_real: "2026-12-15T15:52:00Z",
  descarga_programada: "2026-12-15T18:30:00Z", // 12:30 en CDMX
  gps_timestamp: "2026-12-15T17:45:00Z",
};

function viajeCon(cambios: Partial<Viaje>): Viaje {
  return {
    id: 7,
    cliente_id: 10,
    unidad_id: 2,
    economico: "TN-104",
    cliente_nombre: "Transportes Uno",
    operador: "Luis Ríos",
    con_retraso: false,
    con_incidencias: false,
    created_at: ahora,
    updated_at: ahora,
    es_multi_dia: false,
    estado: "en_curso",
    ultima_descarga: "2026-12-15T20:00:00Z",
    fecha_inicio: "2026-12-15",
    folio: "F-123",
    total_tramos: 1,
    tramos_completados: 0,
    tramos: [tramoBase],
    ...cambios,
  };
}

const clases = (elemento: Element | null | undefined) =>
  elemento?.getAttribute("class")?.split(/\s+/) ?? [];

describe("R4: ColaViajes dibuja cada tarjeta", () => {
  it("R4: folio, chip de estado, cliente y fecha, ruta del tramo activo, hora etiquetada y operador con avatar", () => {
    const alSeleccionar = vi.fn();
    render(
      <ColaViajes
        viajes={[
          viajeCon({
            tramos: [
              { ...tramoBase, id: 1, tramo_numero: 1, estado: "pendiente", origen: "Cancún" },
              tramoBase,
            ],
            total_tramos: 2,
          }),
        ]}
        seleccionado={7}
        alSeleccionar={alSeleccionar}
      />,
    );
    expect(screen.getByText("F-123")).toBeTruthy();
    expect(screen.getByText("Sin GPS")).toBeTruthy();
    expect(screen.getByText("Transportes Uno · 15/12/2026")).toBeTruthy();
    // Tramo activo: el en_curso, no el pendiente de número menor.
    expect(screen.getByText("León → Puebla")).toBeTruthy();
    expect(screen.getByText("Cita 12:30")).toBeTruthy();
    expect(screen.getByText("Luis Ríos")).toBeTruthy();
    expect(screen.getByText("TN-104")).toBeTruthy();
  });

  it("R4: con descarga real la hora dice Real y con retraso el chip lo dice", () => {
    render(
      <ColaViajes
        viajes={[
          viajeCon({
            id: 8,
            folio: "F-200",
            con_retraso: true,
            tramos: [
              {
                ...tramoBase,
                con_retraso: true,
                descarga_real: "2026-12-15T19:05:00Z", // 13:05 en CDMX
                gps_timestamp: null,
              },
            ],
          }),
        ]}
        seleccionado={8}
        alSeleccionar={vi.fn()}
      />,
    );
    expect(screen.getByText("Con retraso")).toBeTruthy();
    expect(screen.getByText("Real 13:05")).toBeTruthy();
  });

  it("R4: sin tramos muestra la ruta por defecto, la cita de ultima_descarga y Sin operador asignado", () => {
    render(
      <ColaViajes
        viajes={[
          viajeCon({
            id: 9,
            folio: "F-300",
            estado: "planificado",
            operador: null,
            tramos: [],
            ultima_descarga: "2026-12-15T20:00:00Z", // 14:00 en CDMX
          }),
        ]}
        seleccionado={9}
        alSeleccionar={vi.fn()}
      />,
    );
    expect(screen.getByText("Programado")).toBeTruthy();
    expect(screen.getByText("Sin ruta registrada")).toBeTruthy();
    expect(screen.getByText("Cita 14:00")).toBeTruthy();
    expect(screen.getByText("Sin operador asignado")).toBeTruthy();
  });

  it("R4: sin viajes no dibuja tarjetas", () => {
    const { container } = render(
      <ColaViajes viajes={[]} seleccionado={0} alSeleccionar={vi.fn()} />,
    );
    expect(container.querySelectorAll("button")).toHaveLength(0);
  });
});

describe("R5: selección en ColaViajes", () => {
  it("R5: la elegida lleva aria-current=true, fondo fondo y borde acento de 2 px; las demás no", () => {
    render(
      <ColaViajes
        viajes={[viajeCon({}), viajeCon({ id: 8, folio: "F-200" })]}
        seleccionado={8}
        alSeleccionar={vi.fn()}
      />,
    );
    const elegida = screen.getByRole("button", { name: /F-200/ });
    const otra = screen.getByRole("button", { name: /F-123/ });
    expect(elegida.getAttribute("aria-current")).toBe("true");
    expect(clases(elegida)).toEqual(
      expect.arrayContaining(["bg-fondo", "border-2", "border-acento"]),
    );
    expect(otra.getAttribute("aria-current")).toBeNull();
    expect(clases(otra)).not.toContain("border-acento");
  });

  it("R5: al pulsar otra tarjeta llama a alSeleccionar con su id", async () => {
    const alSeleccionar = vi.fn();
    render(
      <ColaViajes
        viajes={[viajeCon({}), viajeCon({ id: 8, folio: "F-200" })]}
        seleccionado={7}
        alSeleccionar={alSeleccionar}
      />,
    );
    await userEvent.setup().click(screen.getByRole("button", { name: /F-200/ }));
    expect(alSeleccionar).toHaveBeenCalledTimes(1);
    expect(alSeleccionar).toHaveBeenCalledWith(8);
  });
});

describe("R13: texto largo en ColaViajes", () => {
  it("R13: rutas, cliente y operador largos se parten sin truncarse", () => {
    const largo = "Transportes y Logística del Bajío Norte, S.A. de C.V.";
    render(
      <ColaViajes
        viajes={[
          viajeCon({
            cliente_nombre: largo,
            operador: "María Guadalupe de los Ángeles Hernández Villaseñor",
            tramos: [
              {
                ...tramoBase,
                origen: "San Juan del Río Querétaro Norte",
                destino: largo,
              },
            ],
          }),
        ]}
        seleccionado={7}
        alSeleccionar={vi.fn()}
      />,
    );
    const elementos = [
      screen.getByText((contenido) => contenido.startsWith(largo)),
      screen.getByText("María Guadalupe de los Ángeles Hernández Villaseñor"),
    ];
    for (const elemento of elementos) {
      expect(clases(elemento).join(" ")).not.toMatch(/truncate|line-clamp|whitespace-nowrap/);
      expect(clases(elemento)).toContain("wrap-break-word");
      expect(clases(elemento)).toContain("min-w-0");
    }
    expect(screen.getByText(/San Juan del Río Querétaro Norte/)).toBeTruthy();
  });
});

describe("R14: carrusel y controles en ColaViajes", () => {
  it("R14: en celular la lista es un carrusel horizontal que respeta prefers-reduced-motion", () => {
    const { container } = render(
      <ColaViajes viajes={[viajeCon({})]} seleccionado={7} alSeleccionar={vi.fn()} />,
    );
    const lista = container.querySelector("ul") as HTMLElement;
    expect(clases(lista)).toEqual(
      expect.arrayContaining([
        "max-md:flex-row",
        "max-md:overflow-x-auto",
        "motion-reduce:scroll-auto",
      ]),
    );
  });

  it("R14: cada tarjeta es un control enfocado de al menos 44 px, activable con teclado", async () => {
    const alSeleccionar = vi.fn();
    render(
      <ColaViajes
        viajes={[viajeCon({}), viajeCon({ id: 8, folio: "F-200" })]}
        seleccionado={7}
        alSeleccionar={alSeleccionar}
      />,
    );
    const tarjeta = screen.getByRole("button", { name: /F-200/ });
    expect(clases(tarjeta)).toEqual(expect.arrayContaining(["min-h-11", "focus-visible:foco"]));
    tarjeta.focus();
    expect(document.activeElement).toBe(tarjeta);
    await userEvent.setup().keyboard("{Enter}");
    expect(alSeleccionar).toHaveBeenCalledWith(8);
    await userEvent.setup().keyboard(" ");
    expect(alSeleccionar).toHaveBeenCalledTimes(2);
  });
});

describe("R15: tokens en ColaViajes", () => {
  it("R15: las tarjetas usan solo tokens (tarjeta, fondo, acento, radio chip) y ningun estilo en línea", () => {
    const { container } = render(
      <ColaViajes
        viajes={[viajeCon({}), viajeCon({ id: 8, folio: "F-200" })]}
        seleccionado={7}
        alSeleccionar={vi.fn()}
      />,
    );
    const [elegida, otra] = [...container.querySelectorAll("button")];
    expect(clases(elegida)).toEqual(expect.arrayContaining(["bg-fondo", "border-acento"]));
    expect(clases(otra)).toEqual(expect.arrayContaining(["bg-tarjeta", "rounded-chip"]));
    expect(container.querySelector("[style]")).toBeNull();
    const todas = [...container.querySelectorAll("*")].map((e) => e.getAttribute("class") ?? "");
    expect(todas.join(" ")).not.toMatch(/bg-\[#|text-\[#|rounded-\[|#[0-9a-fA-F]{6}/);
  });
});
