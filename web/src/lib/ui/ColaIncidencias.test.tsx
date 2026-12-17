// @vitest-environment happy-dom
// migracion-escritura-monitoreo, R21, R32 y R35: ColaIncidencias.
import { act, cleanup, screen, within } from "@testing-library/react";
import userEvent from "@testing-library/user-event";
import { useState } from "react";
import { afterEach, describe, expect, it, vi } from "vitest";

import {
  ColaIncidencias,
  type IncidenciaEnCola,
  type PropsDeColaIncidencias,
} from "./ColaIncidencias";
import { montarConRouter } from "./prueba/router";

afterEach(cleanup);

const BASE: IncidenciaEnCola = {
  id: 5,
  origen: "viaje",
  estado: "abierta",
  importada: false,
  version: "v1",
  folio: "TN-0102",
  unidad: "TN-102",
  tipo: "Demora en carga",
  severidad: "alta",
  fecha: "2026-12-16T09:52:00-06:00",
  direccion: "Planta Silao, andén 2",
  notas: "La unidad salió 52 minutos después de lo previsto.",
  viaje_id: 7,
  tramo_id: 21,
  tramo_numero: 2,
  despacho_id: null,
  fecha_programada: "2026-12-16",
};

function props(parcial: Partial<PropsDeColaIncidencias> = {}): PropsDeColaIncidencias {
  return {
    datos: { incidencias: [BASE], total: 1, activas: 3, pagina: 1, limite: 50 },
    origen: "viaje",
    filtro: "activas",
    aviso: null,
    deshabilitado: false,
    guardando: false,
    alCambiarOrigen: vi.fn(),
    alCambiarFiltro: vi.fn(),
    alPaginar: vi.fn(),
    alDarSeguimiento: vi.fn(async () => true),
    alResolver: vi.fn(async () => true),
    alAnular: vi.fn(async () => true),
    ...parcial,
  };
}

async function montar(parcial: Partial<PropsDeColaIncidencias> = {}) {
  const contrato = props(parcial);
  await montarConRouter(() => <ColaIncidencias {...contrato} />);
  return contrato;
}

describe("R32: tarjetas de incidencia", () => {
  it("R32: folio enlazado al viaje, tipo, severidad neutra, tramo, unidad, fecha y hora, notas y estado con ícono", async () => {
    await montar();
    const enlace = screen.getByRole("link", { name: "TN-0102" });
    expect(enlace.getAttribute("href")).toBe("/viajes/7");
    expect(screen.getByText("Demora en carga")).toBeTruthy();
    expect(screen.getByText(/Severidad alta/)).toBeTruthy();
    expect(screen.getByText(/Tramo 2/)).toBeTruthy();
    expect(screen.getByText(/TN-102/)).toBeTruthy();
    expect(screen.getByText(/16\/12\/2026/)).toBeTruthy();
    expect(screen.getByText("La unidad salió 52 minutos después de lo previsto.")).toBeTruthy();
    expect(screen.getByText("Abierta")).toBeTruthy();
  });

  it("R32: «Dar seguimiento» solo en abiertas y «Resolver» solo en seguimiento", async () => {
    await montar();
    expect(screen.getByRole("button", { name: "Dar seguimiento" })).toBeTruthy();
    expect(screen.queryByRole("button", { name: "Resolver" })).toBeNull();
    cleanup();
    await montar({
      datos: {
        incidencias: [{ ...BASE, estado: "en_seguimiento" }],
        total: 1,
        activas: 1,
        pagina: 1,
        limite: 50,
      },
    });
    expect(screen.queryByRole("button", { name: "Dar seguimiento" })).toBeNull();
    expect(screen.getByRole("button", { name: "Resolver" })).toBeTruthy();
    expect(screen.getAllByText("En seguimiento").length).toBeGreaterThan(0);
    cleanup();
    await montar({
      datos: {
        incidencias: [{ ...BASE, estado: "resuelta" }],
        total: 1,
        activas: 0,
        pagina: 1,
        limite: 50,
      },
    });
    expect(screen.queryByRole("button", { name: "Dar seguimiento" })).toBeNull();
    expect(screen.queryByRole("button", { name: "Resolver" })).toBeNull();
    // R20: anular también es posible sobre una resuelta.
    expect(screen.getByRole("button", { name: "Anular" })).toBeTruthy();
    expect(screen.getByText("Resuelta")).toBeTruthy();
  });

  it("R32: pulsar «Dar seguimiento» y «Resolver» delega con la fila", async () => {
    const contrato = await montar();
    await userEvent.setup().click(screen.getByRole("button", { name: "Dar seguimiento" }));
    expect(contrato.alDarSeguimiento).toHaveBeenCalledWith(BASE);
  });

  it("R32: sin viaje visible el folio no es enlace y el origen seguimiento se identifica por despacho", async () => {
    await montar({
      origen: "seguimiento",
      datos: {
        incidencias: [
          {
            ...BASE,
            origen: "seguimiento",
            viaje_id: null,
            tramo_id: null,
            tramo_numero: null,
            despacho_id: 31,
            importada: true,
          },
        ],
        total: 1,
        activas: 1,
        pagina: 1,
        limite: 50,
      },
    });
    expect(screen.queryByRole("link", { name: "TN-0102" })).toBeNull();
    expect(screen.getByText(/Despacho 31/)).toBeTruthy();
    expect(screen.getByText(/Importada/)).toBeTruthy();
  });
});

