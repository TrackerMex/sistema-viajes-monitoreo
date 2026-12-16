// @vitest-environment happy-dom
// sistema-de-diseno, R13–R18: Campo sobre el Field de shadcn.
import { cleanup, render, screen } from "@testing-library/react";
import userEvent from "@testing-library/user-event";
import { afterEach, describe, expect, it } from "vitest";

import { Campo } from "./Campo";

afterEach(cleanup);

const clases = (elemento: Element | null | undefined) =>
  elemento?.getAttribute("class")?.split(/\s+/) ?? [];
const campoDe = (control: HTMLElement) => control.closest('[data-slot="field"]');
const describedby = (control: HTMLElement) =>
  (control.getAttribute("aria-describedby") ?? "").split(/\s+/).filter(Boolean);

function todos() {
  return (
    <>
      <Campo tipo="texto" etiqueta="Folio" placeholder="TM-0000" />
      <Campo tipo="fecha" etiqueta="Fecha de carga" />
      <Campo tipo="hora" etiqueta="Cita de carga" />
      <Campo tipo="seleccion" etiqueta="Unidad">
        <option value="">Elige una unidad</option>
        <option value="1">TN-101</option>
      </Campo>
      <Campo tipo="busqueda" etiqueta="Buscar viaje" etiquetaOculta placeholder="Folio o unidad" />
    </>
  );
}

describe("R13: Campo y sus cinco tipos", () => {
  it("R13: cada tipo tiene su control y una etiqueta asociada", () => {
    render(todos());
    expect(screen.getByLabelText("Folio").getAttribute("type")).toBe("text");
    expect(screen.getByLabelText("Fecha de carga").getAttribute("type")).toBe("date");
    expect(screen.getByLabelText("Cita de carga").getAttribute("type")).toBe("time");
    expect(screen.getByLabelText("Unidad").tagName).toBe("SELECT");
    // El chevron del select mide 16 px, como todo ícono de campo (visual-direction §3).
    const chevron = screen.getByLabelText("Unidad").parentElement?.querySelector("svg");
    expect(chevron?.getAttribute("class")?.split(/\s+/)).toContain("size-4");
    expect(screen.getByLabelText("Buscar viaje").getAttribute("type")).toBe("search");
    expect(screen.getByRole("searchbox", { name: "Buscar viaje" })).toBeTruthy();
    expect(screen.getByRole("combobox", { name: "Unidad" })).toBeTruthy();
  });

  it("R13: 44 px, radio campo, borde borde-control, fondo fondo, texto cuerpo y foco visible", () => {
    render(todos());
    for (const nombre of ["Folio", "Fecha de carga", "Cita de carga", "Unidad"]) {
      const control = screen.getByLabelText(nombre);
      expect(clases(control), nombre).toEqual(
        expect.arrayContaining([
          "min-h-11",
          "rounded-campo",
          "border-borde-control",
          "bg-fondo",
          "text-cuerpo",
          "text-texto",
          "placeholder:text-texto-tenue",
          "focus-visible:foco",
        ]),
      );
    }
  });

  it("R13: la búsqueda va en píldora sobre control, con el foco en el grupo", () => {
    render(todos());
    const grupo = screen.getByLabelText("Buscar viaje").closest('[data-slot="input-group"]');
    expect(clases(grupo)).toEqual(
      expect.arrayContaining(["min-h-11", "rounded-pildora", "border-borde-control", "bg-control"]),
    );
    expect(clases(grupo)).toContain("has-[[data-slot=input-group-control]:focus-visible]:foco");
    const control = screen.getByLabelText("Buscar viaje");
    expect(clases(control)).toEqual(expect.arrayContaining(["text-cuerpo", "text-texto"]));
  });

  it("R13: la etiqueta es visible y el placeholder no la sustituye", () => {
    render(todos());
    const etiqueta = screen.getByText("Folio");
    expect(etiqueta.closest("label")).toBeTruthy();
    expect(clases(etiqueta.closest("label"))).not.toContain("sr-only");
    expect(screen.queryByLabelText("TM-0000")).toBeNull();
  });

  it("R13: los atributos nativos pasan al control", async () => {
    let valor = "";
    render(
      <Campo
        tipo="texto"
        etiqueta="Unidad"
        name="unidad"
        onChange={(evento) => {
          valor = evento.target.value;
        }}
      />,
    );
    const control = screen.getByLabelText("Unidad");
    expect(control.getAttribute("name")).toBe("unidad");
    await userEvent.setup().type(control, "TN-101");
    expect(valor).toBe("TN-101");
  });
});

