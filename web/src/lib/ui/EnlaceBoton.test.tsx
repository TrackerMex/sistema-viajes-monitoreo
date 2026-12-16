// @vitest-environment happy-dom
// sistema-de-diseno, R12 (y R8 para el enlace): EnlaceBoton.
import { cleanup, screen } from "@testing-library/react";
import userEvent from "@testing-library/user-event";
import { ChevronLeft } from "lucide-react";
import { afterEach, describe, expect, it } from "vitest";

import { VARIANTES_BOTON, type VarianteBoton } from "./Boton";
import { EnlaceBoton } from "./EnlaceBoton";
import { montarConRouter } from "./prueba/router";

afterEach(cleanup);

const clases = (elemento: Element | null | undefined) =>
  elemento?.getAttribute("class")?.split(/\s+/) ?? [];
const VARIANTES = Object.keys(VARIANTES_BOTON) as VarianteBoton[];

describe("R12: EnlaceBoton", () => {
  it("R12: es un enlace con href y el aspecto de Boton en cada variante", async () => {
    await montarConRouter(() =>
      VARIANTES.map((variante) => (
        <EnlaceBoton key={variante} to="/inicio" variante={variante}>
          Ir a Inicio {variante}
        </EnlaceBoton>
      )),
    );
    for (const variante of VARIANTES) {
      const enlace = screen.getByRole("link", { name: `Ir a Inicio ${variante}` });
      expect(enlace.tagName).toBe("A");
      expect(enlace.getAttribute("href")).toBe("/inicio");
      expect(clases(enlace)).toEqual(
        expect.arrayContaining(VARIANTES_BOTON[variante].split(/\s+/).filter(Boolean)),
      );
      expect(clases(enlace)).toEqual(
        expect.arrayContaining(["rounded-pildora", "min-h-11", "focus-visible:foco"]),
      );
    }
  });

  it("R12: principal por defecto y navega con clic", async () => {
    const router = await montarConRouter(() => (
      <EnlaceBoton to="/mis-viajes">Ir a Mis viajes</EnlaceBoton>
    ));
    const enlace = screen.getByRole("link", { name: "Ir a Mis viajes" });
    expect(clases(enlace)).toContain("bg-acento");
    await userEvent.setup().click(enlace);
    expect(router.state.location.pathname).toBe("/mis-viajes");
  });

  it("R8, R12: recibe el foco con el teclado y navega con Enter", async () => {
    const router = await montarConRouter(() => <EnlaceBoton to="/inicio">Ver viaje</EnlaceBoton>);
    const usuario = userEvent.setup();
    await usuario.tab();
    const enlace = screen.getByRole("link", { name: "Ver viaje" });
    expect(document.activeElement).toBe(enlace);
    await usuario.keyboard("{Enter}");
    expect(router.state.location.pathname).toBe("/inicio");
  });

  it("R12: solo con ícono lleva la etiqueta como nombre, 44 × 44 e ícono oculto", async () => {
    await montarConRouter(() => (
      <EnlaceBoton to="/inicio" icono={ChevronLeft} etiqueta="Volver a Viajes" variante="borde" />
    ));
    const enlace = screen.getByRole("link", { name: "Volver a Viajes" });
    expect(clases(enlace)).toContain("size-11");
    expect(enlace.querySelector("svg")?.getAttribute("aria-hidden")).toBe("true");
    expect(enlace.querySelector("svg")?.hasAttribute("data-icon")).toBe(false);
  });

  it("R12: con ícono y texto, el ícono lleva data-icon=inline-start y mide 20 px", async () => {
    await montarConRouter(() => (
      <EnlaceBoton to="/inicio" icono={ChevronLeft} variante="borde">
        Volver a Viajes
      </EnlaceBoton>
    ));
    const icono = screen.getByRole("link", { name: "Volver a Viajes" }).querySelector("svg");
    expect(icono?.getAttribute("data-icon")).toBe("inline-start");
    expect(clases(icono)).toContain("size-5");
  });
});
