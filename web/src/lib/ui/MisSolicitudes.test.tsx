// @vitest-environment happy-dom
// migracion-escritura-monitoreo, R25-R26 y R33: MisSolicitudes muestra la
// lista propia del cliente (sin ids internos) y, solo para el editor,
// permite elegir un despacho y proponer cambios con POST a
// /despachos/{id}/solicitudes-edicion a través de la operación común.
import { cleanup, render, screen, within } from "@testing-library/react";
import userEvent from "@testing-library/user-event";
import { afterEach, describe, expect, it, vi } from "vitest";

import { MisSolicitudes, type DespachoSolicitable, type SolicitudPropia } from "./MisSolicitudes";

afterEach(cleanup);

function crearSolicitud(parcial: Partial<SolicitudPropia> = {}): SolicitudPropia {
  return {
    id: 77,
    estado: "pendiente",
    folio: "TN-48291",
    tramo_numero: 1,
    cliente: "Transportes del Norte",
    unidad: "TN-101",
    motivo: "Ajuste de ruta por el cliente",
    campos_solicitados: { ruta: "León → Guadalajara" },
    valores_actuales: { ruta: "León → Querétaro" },
    valores_aplicados: null,
    comentario_admin: null,
    created_at: "2026-12-16T10:00:00-06:00",
    reviewed_at: null,
    applied_at: null,
    ...parcial,
  };
}

function crearDespacho(parcial: Partial<DespachoSolicitable> = {}): DespachoSolicitable {
  const base: DespachoSolicitable = {
    id: 501,
    cliente_id: 1,
    cliente_nombre: "Transportes del Norte",
    unidad_id: 11,
    economico: "TN-101",
    folio: "TN-48291",
    fecha_programada: "2026-12-17",
    tramo_numero: 1,
    ruta: "León → Querétaro",
    origen: "Patio León",
    lugar_carga: "Planta Silao",
    destino: "Patio Querétaro",
    instrucciones: "Llevar precintos",
    salida_patio_programada: "2026-12-17T08:00:00-06:00",
    cita_carga: "2026-12-17T09:00:00-06:00",
    salida_carga_programada: "2026-12-17T10:00:00-06:00",
    descarga_programada: "2026-12-17T18:00:00-06:00",
    lectores: [],
    version: '"v7"',
    puede_solicitar_edicion: true,
    motivo_no_disponible: null,
    campos_solicitables: ["ruta", "salida_patio_programada", "instrucciones"],
  };
  return { ...base, ...parcial };
}

function montar(
  opciones: {
    solicitudes?: SolicitudPropia[];
    esEditor?: boolean;
    despachos?: DespachoSolicitable[];
    errorDespachos?: boolean;
    aviso?: React.ReactNode;
    deshabilitado?: boolean;
    resultado?: boolean;
    guardando?: boolean;
    paginaDespachos?: number;
    totalDespachos?: number;
    limiteDespachos?: number;
  } = {},
) {
  const alProponer = vi.fn().mockResolvedValue(opciones.resultado ?? true);
  const alVolver = vi.fn();
  const alReintentarDespachos = vi.fn();
  const alPaginarDespachos = vi.fn();
  let actuales = { ...opciones };
  const elemento = () => (
    <MisSolicitudes
      solicitudes={actuales.solicitudes ?? [crearSolicitud()]}
      aviso={actuales.aviso ?? null}
      deshabilitado={actuales.deshabilitado ?? false}
      guardando={actuales.guardando ?? false}
      esEditor={actuales.esEditor ?? true}
      despachos={actuales.despachos ?? [crearDespacho()]}
      errorDespachos={actuales.errorDespachos ?? false}
      paginaDespachos={actuales.paginaDespachos ?? 1}
      totalDespachos={actuales.totalDespachos ?? 1}
      limiteDespachos={actuales.limiteDespachos ?? 50}
      alReintentarDespachos={alReintentarDespachos}
      alPaginarDespachos={alPaginarDespachos}
      alProponer={alProponer}
      alVolver={alVolver}
    />
  );
  const utilidad = render(elemento());
  const rerenderCon = (nuevas: typeof opciones) => {
    actuales = { ...actuales, ...nuevas };
    utilidad.rerender(elemento());
  };
  return {
    alProponer,
    alVolver,
    alReintentarDespachos,
    alPaginarDespachos,
    rerenderCon,
    ...utilidad,
  };
}