describe("R14: ayuda del Campo", () => {
  it("R14: la ayuda va bajo la etiqueta en texto-tenue y se enlaza con aria-describedby", () => {
    render(<Campo tipo="texto" etiqueta="Folio" ayuda="Como aparece en la carta porte." />);
    const control = screen.getByLabelText("Folio");
    const ayuda = screen.getByText("Como aparece en la carta porte.");
    expect(describedby(control)).toEqual([ayuda.id]);
    expect(clases(ayuda)).toContain("text-texto-tenue");
    const orden = [...(campoDe(control)?.children ?? [])];
    expect(orden.indexOf(ayuda)).toBeGreaterThan(
      orden.indexOf(screen.getByText("Folio").closest("label") as Element),
    );
    expect(orden.indexOf(ayuda)).toBeLessThan(orden.findIndex((e) => e.contains(control)));
  });
});

describe("R15: error del Campo", () => {
  it("R15: el error va debajo del control en retraso, con CircleAlert oculto", () => {
    render(
      <Campo
        tipo="texto"
        etiqueta="Folio"
        ayuda="Como aparece en la carta porte."
        error="Escribe el folio."
      />,
    );
    const control = screen.getByLabelText("Folio");
    const error = screen
      .getByText("Escribe el folio.")
      .closest('[data-slot="field-error"]') as HTMLElement;
    expect(clases(error)).toContain("text-retraso");
    const icono = error.querySelector("svg");
    expect(icono?.getAttribute("aria-hidden")).toBe("true");
    expect(clases(icono)).toContain("lucide-circle-alert");
    const orden = [...(campoDe(control)?.children ?? [])];
    expect(orden.indexOf(error)).toBeGreaterThan(orden.findIndex((e) => e.contains(control)));
  });

  it("R15: borde retraso, aria-invalid, data-invalid y el error después de la ayuda en aria-describedby", () => {
    render(
      <Campo
        tipo="texto"
        etiqueta="Folio"
        ayuda="Como aparece en la carta porte."
        error="Escribe el folio."
      />,
    );
    const control = screen.getByLabelText("Folio");
    expect(control.getAttribute("aria-invalid")).toBe("true");
    expect(clases(control)).toContain("aria-invalid:border-retraso");
    expect(campoDe(control)?.hasAttribute("data-invalid")).toBe(true);
    const ayuda = screen.getByText("Como aparece en la carta porte.");
    const error = screen.getByText("Escribe el folio.").closest('[data-slot="field-error"]');
    expect(describedby(control)).toEqual([ayuda.id, error?.id]);
  });

  it("R15: sin texto de error no hay estado de error", () => {
    render(<Campo tipo="texto" etiqueta="Folio" error="   " />);
    const control = screen.getByLabelText("Folio");
    expect(control.getAttribute("aria-invalid")).toBeNull();
    expect(campoDe(control)?.hasAttribute("data-invalid")).toBe(false);
    expect(document.querySelector('[data-slot="field-error"]')).toBeNull();
    expect(control.hasAttribute("aria-describedby")).toBe(false);
  });

  it("R15: la búsqueda y la selección con error también marcan el borde", () => {
    render(
      <>
        <Campo tipo="busqueda" etiqueta="Buscar viaje" error="Sin resultados." />
        <Campo tipo="seleccion" etiqueta="Unidad" error="Elige una unidad.">
          <option value="">Elige una unidad</option>
        </Campo>
      </>,
    );
    const busqueda = screen.getByLabelText("Buscar viaje");
    expect(busqueda.getAttribute("aria-invalid")).toBe("true");
    expect(clases(busqueda.closest('[data-slot="input-group"]'))).toContain(
      "has-[[aria-invalid=true]]:border-retraso",
    );
    expect(screen.getByLabelText("Unidad").getAttribute("aria-invalid")).toBe("true");
  });
});

