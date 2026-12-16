// @vitest-environment happy-dom
// migracion-escritura-monitoreo, R10–R12 y R30, R34–R42: CapturaSeguimiento
// (reales y operador de monitoreo, validación GPS de seis conceptos) como
// formulario de solo captura: envía solo los campos modificados, admite
// limpiar con nulo, valida fecha+hora juntas y respeta la fase apagada.
import { cleanup, render, screen } from "@testing-library/react";
import userEvent from "@testing-library/user-event";
import { afterEach, describe, expect, it, vi } from "vitest";

import type { components } from "../api/tipos";
import { CapturaSeguimiento } from "./CapturaSeguimiento";

type Tramo = components["schemas"]["Tramo"];

afterEach(cleanup);

function crearTramo(parcial: Partial<Tramo> = {}): Tramo {
  return {
    id: 1001,
    viaje_id: 101,
    tramo_numero: 2,
    estado: "en_curso",
    con_retraso: false,
    es_favorito: false,
    es_ruta_frecuente: false,
    requiere_regreso_origen: false,
    veces_usada: 0,
    incidencias: [],
    operador_monitoreo: "GEO-02",
    gps_estado: null,
    gps_timestamp: null,
    salida_patio: "2026-12-16T11:00:00-06:00",
    cita_carga: "2026-12-16T12:00:00-06:00",
    salida_carga: "2026-12-16T13:00:00-06:00",
    descarga_programada: "2026-12-16T18:00:00-06:00",
    salida_patio_real: "2026-12-16T11:05:00-06:00",
    created_at: "2026-12-16T06:00:00-06:00",
    updated_at: "2026-12-16T06:00:00-06:00",
    ...parcial,
  };
}

function montar(parcial: Partial<Tramo> = {}, deshabilitado = false) {
  const enviar = vi.fn();
  const resultado = render(
    <CapturaSeguimiento
      tramo={crearTramo(parcial)}
      folio="TN-48291"
      deshabilitado={deshabilitado}
      guardando={false}
      enviar={enviar}
    />,
  );
  return { enviar, ...resultado };
}