async function elegirDespachoYProponer(
  usuario: ReturnType<typeof userEvent.setup>,
  despachoId = "501",
) {
  await usuario.selectOptions(screen.getByLabelText("Despacho"), despachoId);
  await usuario.click(screen.getByRole("button", { name: "Proponer cambio" }));
}

describe("R26: lista propia del cliente", () => {
  it("R26: muestra folio, tramo, cliente, unidad, estado, motivo y el cambio pedido contra el actual", () => {
    montar();

    const region = screen.getByRole("region", { name: "Mis solicitudes" });
    expect(within(region).getByText(/TN-48291/)).toBeTruthy();
    expect(within(region).getByText(/Tramo 1/)).toBeTruthy();
    expect(within(region).getByText(/Transportes del Norte/)).toBeTruthy();
    expect(within(region).getByText(/TN-101/)).toBeTruthy();
    expect(within(region).getByText("Pendiente")).toBeTruthy();
    expect(within(region).getByText(/Ajuste de ruta por el cliente/)).toBeTruthy();
    expect(within(region).getByText(/León → Guadalajara/)).toBeTruthy();
    expect(within(region).getByText(/León → Querétaro/)).toBeTruthy();
  });

  it("R26/R33: no muestra ids internos ni campos de administración aunque vengan en la respuesta", () => {
    const solicitud = {
      ...crearSolicitud(),
      despacho_id: 987654,
      cliente_id: 987643,
      solicitado_por: "Oculto Admin",
      version: '"secreta"',
    } as SolicitudPropia;
    montar({ solicitudes: [solicitud] });

    expect(screen.queryByText(/987654/)).toBeNull();
    expect(screen.queryByText(/987643/)).toBeNull();
    expect(screen.queryByText(/Oculto Admin/)).toBeNull();
    expect(screen.queryByText(/secreta/)).toBeNull();
  });

  it("R26: la respuesta de monitoreo y las fechas se muestran en una solicitud atendida", () => {
    montar({
      solicitudes: [
        crearSolicitud({
          estado: "aplicada",
          comentario_admin: "Aplicado tal cual.",
          valores_aplicados: { ruta: "León → Guadalajara" },
          reviewed_at: "2026-12-16T12:00:00-06:00",
          applied_at: "2026-12-16T12:30:00-06:00",
        }),
      ],
    });

    expect(screen.getByText("Aplicada")).toBeTruthy();
    expect(screen.getByText(/Aplicado tal cual/)).toBeTruthy();
  });

  it("R33: sin solicitudes se muestra el vacío con «Volver»", async () => {
    const usuario = userEvent.setup();
    const { alVolver } = montar({ solicitudes: [] });

    expect(screen.getByText("No hay solicitudes en esta vista.")).toBeTruthy();
    await usuario.click(screen.getByRole("button", { name: "Volver" }));
    expect(alVolver).toHaveBeenCalledTimes(1);
  });
});

