// @vitest-environment happy-dom
// migracion-escritura-monitoreo, R22, R30, R34, R36–R42: EnviarPapelera con
// validación de motivo (1..255), advertencias de envío a papelera, aviso dentro
// del modal y bloqueo por deshabilitado.
import { cleanup, fireEvent, render, screen, waitFor, within } from "@testing-library/react";
import { afterEach, describe, expect, it, vi } from "vitest";

import type { components } from "../api/tipos";
import type { ClienteApi } from "../auth/api";
import { EnviarPapelera } from "./EnviarPapelera";

const mockOperacion = {
  enviar: vi.fn(async () => true),
  guardando: false,
  aviso: null as React.ReactNode,
  deshabilitado: false,
};

vi.mock("../api/operacion", () => ({
  useOperacion: () => mockOperacion,
}));

afterEach(() => {
  cleanup();
  mockOperacion.enviar.mockReset();
  mockOperacion.enviar.mockResolvedValue(true);
  mockOperacion.guardando = false;
  mockOperacion.aviso = null;
  mockOperacion.deshabilitado = false;
});

type Viaje = components["schemas"]["Viaje"];
type Tramo = components["schemas"]["Tramo"];

const apiFalsa = {} as ClienteApi;

function crearTramo(parcial: Partial<Tramo> = {}): Tramo {
  return {
    id: 1001,
    viaje_id: 101,
    tramo_numero: 1,
    estado: "en_curso",
    con_retraso: false,
    origen: "Patio León",
    destino: "Patio Querétaro",
    es_favorito: false,
    es_ruta_frecuente: false,
    requiere_regreso_origen: false,
    incidencias: [],
    veces_usada: 1,
    created_at: "2026-12-16T07:00:00-06:00",
    updated_at: "2026-12-16T09:00:00-06:00",
    ...parcial,
  };
}

function crearViaje(tramos: Tramo[]): Viaje {
  return {
    id: 101,
    folio: "TN-48291",
    cliente_id: 1,
    cliente_nombre: "Transportes del Norte",
    unidad_id: 11,
    economico: "TN-101",
    operador: "Juan Pérez",
    estado: "en_curso",
    con_retraso: false,
    con_incidencias: false,
    es_multi_dia: false,
    fecha_inicio: "2026-12-16",
    total_tramos: tramos.length,
    tramos_completados: 0,
    created_at: "2026-12-16T07:00:00-06:00",
    updated_at: "2026-12-16T09:00:00-06:00",
    tramos,
  };
}

describe("R22, R30: EnviarPapelera", () => {
  it("valida motivo de 1 a 255 caracteres y envía el tramo a la papelera con POST", async () => {
    const tramo1 = crearTramo({ id: 1001, tramo_numero: 1 });
    const viaje = crearViaje([tramo1]);
    const alEliminar = vi.fn();

    render(
      <EnviarPapelera
        api={apiFalsa}
        viaje={viaje}
        tramo={tramo1}
        version="v1"
        alEliminar={alEliminar}
      />,
    );

    fireEvent.click(screen.getByRole("button", { name: "Enviar tramo a la papelera" }));
    const dialogo = await screen.findByRole("dialog");
    expect(within(dialogo).getByText(/TN-48291/)).toBeTruthy();
    expect(within(dialogo).getByText(/Tramo 1/)).toBeTruthy();
    expect(within(dialogo).getByText(/último tramo activo/i)).toBeTruthy();

    fireEvent.click(within(dialogo).getByRole("button", { name: "Confirmar" }));
    expect(
      within(dialogo).getByText(/El motivo debe tener entre 1 y 255 caracteres/i),
    ).toBeTruthy();
    expect(mockOperacion.enviar).not.toHaveBeenCalled();

    const campo = within(dialogo).getByLabelText(/Motivo/i);
    fireEvent.change(campo, { target: { value: "Registro duplicado por error de captura" } });
    fireEvent.click(within(dialogo).getByRole("button", { name: "Confirmar" }));

    await waitFor(() => {
      expect(mockOperacion.enviar).toHaveBeenCalledWith(
        "POST",
        "/api/v2/viajes/101/tramos/1001/papelera",
        "v1",
        { motivo: "Registro duplicado por error de captura" },
        "Tramo enviado a la papelera.",
      );
    });
    expect(alEliminar).toHaveBeenCalledTimes(1);
  });

  it("envía el viaje completo y muestra el aviso dentro del diálogo cuando falla", async () => {
    const tramo1 = crearTramo({ id: 1001, tramo_numero: 1 });
    const viaje = crearViaje([tramo1]);
    mockOperacion.enviar.mockResolvedValue(false);
    mockOperacion.aviso = <p role="alert">El viaje cambió antes de eliminar.</p>;

    render(
      <EnviarPapelera
        api={apiFalsa}
        viaje={viaje}
        tramo={tramo1}
        version="v2"
        alEliminar={vi.fn()}
      />,
    );

    // Con el diálogo cerrado no se muestra el aviso fuera.
    expect(screen.queryByRole("alert")).toBeNull();

    fireEvent.click(screen.getByRole("button", { name: "Enviar viaje a la papelera" }));
    const dialogo = await screen.findByRole("dialog");
    expect(within(dialogo).getByRole("alert").textContent).toBe(
      "El viaje cambió antes de eliminar.",
    );

    fireEvent.change(within(dialogo).getByLabelText(/Motivo/i), {
      target: { value: "Viaje cancelado por el cliente" },
    });
    fireEvent.click(within(dialogo).getByRole("button", { name: "Confirmar" }));

    await waitFor(() => {
      expect(mockOperacion.enviar).toHaveBeenCalledWith(
        "POST",
        "/api/v2/viajes/101/papelera",
        "v2",
        { motivo: "Viaje cancelado por el cliente" },
        "Viaje enviado a la papelera.",
      );
    });
    // Si enviar devuelve false, el diálogo sigue abierto.
    expect(screen.getByRole("dialog")).toBeTruthy();
  });
});
