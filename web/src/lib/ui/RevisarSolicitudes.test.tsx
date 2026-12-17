// @vitest-environment happy-dom
// migracion-escritura-monitoreo, R26-R28 y R33: RevisarSolicitudes (admin).
import { cleanup, render, screen, within } from "@testing-library/react";
import userEvent from "@testing-library/user-event";
import { afterEach, describe, expect, it, vi } from "vitest";

import {
  RevisarSolicitudes,
  type PropsDeRevisarSolicitudes,
  type SolicitudEdicion,
} from "./RevisarSolicitudes";

afterEach(cleanup);

const BASE: SolicitudEdicion = {
  id: 9,
  estado: "pendiente",
  folio: "TN-0102",
  tramo_numero: 1,
  cliente: "Transportes del Norte",
  unidad: "TN-102",
  motivo: "La planta movió la cita de carga",
  campos_solicitados: { cita_carga: "2026-12-16T07:30:00-06:00" },
  valores_actuales: { cita_carga: "2026-12-16T07:00:00-06:00" },
  valores_vigentes: { cita_carga: "2026-12-16T07:00:00-06:00" },
  valores_aplicados: null,
  comentario_admin: null,
  created_at: "2026-12-16T08:00:00-06:00",
  reviewed_at: null,
  applied_at: null,
  despacho_id: 12,
  cliente_id: 1,
  solicitado_por: "Ana Cliente",
  revisado_por: null,
  tiene_conflicto: false,
  version: "v4",
};

function props(parcial: Partial<PropsDeRevisarSolicitudes> = {}): PropsDeRevisarSolicitudes {
  return {
    datos: {
      solicitudes: [BASE],
      pagina: 1,
      limite: 50,
      total: 1,
      resumen: { por_atender: 2, atendidas: 5 },
    },
    grupo: "pendientes",
    estado: "",
    cliente: "",
    aviso: null,
    deshabilitado: false,
    guardando: false,
    alCambiarGrupo: vi.fn(),
    alCambiarEstado: vi.fn(),
    alCambiarCliente: vi.fn(),
    alPaginar: vi.fn(),
    alVolver: vi.fn(),
    alRevisar: vi.fn(async () => true),
    alAplicar: vi.fn(async () => true),
    ...parcial,
  };
}

function montar(parcial: Partial<PropsDeRevisarSolicitudes> = {}) {
  const contrato = props(parcial);
  render(<RevisarSolicitudes {...contrato} />);
  return contrato;
}

describe("R26 y R33: bandeja del administrador", () => {
  it("R26: compara solicitado, original y vigente por campo, con folio, tramo, cliente, unidad, motivo, solicitante y fecha", async () => {
    montar();
    expect(screen.getByText("TN-0102")).toBeTruthy();
    expect(screen.getByText(/Tramo 1/)).toBeTruthy();
    expect(screen.getByText(/Transportes del Norte/)).toBeTruthy();
    expect(screen.getByText(/TN-102/)).toBeTruthy();
    expect(screen.getByText("La planta movió la cita de carga")).toBeTruthy();
    expect(screen.getByText(/Ana Cliente/)).toBeTruthy();
    expect(screen.getByText(/Cita carga/)).toBeTruthy();
    // Solicitado (07:30), original y vigente (07:00).
    expect(screen.getAllByText(/07:30/).length).toBeGreaterThan(0);
    expect(screen.getAllByText(/07:00/).length).toBeGreaterThan(0);
    expect(screen.getByText(/Original/)).toBeTruthy();
    expect(screen.getByText(/Vigente/)).toBeTruthy();
    expect(screen.getByText(/Solicitado/)).toBeTruthy();
    expect(screen.getAllByText("Pendiente").length).toBeGreaterThan(0);
  });

  it("R26: muestra los contadores por atender y atendidas del resumen", () => {
    montar();
    expect(screen.getByText(/2 por atender/)).toBeTruthy();
    expect(screen.getByText(/5 atendidas/)).toBeTruthy();
  });

  it("R28: con conflicto un valor cambió y «Aplicar» no se ofrece habilitado", async () => {
    montar({
      datos: {
        solicitudes: [{ ...BASE, tiene_conflicto: true }],
        pagina: 1,
        limite: 50,
        total: 1,
      },
    });
    expect(screen.getByText(/cambió desde la solicitud/)).toBeTruthy();
    expect((screen.getByRole("button", { name: "Aplicar" }) as HTMLButtonElement).disabled).toBe(
      true,
    );
  });

  it("R33: cambiar el grupo y filtrar por cliente delega en el padre", async () => {
    const contrato = montar();
    const usuario = userEvent.setup();
    await usuario.click(screen.getByRole("button", { name: "Atendidas" }));
    expect(contrato.alCambiarGrupo).toHaveBeenCalledWith("atendidas");
    await usuario.type(screen.getByLabelText("Cliente"), "2");
    await usuario.click(screen.getByRole("button", { name: "Filtrar por cliente" }));
    expect(contrato.alCambiarCliente).toHaveBeenCalledWith("2");
  });
});

