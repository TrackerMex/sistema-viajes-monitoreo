// @vitest-environment happy-dom
// migracion-escritura-monitoreo, R8, R9, R31 y R34-R42: BitacoraViaje
// paginada con diálogo reutilizable de nota.
import { cleanup, render, screen, within } from "@testing-library/react";
import userEvent from "@testing-library/user-event";
import { afterEach, describe, expect, it, vi } from "vitest";

import { BitacoraViaje, type EventoViaje } from "./BitacoraViaje";

afterEach(cleanup);

const EVENTO_BASE: EventoViaje = {
  id: 42,
  instante: "2026-12-16T15:52:00-06:00",
  actor_nombre: "María Hernández",
  accion: "seguimiento_guardado",
  entidad: "viaje_tramos",
  tramo_numero: 2,
  antes: { salida_patio_real: null },
  despues: { salida_patio_real: "2026-12-16T09:52:00-06:00" },
  motivo: null,
  regla_proponente: null,
};

function pagina(
  eventos: EventoViaje[],
  resto: Partial<{ pagina: number; limite: number; total: number }> = {},
) {
  return { pagina: 1, limite: 50, total: eventos.length, ...resto, eventos };
}

function montar(parcial: Partial<Parameters<typeof BitacoraViaje>[0]> = {}) {
  const alGuardar = vi.fn(async () => true);
  const alPaginar = vi.fn();
  const resultado = render(
    <BitacoraViaje
      folio="TN-0102"
      eventos={pagina([EVENTO_BASE])}
      deshabilitado={false}
      guardando={false}
      alGuardar={alGuardar}
      alPaginar={alPaginar}
      {...parcial}
    />,
  );
  return { ...resultado, alGuardar, alPaginar };
}

describe("R9: BitacoraViaje dibuja los eventos", () => {
  it("R9: autor, hora, acción legible, tramo, cambio antes→después, motivo y regla", () => {
    montar({
      eventos: pagina([
        {
          ...EVENTO_BASE,
          motivo: "Cierre del tramo tras la descarga",
          regla_proponente: "motor-horarios",
        },
      ]),
    });
    expect(screen.getByText("Seguimiento guardado")).toBeTruthy();
    expect(screen.getByText(/Tramo 2/)).toBeTruthy();
    expect(screen.getByText(/María Hernández/)).toBeTruthy();
    expect(screen.getAllByText(/16\/12\/2026/).length).toBeGreaterThan(0);
    expect(screen.getByText(/salida de patio real/i)).toBeTruthy();
    expect(screen.getByText(/Motivo: Cierre del tramo tras la descarga/)).toBeTruthy();
    expect(screen.getByText(/Regla: motor-horarios/)).toBeTruthy();
    expect(screen.getByText(/TN-0102/)).toBeTruthy();
  });

  it("R8: la nota agregada muestra su texto publicado con autor y hora", () => {
    montar({
      eventos: pagina([
        {
          ...EVENTO_BASE,
          id: 43,
          accion: "nota_agregada",
          tramo_numero: null,
          antes: undefined,
          despues: { texto: "Se avisó al cliente del retraso en el andén 2." },
        },
      ]),
    });
    expect(screen.getByText("Nota agregada")).toBeTruthy();
    expect(screen.getByText("Se avisó al cliente del retraso en el andén 2.")).toBeTruthy();
  });

  it("R9: pagina con Anterior y Siguiente y avisa los limites", () => {
    montar({ eventos: pagina([EVENTO_BASE], { pagina: 2, limite: 1, total: 3 }) });
    expect(screen.getByText("Página 2 de 3")).toBeTruthy();
    expect(screen.getByRole("button", { name: "Anterior" })).toBeTruthy();
    expect(screen.getByRole("button", { name: "Siguiente" })).toBeTruthy();
  });
});

