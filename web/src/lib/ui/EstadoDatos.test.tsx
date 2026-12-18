// @vitest-environment happy-dom
// migracion-convivencia-lectura, R22 y R23: estados, textos, íconos, botón
// Reintentar y anuncio aria-live="polite" sin repetir con cada minuto.
import { cleanup, fireEvent, render, screen } from "@testing-library/react";
import { afterEach, describe, expect, it, vi } from "vitest";

import { EstadoDatos } from "./EstadoDatos";

afterEach(cleanup);

const clases = (elemento: Element | null | undefined) =>
  elemento?.getAttribute("class")?.split(/\s+/) ?? [];

describe("R22 y R23: EstadoDatos", () => {
  it("R22: al día muestra RefreshCw, tono neutro y texto exacto de hoy", () => {
    const ahora = new Date("2026-12-16T10:45:00-06:00");
    const { container } = render(
      <EstadoDatos estado="al_dia" ultimoRefresco="2026-12-16T10:42:00-06:00" ahora={ahora} />,
    );
    const caja = container.querySelector('[data-slot="estado-datos"]');
    expect(clases(caja)).toEqual(
      expect.arrayContaining(["bg-control", "text-texto", "min-h-11", "min-w-0"]),
    );
    const icono = caja?.querySelector("svg");
    expect(clases(icono)).toEqual(expect.arrayContaining(["lucide-refresh-cw", "size-4"]));
    expect(icono?.getAttribute("aria-hidden")).toBe("true");

    const parrafo = screen.getByText("Solo lectura. Datos de las 10:42 (hace 3 min).");
    expect(clases(parrafo)).toEqual(expect.arrayContaining(["wrap-break-word", "min-w-0"]));
  });

  it("R23: atrasado muestra Hourglass, el texto de atraso y anuncia una vez con aria-live='polite'", () => {
    const ahora1 = new Date("2026-12-16T10:45:00-06:00");
    const { container, rerender } = render(
      <EstadoDatos estado="al_dia" ultimoRefresco="2026-12-16T10:12:00-06:00" ahora={ahora1} />,
    );
    const regionViva = container.querySelector('[aria-live="polite"]');
    expect(regionViva?.textContent).toBe("");

    rerender(
      <EstadoDatos estado="atrasado" ultimoRefresco="2026-12-16T10:12:00-06:00" ahora={ahora1} />,
    );
    expect(
      screen.getByText(
        "Solo lectura. Los datos tienen atraso: la última copia es de las 10:12 (hace 33 min).",
      ),
    ).toBeTruthy();
    const icono = container.querySelector('[data-slot="estado-datos"] svg');
    expect(clases(icono)).toContain("lucide-hourglass");
    const anuncioInicial = regionViva?.textContent;
    expect(anuncioInicial).toBe("Solo lectura. Los datos tienen atraso.");

    // Avanza un minuto: cambia el texto visible pero NO cambia la región aria-live.
    const ahora2 = new Date("2026-12-16T10:46:00-06:00");
    rerender(
      <EstadoDatos estado="atrasado" ultimoRefresco="2026-12-16T10:12:00-06:00" ahora={ahora2} />,
    );
    expect(
      screen.getByText(
        "Solo lectura. Los datos tienen atraso: la última copia es de las 10:12 (hace 34 min).",
      ),
    ).toBeTruthy();
    expect(regionViva?.textContent).toBe(anuncioInicial);
  });

  it("R23: solo lectura muestra Hourglass y texto exacto", () => {
    const { container } = render(
      <EstadoDatos estado="sin_copia" ultimoRefresco={null} ahora={new Date()} />,
    );
    const caja = container.querySelector('[data-slot="estado-datos"]');
    expect(caja?.querySelector("p")?.textContent).toBe(
      "Solo lectura. La escritura está apagada en este arranque.",
    );
    expect(clases(caja?.querySelector("svg"))).toContain("lucide-hourglass");
  });

  it("R23: cargando reserva el espacio sin texto ni ícono", () => {
    const { container } = render(
      <EstadoDatos estado="cargando" ultimoRefresco={null} ahora={new Date()} />,
    );
    const caja = container.querySelector('[data-slot="estado-datos"]');
    expect(clases(caja)).toContain("min-h-11");
    expect(caja?.querySelector("svg")).toBeNull();
    expect(caja?.textContent).toBe("");
  });

  it("R23: error muestra CircleAlert, texto y botón Reintentar (enlace, 44x44, foco)", () => {
    const alReintentar = vi.fn();
    const { container } = render(
      <EstadoDatos
        estado="error"
        ultimoRefresco={null}
        ahora={new Date()}
        alReintentar={alReintentar}
      />,
    );
    const caja = container.querySelector('[data-slot="estado-datos"]');
    expect(caja?.querySelector("p")?.textContent).toBe(
      "No se pudo consultar el estado de los datos.",
    );
    expect(clases(caja?.querySelector("svg"))).toContain("lucide-circle-alert");
    const boton = screen.getByRole("button", { name: "Reintentar" });
    expect(clases(boton)).toEqual(expect.arrayContaining(["min-h-11", "focus-visible:foco"]));
    fireEvent.click(boton);
    expect(alReintentar).toHaveBeenCalledTimes(1);
  });
});