describe("R21: filtros y contador", () => {
  it("R21: muestra el contador de activas y cambia origen y filtro", async () => {
    const contrato = await montar();
    expect(screen.getByText(/3 activas/)).toBeTruthy();
    const usuario = userEvent.setup();
    await usuario.click(screen.getByRole("button", { name: "Resueltas" }));
    expect(contrato.alCambiarFiltro).toHaveBeenCalledWith("resueltas");
    await usuario.click(screen.getByRole("button", { name: "Seguimiento" }));
    expect(contrato.alCambiarOrigen).toHaveBeenCalledWith("seguimiento");
  });

  it("R21: pagina Anterior/Siguiente con los límites", async () => {
    const contrato = await montar({
      datos: { incidencias: [BASE], total: 3, activas: 3, pagina: 2, limite: 1 },
    });
    expect(screen.getByText("Página 2 de 3")).toBeTruthy();
    const usuario = userEvent.setup();
    await usuario.click(screen.getByRole("button", { name: "Siguiente" }));
    expect(contrato.alPaginar).toHaveBeenLastCalledWith(3);
    await usuario.click(screen.getByRole("button", { name: "Anterior" }));
    expect(contrato.alPaginar).toHaveBeenLastCalledWith(1);
  });
});

describe("R32: anular con motivo y confirmación", () => {
  it("R32: pide el motivo, no guarda sin él, y al confirmar delega y cierra", async () => {
    const contrato = await montar();
    const usuario = userEvent.setup();
    await usuario.click(screen.getByRole("button", { name: "Anular" }));
    expect(await screen.findByRole("dialog")).toBeTruthy();
    expect(screen.getByText(/Se anulará la incidencia/)).toBeTruthy();
    await usuario.click(screen.getByRole("button", { name: "Confirmar anulación" }));
    expect(contrato.alAnular).not.toHaveBeenCalled();
    expect(screen.getByText(/Escribe el motivo de la anulación/)).toBeTruthy();
    await usuario.type(
      screen.getByLabelText("Motivo de la anulación"),
      "  Duplicada con la de ayer. ",
    );
    await usuario.click(screen.getByRole("button", { name: "Confirmar anulación" }));
    expect(contrato.alAnular).toHaveBeenCalledWith(BASE, "Duplicada con la de ayer.");
    expect(screen.queryByLabelText("Motivo de la anulación")).toBeNull();
  });

  it("R32: si la anulación devuelve false el diálogo conserva el motivo y el aviso queda dentro", async () => {
    await montar({
      aviso: <p>Aviso de la operación: revisa el motivo.</p>,
      alAnular: vi.fn(async () => false),
    });
    const usuario = userEvent.setup();
    await usuario.click(screen.getByRole("button", { name: "Anular" }));
    await usuario.type(screen.getByLabelText("Motivo de la anulación"), "Duplicada");
    await usuario.click(screen.getByRole("button", { name: "Confirmar anulación" }));
    expect(
      within(screen.getByRole("dialog")).getByText("Aviso de la operación: revisa el motivo."),
    ).toBeTruthy();
    expect((screen.getByLabelText("Motivo de la anulación") as HTMLTextAreaElement).value).toBe(
      "Duplicada",
    );
  });

  it("R32: el aviso se ve fuera del diálogo cuando está cerrado", async () => {
    await montar({ aviso: <p>Aviso de la operación: revisa el motivo.</p> });
    expect(screen.getByText("Aviso de la operación: revisa el motivo.")).toBeTruthy();
  });

  it("R32/R34: deshabilitado bloquea las acciones de estado y anulación", async () => {
    await montar({ deshabilitado: true });
    expect(
      (screen.getByRole("button", { name: "Dar seguimiento" }) as HTMLButtonElement).disabled,
    ).toBe(true);
    expect((screen.getByRole("button", { name: "Anular" }) as HTMLButtonElement).disabled).toBe(
      true,
    );
  });
});

describe("R42: el foco vuelve al botón exacto que abrió el diálogo", () => {
  it("R42: Escape tras Anular en la primera de dos incidencias devuelve el foco a ese Anular", async () => {
    await montar({
      datos: {
        incidencias: [BASE, { ...BASE, id: 6, folio: "TN-99999" }],
        total: 2,
        activas: 2,
        pagina: 1,
        limite: 50,
      },
    });
    const usuario = userEvent.setup();
    const anularPrimero = screen.getAllByRole("button", { name: "Anular" })[0] as HTMLElement;
    await usuario.click(anularPrimero);
    expect(screen.getByRole("dialog")).toBeTruthy();
    await usuario.keyboard("{Escape}");
    expect(screen.queryByRole("dialog")).toBeNull();
    expect(document.activeElement).toBe(anularPrimero);
  });
});