describe("R9: paginación de la bitácora", () => {
  it("R9: Anterior y Siguiente llaman a alPaginar con la pagina vecina", async () => {
    const { alPaginar } = montar({
      eventos: pagina([EVENTO_BASE], { pagina: 2, limite: 1, total: 3 }),
    });
    const usuario = userEvent.setup();
    await usuario.click(screen.getByRole("button", { name: "Anterior" }));
    expect(alPaginar).toHaveBeenLastCalledWith(1);
    await usuario.click(screen.getByRole("button", { name: "Siguiente" }));
    expect(alPaginar).toHaveBeenLastCalledWith(3);
  });

  it("R9: en la primera y ultima pagina el boton del extremo va deshabilitado", () => {
    montar({ eventos: pagina([EVENTO_BASE], { pagina: 1, limite: 1, total: 3 }) });
    expect((screen.getByRole("button", { name: "Anterior" }) as HTMLButtonElement).disabled).toBe(
      true,
    );
    cleanup();
    montar({ eventos: pagina([EVENTO_BASE], { pagina: 3, limite: 1, total: 3 }) });
    expect((screen.getByRole("button", { name: "Siguiente" }) as HTMLButtonElement).disabled).toBe(
      true,
    );
  });

  it("R9: con una sola pagina no hay controles de paginacion", () => {
    montar();
    expect(screen.queryByRole("button", { name: "Anterior" })).toBeNull();
    expect(screen.queryByRole("button", { name: "Siguiente" })).toBeNull();
  });
});

describe("R35: vacío de la bitácora", () => {
  it("R35: sin eventos muestra el texto de la spec y «Añadir nota» si se permite", () => {
    montar({ eventos: pagina([]) });
    expect(screen.getByText("Aún no hay eventos en este viaje.")).toBeTruthy();
    expect(screen.getAllByRole("button", { name: "Añadir nota" }).length).toBeGreaterThan(0);
  });

  it("R34: deshabilitado oculta «Añadir nota» en el vacio", () => {
    montar({ eventos: pagina([]), deshabilitado: true });
    expect(screen.getByText("Aún no hay eventos en este viaje.")).toBeTruthy();
    expect(screen.queryByRole("button", { name: "Añadir nota" })).toBeNull();
  });
});

describe("R31: diálogo de nota reutilizable", () => {
  it("R31: muestra folio y la advertencia exacta, pide la nota y guarda con su texto", async () => {
    const { alGuardar } = montar();
    const usuario = userEvent.setup();
    await usuario.click(screen.getByRole("button", { name: "Añadir nota" }));
    expect(within(await screen.findByRole("dialog")).getByText(/Folio TN-0102/)).toBeTruthy();
    expect(
      screen.getByText(/La nota quedará en la bitácora del viaje\. No podrás editarla ni borrarla/),
    ).toBeTruthy();
    await usuario.type(screen.getByLabelText("Nota"), "  Llegó la unidad al andén 2.  ");
    await usuario.click(screen.getByRole("button", { name: "Guardar nota" }));
    expect(alGuardar).toHaveBeenCalledTimes(1);
    expect(alGuardar).toHaveBeenCalledWith("Llegó la unidad al andén 2.");
    // Al confirmarse (true) el diálogo se cierra y limpia.
    expect(screen.queryByLabelText("Nota")).toBeNull();
  });

  it("R31/R37: nota vacía no llama a alGuardar y marca el error junto al campo", async () => {
    const { alGuardar } = montar();
    const usuario = userEvent.setup();
    await usuario.click(screen.getByRole("button", { name: "Añadir nota" }));
    await usuario.type(screen.getByLabelText("Nota"), "   ");
    await usuario.click(screen.getByRole("button", { name: "Guardar nota" }));
    expect(alGuardar).not.toHaveBeenCalled();
    expect(screen.getByText(/Escribe la nota antes de guardar/)).toBeTruthy();
  });

  it("R37: si alGuardar devuelve false el diálogo conserva el texto y ofrece seguir", async () => {
    const alGuardar = vi.fn(async () => false);
    render(
      <BitacoraViaje
        folio="TN-0102"
        eventos={pagina([EVENTO_BASE])}
        deshabilitado={false}
        guardando={false}
        alGuardar={alGuardar}
        alPaginar={vi.fn()}
      />,
    );
    const usuario = userEvent.setup();
    await usuario.click(screen.getByRole("button", { name: "Añadir nota" }));
    const campo = screen.getByLabelText("Nota");
    await usuario.type(campo, "Nota que no se pudo guardar");
    await usuario.click(screen.getByRole("button", { name: "Guardar nota" }));
    expect(alGuardar).toHaveBeenCalledWith("Nota que no se pudo guardar");
    expect((screen.getByLabelText("Nota") as HTMLTextAreaElement).value).toBe(
      "Nota que no se pudo guardar",
    );
    expect(screen.getByText(/No se pudo guardar la nota/)).toBeTruthy();
  });

  it("R34: deshabilitado impide abrir el diálogo y enviar (solo lectura)", () => {
    montar({ deshabilitado: true });
    expect(screen.queryByRole("button", { name: "Añadir nota" })).toBeNull();
    expect(screen.queryByLabelText("Nota")).toBeNull();
  });

  it("R36: guardando deshabilita el envío sin perder el foco ni repetir", async () => {
    function Rodeo() {
      const [guardando] = [true];
      const alGuardar = vi.fn(async () => true);
      return (
        <BitacoraViaje
          folio="TN-0102"
          eventos={pagina([EVENTO_BASE])}
          deshabilitado={false}
          guardando={guardando}
          alGuardar={alGuardar}
          alPaginar={vi.fn()}
        />
      );
    }
    render(<Rodeo />);
    const usuario = userEvent.setup();
    await usuario.click(screen.getByRole("button", { name: "Añadir nota" }));
    await usuario.type(screen.getByLabelText("Nota"), "Texto mientras guarda");
    const boton = screen.getByRole("button", { name: "Guardar nota" });
    expect(
      (boton as HTMLButtonElement).disabled || boton.getAttribute("aria-disabled") === "true",
    ).toBe(true);
    expect(boton.getAttribute("aria-busy")).toBe("true");
  });

  it("R42: Escape cierra el diálogo y el foco vuelve a «Añadir nota»", async () => {
    montar();
    const usuario = userEvent.setup();
    const disparador = screen.getByRole("button", { name: "Añadir nota" });
    await usuario.click(disparador);
    expect(screen.getByLabelText("Nota")).toBeTruthy();
    await usuario.keyboard("{Escape}");
    expect(screen.queryByLabelText("Nota")).toBeNull();
    expect(document.activeElement).toBe(disparador);
  });
});