describe("R25: proponer un cambio (solo editor)", () => {
  it("R25: el lector no ve la sección de solicitar cambios", () => {
    montar({ esEditor: false });

    expect(screen.queryByLabelText("Despacho")).toBeNull();
    expect(screen.queryByRole("button", { name: "Proponer cambio" })).toBeNull();
  });

  it("R25: el editor elige su despacho y el formulario trae los campos solicitables con el valor actual", async () => {
    const usuario = userEvent.setup();
    montar();
    await elegirDespachoYProponer(usuario);

    const dialogo = await screen.findByRole("dialog");
    expect(within(dialogo).getByLabelText("Ruta")).toHaveProperty("value", "León → Querétaro");
    expect(within(dialogo).getByLabelText(/Salida de patio · fecha/)).toHaveProperty(
      "value",
      "2026-12-17",
    );
    expect(within(dialogo).getByLabelText(/Salida de patio · hora/)).toHaveProperty(
      "value",
      "08:00",
    );
    expect(within(dialogo).getByLabelText("Instrucciones")).toHaveProperty(
      "value",
      "Llevar precintos",
    );
    expect(within(dialogo).queryByLabelText("Origen")).toBeNull();
  });

  it("R25: al enviar solo viajan el motivo y los campos modificados", async () => {
    const usuario = userEvent.setup();
    const { alProponer } = montar();
    await elegirDespachoYProponer(usuario);

    const ruta = screen.getByLabelText("Ruta");
    await usuario.clear(ruta);
    await usuario.type(ruta, "León → Guadalajara");
    await usuario.type(screen.getByLabelText(/Motivo/), "Ajuste pedido por el cliente");
    await usuario.click(screen.getByRole("button", { name: "Enviar solicitud" }));

    expect(alProponer).toHaveBeenCalledTimes(1);
    expect(alProponer).toHaveBeenCalledWith(
      expect.objectContaining({ id: 501 }),
      "Ajuste pedido por el cliente",
      { ruta: "León → Guadalajara" },
    );
  });

  it("R25: un horario modificado viaja como fecha y hora CDMX con segundos", async () => {
    const usuario = userEvent.setup();
    const { alProponer } = montar();
    await elegirDespachoYProponer(usuario);

    const hora = screen.getByLabelText(/Salida de patio · hora/);
    await usuario.clear(hora);
    await usuario.type(hora, "0830");
    await usuario.type(screen.getByLabelText(/Motivo/), "Ajuste pedido por el cliente");
    await usuario.click(screen.getByRole("button", { name: "Enviar solicitud" }));

    expect(alProponer).toHaveBeenCalledWith(expect.anything(), expect.any(String), {
      salida_patio_programada: "2026-12-17T08:30:00-06:00",
    });
  });

  it("R25: motivo demasiado corto o sin cambios no envía y avisa en el formulario", async () => {
    const usuario = userEvent.setup();
    const { alProponer } = montar();
    await elegirDespachoYProponer(usuario);

    await usuario.type(screen.getByLabelText(/Motivo/), "mal");
    await usuario.click(screen.getByRole("button", { name: "Enviar solicitud" }));

    expect(alProponer).not.toHaveBeenCalled();
    expect(screen.getByText(/motivo de 5 a 500 caracteres/)).toBeTruthy();

    const motivo = screen.getByLabelText(/Motivo/);
    await usuario.clear(motivo);
    await usuario.type(motivo, "Ajuste pedido por el cliente");
    await usuario.click(screen.getByRole("button", { name: "Enviar solicitud" }));

    expect(alProponer).not.toHaveBeenCalled();
    expect(screen.getByText(/Modifica al menos un campo/)).toBeTruthy();
  });

  it("R25: un despacho que no admite solicitud muestra el motivo y no abre el formulario", async () => {
    const usuario = userEvent.setup();
    montar({
      despachos: [
        crearDespacho({
          puede_solicitar_edicion: false,
          motivo_no_disponible: "El día de captura aún no termina.",
        }),
      ],
    });

    await usuario.selectOptions(screen.getByLabelText("Despacho"), "501");

    expect(screen.getByText(/El día de captura aún no termina/)).toBeTruthy();
    expect(screen.getByRole("button", { name: "Proponer cambio" })).toHaveProperty(
      "disabled",
      true,
    );
  });

  it("R25/R38: al confirmarse el diálogo cierra y el aviso queda fuera; si falla, sigue abierto con el aviso dentro", async () => {
    const usuario = userEvent.setup();
    montar({ aviso: <p>Solicitud enviada. Quedó en Mis solicitudes.</p> });
    await elegirDespachoYProponer(usuario);
    const ruta = screen.getByLabelText("Ruta");
    await usuario.clear(ruta);
    await usuario.type(ruta, "León → Guadalajara");
    await usuario.type(screen.getByLabelText(/Motivo/), "Ajuste pedido por el cliente");

    await usuario.click(screen.getByRole("button", { name: "Enviar solicitud" }));

    expect(screen.queryByRole("dialog")).toBeNull();
    expect(screen.getByText("Solicitud enviada. Quedó en Mis solicitudes.")).toBeTruthy();
  });

  it("R25: si la operación falla el diálogo sigue abierto y el aviso se ve dentro", async () => {
    const usuario = userEvent.setup();
    montar({
      resultado: false,
      aviso: <p>El despacho ya tiene una solicitud por atender.</p>,
    });
    await elegirDespachoYProponer(usuario);
    const ruta = screen.getByLabelText("Ruta");
    await usuario.clear(ruta);
    await usuario.type(ruta, "León → Guadalajara");
    await usuario.type(screen.getByLabelText(/Motivo/), "Ajuste pedido por el cliente");

    await usuario.click(screen.getByRole("button", { name: "Enviar solicitud" }));

    const dialogo = await screen.findByRole("dialog");
    expect(
      within(dialogo).getByText("El despacho ya tiene una solicitud por atender."),
    ).toBeTruthy();
  });

  it("R36: al enviar, el botón conserva el foco en espera (aria-busy) y no reenvía", async () => {
    const usuario = userEvent.setup();
    const { alProponer, rerenderCon } = montar({ resultado: false });
    await elegirDespachoYProponer(usuario);
    const ruta = screen.getByLabelText("Ruta");
    await usuario.clear(ruta);
    await usuario.type(ruta, "León → Guadalajara");
    await usuario.type(screen.getByLabelText(/Motivo/), "Ajuste pedido por el cliente");

    const boton = screen.getByRole("button", { name: "Enviar solicitud" });
    boton.focus();
    await usuario.click(boton);
    expect(alProponer).toHaveBeenCalledTimes(1);
    expect(screen.getByRole("dialog")).toBeTruthy();

    rerenderCon({ guardando: true, deshabilitado: true });
    const enviando = screen.getByRole("button", { name: "Enviar solicitud" });
    expect(enviando.getAttribute("aria-busy")).toBe("true");
    expect(document.activeElement).toBe(enviando);
    await usuario.click(enviando);
    expect(alProponer).toHaveBeenCalledTimes(1);
  });

  it("R34: con la escritura apagada el botón de proponer queda deshabilitado", async () => {
    const usuario = userEvent.setup();
    montar({ deshabilitado: true });
    await usuario.selectOptions(screen.getByLabelText("Despacho"), "501");

    expect(screen.getByRole("button", { name: "Proponer cambio" })).toHaveProperty(
      "disabled",
      true,
    );
  });
});