describe("R27 y R28: revisar, rechazar y aplicar", () => {
  it("R27: «Revisar» abre el diálogo, acepta comentario opcional y delega en_revision", async () => {
    const contrato = montar();
    const usuario = userEvent.setup();
    await usuario.click(screen.getByRole("button", { name: "Revisar" }));
    expect(await screen.findByRole("dialog")).toBeTruthy();
    await usuario.type(screen.getByLabelText("Comentario"), "Lo estoy revisando con el cliente.");
    await usuario.click(screen.getByRole("button", { name: "Confirmar revisión" }));
    expect(contrato.alRevisar).toHaveBeenCalledWith(
      BASE,
      "en_revision",
      "Lo estoy revisando con el cliente.",
    );
    expect(screen.queryByRole("dialog")).toBeNull();
  });

  it("R27: rechazar exige comentario y delega rechazada solo con él", async () => {
    const contrato = montar();
    const usuario = userEvent.setup();
    await usuario.click(screen.getByRole("button", { name: "Rechazar" }));
    await usuario.click(screen.getByRole("button", { name: "Confirmar rechazo" }));
    expect(contrato.alRevisar).not.toHaveBeenCalled();
    expect(screen.getByText(/motivo del rechazo antes de confirmar/)).toBeTruthy();
    await usuario.type(screen.getByLabelText("Comentario"), "El horario queda fuera de ventana.");
    await usuario.click(screen.getByRole("button", { name: "Confirmar rechazo" }));
    expect(contrato.alRevisar).toHaveBeenCalledWith(
      BASE,
      "rechazada",
      "El horario queda fuera de ventana.",
    );
  });

  it("R28: «Aplicar» confirma y delega con el comentario opcional", async () => {
    const contrato = montar();
    const usuario = userEvent.setup();
    await usuario.click(screen.getByRole("button", { name: "Aplicar" }));
    expect(screen.getByText(/aplicará los cambios solicitados/)).toBeTruthy();
    await usuario.type(screen.getByLabelText("Comentario"), "Aplicado tras validar con planta.");
    await usuario.click(screen.getByRole("button", { name: "Confirmar aplicación" }));
    expect(contrato.alAplicar).toHaveBeenCalledWith(BASE, "Aplicado tras validar con planta.");
  });

  it("R27/R28: una atendida ya no ofrece revisar, rechazar ni aplicar", async () => {
    montar({
      grupo: "atendidas",
      datos: {
        solicitudes: [{ ...BASE, estado: "aplicada" }],
        pagina: 1,
        limite: 50,
        total: 1,
      },
    });
    expect(screen.queryByRole("button", { name: "Revisar" })).toBeNull();
    expect(screen.queryByRole("button", { name: "Rechazar" })).toBeNull();
    expect(screen.queryByRole("button", { name: "Aplicar" })).toBeNull();
    expect(screen.getAllByText("Aplicada").length).toBeGreaterThan(0);
  });

  it("R33: si la operación devuelve false el diálogo conserva el comentario y el aviso queda dentro", async () => {
    montar({
      aviso: <p>Aviso de la operación: inténtalo de nuevo.</p>,
      alRevisar: vi.fn(async () => false),
    });
    const usuario = userEvent.setup();
    await usuario.click(screen.getByRole("button", { name: "Rechazar" }));
    await usuario.type(screen.getByLabelText("Comentario"), "Motivo que se conserva");
    await usuario.click(screen.getByRole("button", { name: "Confirmar rechazo" }));
    expect(
      within(screen.getByRole("dialog")).getByText("Aviso de la operación: inténtalo de nuevo."),
    ).toBeTruthy();
    expect((screen.getByLabelText("Comentario") as HTMLTextAreaElement).value).toBe(
      "Motivo que se conserva",
    );
  });

  it("R34: deshabilitado bloquea revisar, rechazar y aplicar", async () => {
    montar({ deshabilitado: true });
    for (const nombre of ["Revisar", "Rechazar", "Aplicar"]) {
      expect(
        (screen.getByRole("button", { name: nombre }) as HTMLButtonElement).disabled,
        nombre,
      ).toBe(true);
    }
    expect(screen.getAllByText("Pendiente").length).toBeGreaterThan(0);
  });

  it("R33: el aviso se ve fuera del diálogo cuando está cerrado", async () => {
    montar({ aviso: <p>Aviso de la operación.</p> });
    expect(screen.getByText("Aviso de la operación.")).toBeTruthy();
  });
});