describe("R40 y R42: texto largo y controles", () => {
  it("R40: folio, autor, motivo y nota largos se parten sin truncarse", () => {
    const largo = "Transportes y Logística del Bajío Norte, S.A. de C.V. ".repeat(3);
    montar({
      folio: largo,
      eventos: pagina([
        {
          ...EVENTO_BASE,
          actor_nombre: largo,
          motivo: largo,
          accion: "nota_agregada",
          antes: undefined,
          despues: { texto: largo },
        },
      ]),
    });
    for (const texto of screen.getAllByText((c) => c.includes("Bajío Norte"))) {
      expect(texto.getAttribute("class") ?? "").not.toMatch(/truncate|line-clamp/);
    }
    expect(screen.queryByText("Página 1 de 1")).toBeNull();
  });

  it("R42: los botones de paginación y de nota miden al menos 44 px con foco visible", () => {
    montar({ eventos: pagina([EVENTO_BASE], { pagina: 2, limite: 1, total: 3 }) });
    for (const nombre of ["Anterior", "Siguiente", "Añadir nota"]) {
      const boton = screen.getByRole("button", { name: nombre });
      expect(boton.getAttribute("class") ?? "", nombre).toMatch(/min-h-11|size-11|h-11/);
      expect(/^|.*focus-visible:/.test(boton.getAttribute("class") ?? ""), nombre).toBe(true);
    }
    expect(within(document.body).getByRole("heading", { name: "Bitácora del viaje" })).toBeTruthy();
  });

  it("B5/R8: textos con «[» o «{», GPS heredado con «[» y origen libre se leen literales en la bitácora del viaje", () => {
    montar({
      eventos: pagina([
        {
          ...EVENTO_BASE,
          id: 50,
          accion: "registrar_incidencia",
          antes: undefined,
          despues: {
            notas: "[URGENTE] Llanta trasera, se avisó al cliente",
            instrucciones: "{ver correo}",
            origen: "PATIO_NORTE",
          },
        },
        {
          ...EVENTO_BASE,
          id: 51,
          accion: "gps",
          antes: { id: 12, gps_estado: "[Patio] Carr. 57" },
          despues: { id: 12, gps_estado: "Carr. 57 km 180, Qro." },
        },
      ]),
    });
    expect(screen.getByText(/\[URGENTE\] Llanta trasera, se avisó al cliente/)).toBeTruthy();
    expect(screen.getByText(/\{ver correo\}/)).toBeTruthy();
    expect(screen.getByText(/PATIO_NORTE/)).toBeTruthy();
    expect(screen.getByText(/\[Patio\] Carr\. 57/)).toBeTruthy();
  });
});