describe("R7/R37: el borrador se conserva frente a cambios ajenos", () => {
  it("R37: tras actualizar por un cambio ajeno se preserva la intención y la versión nueva, sin reenviar lo no solicitado", async () => {
    const usuario = userEvent.setup();
    const { alProponer, rerenderCon } = montar({
      despachos: [
        crearDespacho({
          campos_solicitables: ["origen", "destino", "lugar_carga", "instrucciones"],
        }),
      ],
    });
    await elegirDespachoYProponer(usuario);

    const destino = screen.getByLabelText("Destino");
    await usuario.clear(destino);
    await usuario.type(destino, "Patio Guadalajara");

    // Otro usuario cambia el origen y la consulta trae la versión nueva.
    rerenderCon({
      despachos: [
        crearDespacho({
          version: '"v8"',
          origen: "Patio Central",
          campos_solicitables: ["origen", "destino", "lugar_carga", "instrucciones"],
        }),
      ],
    });

    // La intención se conserva y el campo no tocado adopta el valor nuevo.
    expect(screen.getByLabelText("Destino")).toHaveProperty("value", "Patio Guadalajara");
    expect(screen.getByLabelText("Origen")).toHaveProperty("value", "Patio Central");

    await usuario.type(screen.getByLabelText(/Motivo/), "Ajuste pedido por el cliente");
    await usuario.click(screen.getByRole("button", { name: "Enviar solicitud" }));

    expect(alProponer).toHaveBeenCalledTimes(1);
    expect(alProponer).toHaveBeenCalledWith(
      expect.objectContaining({ id: 501, version: '"v8"' }),
      "Ajuste pedido por el cliente",
      { destino: "Patio Guadalajara" },
    );
  });

  it("R25: vaciar lugar de carga e instrucciones envía null explícito", async () => {
    const usuario = userEvent.setup();
    const { alProponer } = montar({
      despachos: [crearDespacho({ campos_solicitables: ["lugar_carga", "instrucciones"] })],
    });
    await elegirDespachoYProponer(usuario);

    await usuario.clear(screen.getByLabelText("Lugar de carga"));
    await usuario.clear(screen.getByLabelText("Instrucciones"));
    await usuario.type(screen.getByLabelText(/Motivo/), "Ajuste pedido por el cliente");
    await usuario.click(screen.getByRole("button", { name: "Enviar solicitud" }));

    expect(alProponer).toHaveBeenCalledWith(expect.anything(), expect.any(String), {
      lugar_carga: null,
      instrucciones: null,
    });
  });

  it("R33: el historial no duplica el título de la página", () => {
    montar();

    expect(
      screen.getByRole("heading", { level: 2, name: "Historial de solicitudes" }),
    ).toBeTruthy();
    expect(screen.queryByRole("heading", { level: 2, name: "Mis solicitudes" })).toBeNull();
  });
});