describe("R30: CapturaSeguimiento", () => {
  it("R30: muestra folio y tramo, y «Guardar seguimiento» y «Guardar GPS»", () => {
    montar();
    expect(screen.getByText(/TN-48291/)).toBeTruthy();
    expect(screen.getByText(/Tramo 2/)).toBeTruthy();
    expect(screen.getByRole("button", { name: "Guardar seguimiento" })).toBeTruthy();
    expect(screen.getByRole("button", { name: "Guardar GPS" })).toBeTruthy();
  });

  it("R10: guarda solo el campo modificado, como fecha y hora de Ciudad de México", async () => {
    const usuario = userEvent.setup();
    const { enviar } = montar();

    await usuario.type(screen.getByLabelText("Cita de carga · fecha"), "2026-12-16");
    await usuario.type(screen.getByLabelText("Cita de carga · hora"), "1212");
    await usuario.click(screen.getByRole("button", { name: "Guardar seguimiento" }));

    expect(enviar).toHaveBeenCalledTimes(1);
    expect(enviar).toHaveBeenCalledWith("seguimiento", {
      cita_carga_real: "2026-12-16T12:12:00-06:00",
    });
  });

  it("R37: actualizar tras conflicto conserva el borrador y recoge los cambios ajenos", async () => {
    const usuario = userEvent.setup();
    const { enviar, rerender } = montar();
    await usuario.type(screen.getByLabelText("Cita de carga · fecha"), "2026-12-16");
    await usuario.type(screen.getByLabelText("Cita de carga · hora"), "1212");
    await usuario.selectOptions(screen.getByLabelText("Cámaras"), "na");
    rerender(
      <CapturaSeguimiento
        tramo={crearTramo({
          salida_patio_real: "2026-12-16T11:15:00-06:00",
          gps_estado: JSON.stringify({ boton_panico: "ok" }),
          operador_monitoreo: "GEO-01",
        })}
        folio="TN-48291"
        deshabilitado={false}
        guardando={false}
        enviar={enviar}
      />,
    );
    expect(screen.getByLabelText("Salida de patio · hora")).toHaveProperty("value", "11:15");
    await usuario.click(screen.getByRole("button", { name: "Guardar seguimiento" }));
    expect(enviar).toHaveBeenCalledWith("seguimiento", {
      cita_carga_real: "2026-12-16T12:12:00-06:00",
    });
    await usuario.click(screen.getByRole("button", { name: "Guardar GPS" }));
    expect(enviar).toHaveBeenCalledWith("gps", {
      gps_estado: expect.objectContaining({ camara: "na", boton_panico: "ok" }),
    });
  });

  it("R10: limpiar un real que tenía valor lo envía en nulo", async () => {
    const usuario = userEvent.setup();
    const { enviar } = montar();

    await usuario.clear(screen.getByLabelText("Salida de patio · fecha"));
    await usuario.clear(screen.getByLabelText("Salida de patio · hora"));
    await usuario.click(screen.getByRole("button", { name: "Guardar seguimiento" }));

    expect(enviar).toHaveBeenCalledWith("seguimiento", { salida_patio_real: null });
  });

  it("R10: sin cambios no hay nada que guardar y los botones quedan deshabilitados", () => {
    montar();
    expect(screen.getByRole("button", { name: "Guardar seguimiento" })).toHaveProperty(
      "disabled",
      true,
    );
    expect(screen.getByRole("button", { name: "Guardar GPS" })).toHaveProperty("disabled", true);
  });

  it("R10: fecha sin hora (o al revés) no envía y muestra el error junto al campo", async () => {
    const usuario = userEvent.setup();
    const { enviar } = montar();

    await usuario.type(screen.getByLabelText("Descarga · fecha"), "2026-12-16");
    await usuario.click(screen.getByRole("button", { name: "Guardar seguimiento" }));

    expect(enviar).not.toHaveBeenCalled();
    expect(screen.getByText(/Completa la fecha y la hora/)).toBeTruthy();
  });

  it("R10: el operador de monitoreo viaja cuando cambia (GEO-01 a GEO-06)", async () => {
    const usuario = userEvent.setup();
    const { enviar } = montar();

    await usuario.selectOptions(screen.getByLabelText("Operador de monitoreo"), "GEO-03");
    await usuario.click(screen.getByRole("button", { name: "Guardar seguimiento" }));

    expect(enviar).toHaveBeenCalledWith("seguimiento", { operador_monitoreo: "GEO-03" });
  });

  it("R10: el regreso real solo aparece si el tramo requiere regreso", () => {
    const { rerender } = montar({ requiere_regreso_origen: true });
    expect(screen.getByLabelText("Regreso a origen · fecha")).toBeTruthy();
    rerender(
      <CapturaSeguimiento
        tramo={crearTramo({ requiere_regreso_origen: false })}
        folio="TN-48291"
        deshabilitado={false}
        guardando={false}
        enviar={vi.fn()}
      />,
    );
    expect(screen.queryByLabelText("Regreso a origen · fecha")).toBeNull();
  });

  it("R12 R41: conserva No aplica al editar otro concepto después de recargar la API", async () => {
    const usuario = userEvent.setup();
    const { enviar } = montar({
      gps_estado: JSON.stringify([{ key: "camara", status: "na", ok: false }]),
    });
    expect(screen.getByLabelText("Cámaras")).toHaveProperty("value", "na");
    await usuario.selectOptions(screen.getByLabelText("Botón de pánico"), "ok");
    await usuario.click(screen.getByRole("button", { name: "Guardar GPS" }));
    expect(enviar).toHaveBeenCalledWith("gps", {
      gps_estado: expect.objectContaining({ camara: "na", boton_panico: "ok" }),
    });
  });

  it("R12: guardar GPS envía gps_estado con las seis claves en orden estable", async () => {
    const usuario = userEvent.setup();
    const { enviar } = montar({
      gps_estado: JSON.stringify({ camara: "ok", paro_motor: "na" }),
    });

    // El estado inicial se reconoce (cámara ya validada; sin cambios, sin botón).
    expect(screen.getByLabelText("Cámaras")).toHaveProperty("value", "ok");
    expect(screen.getByRole("button", { name: "Guardar GPS" })).toHaveProperty("disabled", true);

    await usuario.selectOptions(screen.getByLabelText("Botón de pánico"), "ok");
    await usuario.click(screen.getByRole("button", { name: "Guardar GPS" }));

    expect(enviar).toHaveBeenCalledTimes(1);
    const [accion, cuerpo] = enviar.mock.calls[0] as [string, Record<string, unknown>];
    expect(accion).toBe("gps");
    expect(cuerpo.gps_estado).toEqual({
      desactivar_puerta: "pending",
      paro_motor: "na",
      boton_panico: "ok",
      motor_puerta: "pending",
      camara: "ok",
      ubicacion_correcta: "pending",
    });
  });

  it("R41: calcula la antigüedad desde la hora del servidor", () => {
    vi.useFakeTimers();
    try {
      vi.setSystemTime(new Date("2026-12-16T12:27:00-06:00"));
      montar({ gps_timestamp: "2026-12-16T11:45:00-06:00" });
      expect(screen.getByText(/Última validación.*11:45.*hace 42 min/)).toBeTruthy();
    } finally {
      vi.useRealTimers();
    }
  });

  it("R41: informa si la validación importada carece de hora", () => {
    montar({ gps_estado: JSON.stringify({ camara: "ok" }) });
    expect(screen.getByText("Validación GPS sin hora registrada.")).toBeTruthy();
    expect(screen.queryByText(/Sin validación GPS/)).toBeNull();
  });

  it("R12/R41: sin validación GPS previa se indica «Sin validación GPS»; con marca, la última", () => {
    const { rerender } = montar();
    expect(screen.getByText(/Sin validación GPS/)).toBeTruthy();

    rerender(
      <CapturaSeguimiento
        tramo={crearTramo({
          gps_estado: JSON.stringify({ camara: "ok" }),
          gps_timestamp: "2026-12-16T11:45:00-06:00",
          id: 2002,
        })}
        folio="TN-48291"
        deshabilitado={false}
        guardando={false}
        enviar={vi.fn()}
      />,
    );
    expect(screen.getByText(/Última validación/)).toBeTruthy();
    expect(screen.getByLabelText("Cámaras")).toHaveProperty("value", "ok");
  });

  it("R34: con la escritura apagada todo queda deshabilitado y el envío no ocurre", async () => {
    const usuario = userEvent.setup();
    const { enviar } = montar({}, true);

    expect(
      screen.getByText("Solo lectura. Los cambios se registran en la aplicación anterior."),
    ).toBeTruthy();
    expect(screen.getByLabelText("Cita de carga · fecha")).toHaveProperty("disabled", true);
    expect(screen.getByRole("button", { name: "Guardar seguimiento" })).toHaveProperty(
      "disabled",
      true,
    );
    await usuario.click(screen.getByRole("button", { name: "Guardar seguimiento" }));
    expect(enviar).not.toHaveBeenCalled();
  });

  it("R36: mientras guarda, el botón conserva el foco en espera y no reenvía", async () => {
    const usuario = userEvent.setup();
    const enviar = vi.fn();
    const { rerender } = render(
      <CapturaSeguimiento
        tramo={crearTramo()}
        folio="TN-48291"
        deshabilitado={false}
        guardando={false}
        enviar={enviar}
      />,
    );
    await usuario.type(screen.getByLabelText("Cita de carga · fecha"), "2026-12-16");
    await usuario.type(screen.getByLabelText("Cita de carga · hora"), "1212");
    const boton = screen.getByRole("button", { name: "Guardar seguimiento" });
    await usuario.click(boton);
    expect(enviar).toHaveBeenCalledTimes(1);

    rerender(
      <CapturaSeguimiento
        tramo={crearTramo()}
        folio="TN-48291"
        deshabilitado={false}
        guardando={true}
        enviar={enviar}
      />,
    );
    expect(boton.getAttribute("aria-busy")).toBe("true");
    await usuario.click(boton);
    expect(enviar).toHaveBeenCalledTimes(1);
  });
});