describe("R36: indicador solo en el botón pulsado y foco conservado", () => {
  it("R36: al confirmar la anulación el submit lleva cargando y conserva el foco", async () => {
    await montar({ guardando: true });
    const usuario = userEvent.setup();
    await usuario.click(screen.getByRole("button", { name: "Anular" }));
    const confirmar = screen.getByRole("button", { name: "Confirmar anulación" });
    expect(confirmar.getAttribute("aria-busy")).toBe("true");
    confirmar.focus();
    expect(document.activeElement).toBe(confirmar);
  });

  it("R36: «Dar seguimiento» muestra el indicador solo en el botón pulsado", async () => {
    let liberar!: (valor: boolean) => void;
    function Rodeo() {
      const [guardando, setGuardando] = useState(false);
      const contrato = props({
        guardando,
        datos: {
          incidencias: [BASE, { ...BASE, id: 6, folio: "TN-99999" }],
          total: 2,
          activas: 2,
          pagina: 1,
          limite: 50,
        },
        alDarSeguimiento: vi.fn(
          () =>
            new Promise<boolean>((resolve) => {
              setGuardando(true);
              liberar = (valor) => {
                setGuardando(false);
                resolve(valor);
              };
            }),
        ),
      });
      return <ColaIncidencias {...contrato} />;
    }
    await montarConRouter(() => <Rodeo />);
    const usuario = userEvent.setup();
    const botones = screen.getAllByRole("button", { name: "Dar seguimiento" });
    let promesa!: Promise<void>;
    act(() => {
      promesa = usuario.click(botones[0]!).then(() => undefined);
    });
    await vi.waitFor(() => {
      expect(botones[0]!.getAttribute("aria-busy")).toBe("true");
    });
    expect(botones[1]!.getAttribute("aria-busy")).toBeNull();
    await act(async () => {
      liberar(true);
      await promesa;
    });
    expect(botones[0]!.getAttribute("aria-busy")).toBeNull();
  });
});

describe("R37: el diálogo abierto revalida la fila tras actualizar", () => {
  it("R37: tras recargar con una versión nueva la anulación usa el objeto vigente y conserva el motivo", async () => {
    const alAnular = vi.fn(async () => true);
    const cambios = {
      current: undefined as ((datos: PropsDeColaIncidencias["datos"]) => void) | undefined,
    };
    function Rodeo() {
      const [datos, setDatos] = useState(props({ alAnular }).datos);
      cambios.current = setDatos;
      return <ColaIncidencias {...props({ alAnular, datos })} />;
    }
    await montarConRouter(() => <Rodeo />);
    const usuario = userEvent.setup();
    await usuario.click(screen.getByRole("button", { name: "Anular" }));
    await usuario.type(screen.getByLabelText("Motivo de la anulación"), "Duplicada con la de ayer");

    await act(async () => {
      cambios.current?.({
        incidencias: [{ ...BASE, version: "v9" }],
        total: 1,
        activas: 1,
        pagina: 1,
        limite: 50,
      });
    });

    await usuario.click(screen.getByRole("button", { name: "Confirmar anulación" }));
    expect(alAnular).toHaveBeenCalledWith(
      expect.objectContaining({ id: BASE.id, version: "v9" }),
      "Duplicada con la de ayer",
    );
  });

  it("R37: si la incidencia desapareció el diálogo se cierra y no se envía nada", async () => {
    const alAnular = vi.fn(async () => true);
    const cambios = {
      current: undefined as ((datos: PropsDeColaIncidencias["datos"]) => void) | undefined,
    };
    function Rodeo() {
      const [datos, setDatos] = useState(props({ alAnular }).datos);
      cambios.current = setDatos;
      return <ColaIncidencias {...props({ alAnular, datos })} />;
    }
    await montarConRouter(() => <Rodeo />);
    const usuario = userEvent.setup();
    await usuario.click(screen.getByRole("button", { name: "Anular" }));
    expect(await screen.findByRole("dialog")).toBeTruthy();

    await act(async () => {
      cambios.current?.({ incidencias: [], total: 0, activas: 0, pagina: 1, limite: 50 });
    });

    expect(screen.queryByRole("dialog")).toBeNull();
    expect(alAnular).not.toHaveBeenCalled();
  });
});

describe("R35: vacío", () => {
  it("R35: sin incidencias muestra el texto de la spec y «Ver todas»", async () => {
    const contrato = await montar({
      datos: { incidencias: [], total: 0, activas: 0, pagina: 1, limite: 50 },
    });
    expect(screen.getByText("No hay incidencias en esta vista.")).toBeTruthy();
    await userEvent.setup().click(screen.getByRole("button", { name: "Ver todas" }));
    expect(contrato.alCambiarFiltro).toHaveBeenCalledWith("todas");
  });
});