describe("R25: despachos del editor", () => {
  it("R33: con más despachos que la página se ofrece paginarlos y se avisa de la página actual", async () => {
    const usuario = userEvent.setup();
    const { alPaginarDespachos } = montar({ totalDespachos: 120, limiteDespachos: 50 });

    const navegacion = screen.getByRole("navigation", { name: "Paginación de despachos" });
    expect(within(navegacion).getByText("Página 1 de 3")).toBeTruthy();
    expect(within(navegacion).getByRole("button", { name: "Anterior" })).toHaveProperty(
      "disabled",
      true,
    );
    await usuario.click(within(navegacion).getByRole("button", { name: "Siguiente" }));
    expect(alPaginarDespachos).toHaveBeenCalledWith(2);
  });

  it("R33: en la última página Anterior retrocede y Siguiente queda deshabilitado", async () => {
    const usuario = userEvent.setup();
    const { alPaginarDespachos } = montar({
      paginaDespachos: 3,
      totalDespachos: 120,
      limiteDespachos: 50,
    });

    const navegacion = screen.getByRole("navigation", { name: "Paginación de despachos" });
    expect(within(navegacion).getByText("Página 3 de 3")).toBeTruthy();
    expect(within(navegacion).getByRole("button", { name: "Siguiente" })).toHaveProperty(
      "disabled",
      true,
    );
    await usuario.click(within(navegacion).getByRole("button", { name: "Anterior" }));
    expect(alPaginarDespachos).toHaveBeenCalledWith(2);
  });

  it("R33: con una sola página de despachos no hay navegación de paginación", () => {
    montar({ totalDespachos: 50, limiteDespachos: 50 });

    expect(screen.queryByRole("navigation", { name: "Paginación de despachos" })).toBeNull();
  });

  it("R25: si fallan los despachos se ofrece reintentar sin perder la lista propia", async () => {
    const usuario = userEvent.setup();
    const { alReintentarDespachos } = montar({ errorDespachos: true, despachos: [] });

    expect(screen.getByText(/TN-48291/)).toBeTruthy();
    await usuario.click(screen.getByRole("button", { name: "Reintentar" }));
    expect(alReintentarDespachos).toHaveBeenCalledTimes(1);
  });
});