describe("R26: filtro por estado compatible con el grupo", () => {
  it("R26: en pendientes ofrece Pendiente y En revisión y delega el estado elegido", async () => {
    const contrato = montar();
    const usuario = userEvent.setup();
    await usuario.click(screen.getByRole("button", { name: "En revisión" }));
    expect(contrato.alCambiarEstado).toHaveBeenCalledWith("en_revision");
    await usuario.click(screen.getByRole("button", { name: "Pendiente" }));
    expect(contrato.alCambiarEstado).toHaveBeenCalledWith("pendiente");
    // Sin opción de un estado atendido en el grupo pendientes.
    expect(screen.queryByRole("button", { name: "Aplicada" })).toBeNull();
  });

  it("R26: en atendidas ofrece Aplicada, Rechazada y Cancelada; «Todas» limpia el estado", async () => {
    const contrato = montar({
      grupo: "atendidas",
      estado: "aplicada",
      datos: { solicitudes: [BASE], pagina: 1, limite: 50, total: 1 },
    });
    const usuario = userEvent.setup();
    expect(screen.getByRole("button", { name: "Aplicada" })).toBeTruthy();
    expect(screen.queryByRole("button", { name: "Pendiente" })).toBeNull();
    await usuario.click(screen.getByRole("button", { name: "Todas" }));
    expect(contrato.alCambiarEstado).toHaveBeenCalledWith("");
  });
});

describe("R28: valor vigente no disponible", () => {
  it("R28: sin valores_vigentes se muestra el hecho y no se sustituye por el original", async () => {
    montar({
      datos: {
        solicitudes: [{ ...BASE, valores_vigentes: null }],
        pagina: 1,
        limite: 50,
        total: 1,
      },
    });
    expect(screen.getByText("Sin valor vigente")).toBeTruthy();
    // El original (07:00) aparece una sola vez: solo en su columna.
    expect(screen.getAllByText(/07:00/).length).toBe(1);
  });

  it("R28: si falta la clave del campo en vigentes también se señala la falta", async () => {
    montar({
      datos: {
        solicitudes: [{ ...BASE, valores_vigentes: {} }],
        pagina: 1,
        limite: 50,
        total: 1,
      },
    });
    expect(screen.getByText("Sin valor vigente")).toBeTruthy();
    expect(screen.getAllByText(/07:00/).length).toBe(1);
  });

  it("R28: un vigente presente en null se muestra como guion, no como falta", async () => {
    montar({
      datos: {
        solicitudes: [{ ...BASE, valores_vigentes: { cita_carga: null } }],
        pagina: 1,
        limite: 50,
        total: 1,
      },
    });
    expect(screen.queryByText("Sin valor vigente")).toBeNull();
    expect(screen.getAllByText(/07:00/).length).toBe(1);
  });
});

describe("R42: el foco vuelve al botón exacto que abrió el diálogo", () => {
  it("R42: Escape tras Rechazar en la primera de dos solicitudes devuelve el foco a ese Rechazar", async () => {
    montar({
      datos: {
        solicitudes: [BASE, { ...BASE, id: 10, folio: "TN-99999" }],
        pagina: 1,
        limite: 50,
        total: 2,
      },
    });
    const usuario = userEvent.setup();
    const rechazarPrimero = screen.getAllByRole("button", { name: "Rechazar" })[0] as HTMLElement;
    await usuario.click(rechazarPrimero);
    expect(await screen.findByRole("dialog")).toBeTruthy();
    await usuario.keyboard("{Escape}");
    expect(screen.queryByRole("dialog")).toBeNull();
    expect(document.activeElement).toBe(rechazarPrimero);
  });

  it("R42: Escape tras Aplicar en la primera devuelve el foco a ese Aplicar", async () => {
    montar({
      datos: {
        solicitudes: [BASE, { ...BASE, id: 10, folio: "TN-99999" }],
        pagina: 1,
        limite: 50,
        total: 2,
      },
    });
    const usuario = userEvent.setup();
    const aplicarPrimero = screen.getAllByRole("button", { name: "Aplicar" })[0] as HTMLElement;
    await usuario.click(aplicarPrimero);
    await usuario.keyboard("{Escape}");
    expect(document.activeElement).toBe(aplicarPrimero);
  });
});