describe("R16: Campo obligatorio", () => {
  it("R16: required en el control y «(obligatorio)» en la etiqueta, en texto-tenue", () => {
    render(<Campo tipo="fecha" etiqueta="Fecha de carga" obligatorio />);
    const control = screen.getByLabelText(/Fecha de carga/);
    expect(control.hasAttribute("required")).toBe(true);
    const marca = screen.getByText("(obligatorio)");
    expect(marca.closest("label")).toBe((control as HTMLInputElement).labels?.[0]);
    expect(clases(marca)).toContain("text-texto-tenue");
  });
});

describe("R17: Campo de búsqueda", () => {
  it("R17: la lupa va oculta dentro del input-group y la etiqueta puede ser sr-only", () => {
    render(<Campo tipo="busqueda" etiqueta="Buscar viaje" etiquetaOculta />);
    const control = screen.getByRole("searchbox", { name: "Buscar viaje" });
    const grupo = control.closest('[data-slot="input-group"]') as HTMLElement;
    const lupa = grupo.querySelector("svg");
    expect(clases(control)).toEqual(
      expect.arrayContaining(["bg-transparent", "disabled:bg-transparent"]),
    );
    expect(lupa?.closest("label")?.htmlFor).toBe(control.id);
    expect(lupa?.getAttribute("aria-hidden")).toBe("true");
    expect(clases(lupa)).toEqual(expect.arrayContaining(["lucide-search", "size-4"]));
    expect(clases(screen.getByText("Buscar viaje").closest("label"))).toContain("sr-only");
  });

  it("R17: sin etiquetaOculta la etiqueta de la búsqueda se ve", () => {
    render(<Campo tipo="busqueda" etiqueta="Buscar viaje" />);
    expect(clases(screen.getByText("Buscar viaje").closest("label"))).not.toContain("sr-only");
  });
});

describe("R53: Campo multilínea", () => {
  it("R53: es un textarea con etiqueta, borde de control, radio campo, foco visible y error debajo", () => {
    render(
      <Campo
        tipo="multilinea"
        etiqueta="Instrucciones para el operador"
        error="Escribe no más de 2000 caracteres."
        rows={3}
      />,
    );
    const control = screen.getByLabelText("Instrucciones para el operador");
    expect(control.tagName).toBe("TEXTAREA");
    expect(clases(control)).toEqual(
      expect.arrayContaining([
        "rounded-campo",
        "border-borde-control",
        "bg-fondo",
        "text-cuerpo",
        "focus-visible:foco",
        "aria-invalid:border-retraso",
      ]),
    );
    expect(control.getAttribute("aria-invalid")).toBe("true");
    expect(screen.getByText("Escribe no más de 2000 caracteres.")).toBeTruthy();
  });

  it("R53: los atributos nativos (name, maxLength) pasan al textarea y deshabilitado se refleja", () => {
    render(
      <Campo
        tipo="multilinea"
        etiqueta="Instrucciones"
        name="instrucciones"
        maxLength={2000}
        disabled
      />,
    );
    const control = screen.getByLabelText("Instrucciones");
    expect(control.getAttribute("name")).toBe("instrucciones");
    expect(control.getAttribute("maxlength")).toBe("2000");
    expect(control.hasAttribute("disabled")).toBe(true);
  });
});

describe("R18: Campo deshabilitado", () => {
  it("R18: disabled en el control, data-disabled en el Field, fondo control y texto-tenue", () => {
    render(
      <>
        <Campo tipo="texto" etiqueta="Folio" disabled />
        <Campo tipo="seleccion" etiqueta="Unidad" disabled>
          <option value="">Elige una unidad</option>
        </Campo>
        <Campo tipo="busqueda" etiqueta="Buscar viaje" disabled />
      </>,
    );
    for (const nombre of ["Folio", "Unidad"]) {
      const control = screen.getByLabelText(nombre);
      expect(control.hasAttribute("disabled"), nombre).toBe(true);
      expect(campoDe(control)?.hasAttribute("data-disabled"), nombre).toBe(true);
      expect(clases(control), nombre).toEqual(
        expect.arrayContaining(["disabled:bg-control", "disabled:text-texto-tenue"]),
      );
    }
    const busqueda = screen.getByLabelText("Buscar viaje");
    expect(busqueda.hasAttribute("disabled")).toBe(true);
    expect(clases(busqueda.closest('[data-slot="input-group"]'))).toContain(
      "has-[:disabled]:text-texto-tenue",
    );
  });
});