describe("R36: indicador en el submit sin perder el foco", () => {
  it("R36: con guardando el botón de confirmar lleva cargando y se puede enfocar", async () => {
    montar({ guardando: true });
    const usuario = userEvent.setup();
    await usuario.click(screen.getByRole("button", { name: "Rechazar" }));
    const confirmar = screen.getByRole("button", { name: "Confirmar rechazo" });
    expect(confirmar.getAttribute("aria-busy")).toBe("true");
    confirmar.focus();
    expect(document.activeElement).toBe(confirmar);
  });
});

describe("R37: el diálogo abierto revalida la fila tras actualizar", () => {
  const abierta = (cambios: Partial<SolicitudEdicion>) => ({
    solicitudes: [{ ...BASE, ...cambios }],
    pagina: 1,
    limite: 50,
    total: 1,
  });

  it("R37: tras recargar con una versión nueva el envío usa el objeto vigente y conserva el comentario", async () => {
    const alRevisar = vi.fn(async () => true);
    const contrato = props({ alRevisar });
    const { rerender } = render(<RevisarSolicitudes {...contrato} />);
    const usuario = userEvent.setup();
    await usuario.click(screen.getByRole("button", { name: "Rechazar" }));
    await usuario.type(screen.getByLabelText("Comentario"), "Motivo que se conserva");

    rerender(
      <RevisarSolicitudes
        {...contrato}
        datos={abierta({ version: "v9", comentario_admin: null })}
      />,
    );

    await usuario.click(screen.getByRole("button", { name: "Confirmar rechazo" }));
    expect(alRevisar).toHaveBeenCalledTimes(1);
    expect(alRevisar).toHaveBeenCalledWith(
      expect.objectContaining({ id: BASE.id, version: "v9" }),
      "rechazada",
      "Motivo que se conserva",
    );
  });

  it("R37: si la solicitud ya fue atendida el diálogo se cierra y no se envía nada", async () => {
    const alAplicar = vi.fn(async () => true);
    const contrato = props({ alAplicar });
    const { rerender } = render(<RevisarSolicitudes {...contrato} />);
    const usuario = userEvent.setup();
    await usuario.click(screen.getByRole("button", { name: "Aplicar" }));
    expect(await screen.findByRole("dialog")).toBeTruthy();

    rerender(<RevisarSolicitudes {...contrato} datos={abierta({ estado: "aplicada" })} />);

    await vi.waitFor(() => {
      expect(screen.queryByRole("dialog")).toBeNull();
    });
    expect(alAplicar).not.toHaveBeenCalled();
  });

  it("R37: si la solicitud desapareció de la lista el diálogo se cierra y no se envía nada", async () => {
    const alAplicar = vi.fn(async () => true);
    const contrato = props({ alAplicar });
    const { rerender } = render(<RevisarSolicitudes {...contrato} />);
    const usuario = userEvent.setup();
    await usuario.click(screen.getByRole("button", { name: "Aplicar" }));
    expect(await screen.findByRole("dialog")).toBeTruthy();

    rerender(
      <RevisarSolicitudes
        {...contrato}
        datos={{ solicitudes: [], pagina: 1, limite: 50, total: 0 }}
      />,
    );

    await vi.waitFor(() => {
      expect(screen.queryByRole("dialog")).toBeNull();
    });
    expect(alAplicar).not.toHaveBeenCalled();
  });
});

describe("R35: vacío y paginación", () => {
  it("R35: sin solicitudes muestra el texto de la spec y «Volver»", async () => {
    const contrato = montar({
      datos: { solicitudes: [], pagina: 1, limite: 50, total: 0 },
    });
    expect(screen.getByText("No hay solicitudes en esta vista.")).toBeTruthy();
    await userEvent.setup().click(screen.getByRole("button", { name: "Volver" }));
    expect(contrato.alVolver).toHaveBeenCalledTimes(1);
  });

  it("R26: pagina con Anterior y Siguiente", async () => {
    const contrato = montar({
      datos: { solicitudes: [BASE], pagina: 2, limite: 1, total: 3 },
    });
    expect(screen.getByText("Página 2 de 3")).toBeTruthy();
    const usuario = userEvent.setup();
    await usuario.click(screen.getByRole("button", { name: "Siguiente" }));
    expect(contrato.alPaginar).toHaveBeenLastCalledWith(3);
    await usuario.click(screen.getByRole("button", { name: "Anterior" }));
    expect(contrato.alPaginar).toHaveBeenLastCalledWith(1);
  });
});
