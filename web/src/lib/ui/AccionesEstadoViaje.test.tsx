// @vitest-environment happy-dom
// migracion-escritura-monitoreo, R13–R16, R30, R34–R42: acciones de estado de
// tramo, cambio de estado del viaje y reapertura con confirmación y advertencias.
import { cleanup, fireEvent, render, screen, waitFor, within } from "@testing-library/react";
import { afterEach, describe, expect, it, vi } from "vitest";

import type { components } from "../api/tipos";
import { AccionesEstadoViaje } from "./AccionesEstadoViaje";

type Viaje = components["schemas"]["Viaje"];
type Tramo = components["schemas"]["Tramo"];

afterEach(cleanup);

function crearTramo(parcial: Partial<Tramo> = {}): Tramo {
  return {
    id: 1001,
    viaje_id: 101,
    tramo_numero: 1,
    estado: "en_curso",
    con_retraso: false,
    origen: "Patio León",
    lugar_carga: "Planta Silao",
    destino: "Patio Querétaro",
    ruta: "Ruta Uno",
    operador_monitoreo: null,
    salida_patio_real: null,
    cita_carga_real: null,
    salida_carga_real: null,
    descarga_real: null,
    gps_timestamp: null,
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

function crearViaje(tramos: Tramo[], parcial: Partial<Viaje> = {}): Viaje {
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
    fecha_fin: null,
    total_tramos: tramos.length,
    tramos_completados: tramos.filter((t) => t.estado === "completado").length,
    created_at: "2026-12-16T07:00:00-06:00",
    updated_at: "2026-12-16T09:00:00-06:00",
    tramos,
    ...parcial,
  };
}

describe("R13–R16, R30, R34–R42: AccionesEstadoViaje", () => {
  it("R13 y R30: en tramo en_curso sin reales ofrece devolver a pendiente, completar (con advertencias de cierre) y cancelar; cancelar diálogo no envía", async () => {
    const tramo1 = crearTramo({ id: 1001, tramo_numero: 1, estado: "en_curso" });
    const viaje = crearViaje([tramo1]);
    const enviar = vi.fn(async () => true);

    render(
      <AccionesEstadoViaje
        viaje={viaje}
        tramo={tramo1}
        deshabilitado={false}
        guardando={false}
        enviar={enviar}
      />,
    );

    expect(screen.getByRole("button", { name: "Devolver a pendiente" })).toBeTruthy();
    fireEvent.click(screen.getByRole("button", { name: "Completar tramo" }));

    const dialogo = await screen.findByRole("dialog");
    expect(within(dialogo).getByText(/TN-48291/)).toBeTruthy();
    expect(within(dialogo).getByText(/Tramo 1/)).toBeTruthy();
    expect(within(dialogo).getByText(/Faltan horarios reales/)).toBeTruthy();
    expect(within(dialogo).getByText(/Falta validación GPS/)).toBeTruthy();
    expect(within(dialogo).getByText(/Falta asignar operador de monitoreo/)).toBeTruthy();
    expect(within(dialogo).getByText(/cerrará el viaje como completado/i)).toBeTruthy();

    fireEvent.click(within(dialogo).getByRole("button", { name: "Cancelar" }));
    expect(enviar).not.toHaveBeenCalled();

    fireEvent.click(screen.getByRole("button", { name: "Completar tramo" }));
    const dialogo2 = await screen.findByRole("dialog");
    fireEvent.click(within(dialogo2).getByRole("button", { name: "Confirmar" }));

    await waitFor(() => {
      expect(enviar).toHaveBeenCalledWith("estadoTramo", { estado: "completado" });
    });
  });

  it("R30: avisa de Vacío, GPS pendiente con sello y ausencia de incidencias sin impedir el cierre", async () => {
    const tramo = crearTramo({
      salida_patio_real: "2026-12-16T08:00:00-06:00",
      cita_carga_real: "2026-12-16T09:00:00-06:00",
      salida_carga_real: "2026-12-16T10:00:00-06:00",
      descarga_real: "2026-12-16T11:00:00-06:00",
      vacio_real: null,
      operador_monitoreo: "GEO-01",
      gps_timestamp: "2026-12-16T11:05:00-06:00",
      gps_estado: JSON.stringify(
        [
          "desactivar_puerta",
          "paro_motor",
          "boton_panico",
          "motor_puerta",
          "camara",
          "ubicacion_correcta",
        ].map((key) => ({ key, status: "pending", ok: false })),
      ),
    });
    const enviar = vi.fn(async () => true);
    render(
      <AccionesEstadoViaje
        viaje={crearViaje([tramo])}
        tramo={tramo}
        deshabilitado={false}
        guardando={false}
        enviar={enviar}
      />,
    );
    fireEvent.click(screen.getByRole("button", { name: "Completar tramo" }));
    const dialogo = within(await screen.findByRole("dialog"));
    expect(dialogo.getByText(/Faltan horarios reales.*Vacío\.$/)).toBeTruthy();
    expect(dialogo.queryByText(/Regreso a origen/)).toBeNull();
    expect(dialogo.getByText(/Falta validación GPS.*Cámaras.*Ubicación correcta/)).toBeTruthy();
    expect(dialogo.getByText(/Sin incidencias registradas/)).toBeTruthy();
    fireEvent.click(dialogo.getByRole("button", { name: "Confirmar" }));
    await waitFor(() =>
      expect(enviar).toHaveBeenCalledWith("estadoTramo", { estado: "completado" }),
    );
  });

  it.each([
    ['{"camara":"pending","ubicacion_correcta":"ok"}', true],
    ['["camaras"]', true],
    ['[{"key":"ubicacion","ok":true}]', true],
    ['[{"key":"camara","status":"ok","ok":true}]', true],
    ['{"camara":"na","extra":"ok"}', false],
    ['[{"key":"camara","status":"pending","ok":true}]', false],
    ["texto anterior", false],
  ] as const)(
    "R30: solo una validación GPS reconocida evita el aviso (%s)",
    async (gps_estado, validado) => {
      const tramo = crearTramo({
        gps_estado,
        incidencias: [
          {
            fecha: "2026-12-16T08:00:00-06:00",
            tipo: "Demora",
            estado: "resuelta",
            severidad: "baja",
          },
        ],
      });
      render(
        <AccionesEstadoViaje
          viaje={crearViaje([tramo])}
          tramo={tramo}
          deshabilitado={false}
          guardando={false}
          enviar={vi.fn()}
        />,
      );
      fireEvent.click(screen.getByRole("button", { name: "Completar tramo" }));
      const dialogo = within(await screen.findByRole("dialog"));
      expect(dialogo.queryByText(/Falta validación GPS/) === null).toBe(validado);
      expect(dialogo.queryByText(/Sin incidencias registradas/)).toBeNull();
    },
  );

  it("R30: el cierre del viaje muestra todos los faltantes de cada tramo abierto sin anunciar activaciones", async () => {
    const tramo = crearTramo();
    const viaje = crearViaje([
      tramo,
      crearTramo({ id: 1002, tramo_numero: 2, estado: "pendiente", requiere_regreso_origen: true }),
      crearTramo({ id: 1003, tramo_numero: 3, estado: "cancelado" }),
      crearTramo({ id: 1004, tramo_numero: 4, estado: "completado" }),
    ]);
    render(
      <AccionesEstadoViaje
        viaje={viaje}
        tramo={tramo}
        deshabilitado={false}
        guardando={false}
        enviar={vi.fn()}
      />,
    );
    fireEvent.click(screen.getByRole("button", { name: "Cambiar estado" }));
    const dialogo = within(await screen.findByRole("dialog"));
    for (const numero of [1, 2]) {
      for (const aviso of [
        "Vacío",
        "Falta validación GPS",
        "Falta asignar operador",
        "Sin incidencias registradas",
      ]) {
        expect(dialogo.getByText(new RegExp(`Tramo ${numero}.*${aviso}`))).toBeTruthy();
      }
    }
    expect(dialogo.getByText(/Tramo 2.*Regreso a origen/)).toBeTruthy();
    expect(dialogo.queryByText(/Tramo 1.*Regreso a origen|Tramo [34]|se activará/)).toBeNull();
  });

  it("R13: oculta «Devolver a pendiente» cuando el tramo ya tiene reales", () => {
    const tramoConReal = crearTramo({
      id: 1001,
      tramo_numero: 1,
      estado: "en_curso",
      salida_patio_real: "2026-12-16T08:05:00-06:00",
    });
    const viaje = crearViaje([tramoConReal]);

    render(
      <AccionesEstadoViaje
        viaje={viaje}
        tramo={tramoConReal}
        deshabilitado={false}
        guardando={false}
        enviar={vi.fn(async () => true)}
      />,
    );

    expect(screen.queryByRole("button", { name: "Devolver a pendiente" })).toBeNull();
  });

  it("R15: «Cambiar estado» solo permite estados válidos (no planificado con avance) y envía estadoViaje", async () => {
    const tramo1 = crearTramo({ id: 1001, tramo_numero: 1, estado: "completado" });
    const tramo2 = crearTramo({ id: 1002, tramo_numero: 2, estado: "en_curso" });
    const viaje = crearViaje([tramo1, tramo2], { estado: "en_curso" });
    const enviar = vi.fn(async () => true);

    render(
      <AccionesEstadoViaje
        viaje={viaje}
        tramo={tramo2}
        deshabilitado={false}
        guardando={false}
        enviar={enviar}
      />,
    );

    fireEvent.click(screen.getByRole("button", { name: "Cambiar estado" }));
    const dialogo = await screen.findByRole("dialog");
    const select = within(dialogo).getByLabelText(/Nuevo estado/i) as HTMLSelectElement;
    const opciones = [...select.options].map((o) => o.value);
    expect(opciones).not.toContain("planificado");
    expect(opciones).toContain("completado");
    expect(opciones).toContain("cancelado");

    fireEvent.change(select, { target: { value: "cancelado" } });
    fireEvent.click(within(dialogo).getByRole("button", { name: "Confirmar" }));

    await waitFor(() => {
      expect(enviar).toHaveBeenCalledWith("estadoViaje", { estado: "cancelado" });
    });
  });

  it("R16: «Reabrir viaje» valida motivo de 10 a 500 caracteres y selección de tramos, enviando reaperturas", async () => {
    const tramo1 = crearTramo({ id: 1001, tramo_numero: 1, estado: "completado" });
    const tramo2 = crearTramo({ id: 1002, tramo_numero: 2, estado: "completado" });
    const viaje = crearViaje([tramo1, tramo2], { estado: "completado" });
    const enviar = vi.fn(async () => true);

    render(
      <AccionesEstadoViaje
        viaje={viaje}
        tramo={tramo2}
        deshabilitado={false}
        guardando={false}
        enviar={enviar}
      />,
    );

    fireEvent.click(screen.getByRole("button", { name: "Reabrir viaje" }));
    const dialogo = await screen.findByRole("dialog");

    const campoMotivo = within(dialogo).getByLabelText(/Motivo de reapertura/i);
    fireEvent.change(campoMotivo, { target: { value: "Corto" } });
    fireEvent.click(within(dialogo).getByRole("button", { name: "Confirmar" }));
    expect(
      within(dialogo).getByText("El motivo debe tener entre 10 y 500 caracteres."),
    ).toBeTruthy();
    expect(enviar).not.toHaveBeenCalled();

    fireEvent.change(campoMotivo, {
      target: { value: "Se corrigió la hora real de descarga en planta." },
    });
    fireEvent.click(within(dialogo).getByRole("button", { name: "Confirmar" }));

    await waitFor(() => {
      expect(enviar).toHaveBeenCalledWith("reaperturas", {
        motivo: "Se corrigió la hora real de descarga en planta.",
        tramos: [1002],
      });
    });
  });

  it("R34 y R36: deshabilitado bloquea todas las acciones y enviar=false conserva el diálogo abierto", async () => {
    const tramo1 = crearTramo({ id: 1001, tramo_numero: 1, estado: "pendiente" });
    const viaje = crearViaje([tramo1], { estado: "planificado" });

    const { rerender } = render(
      <AccionesEstadoViaje
        viaje={viaje}
        tramo={tramo1}
        deshabilitado={true}
        guardando={false}
        enviar={vi.fn(async () => true)}
      />,
    );

    for (const boton of screen.getAllByRole("button")) {
      expect((boton as HTMLButtonElement).disabled).toBe(true);
    }

    const enviarFalla = vi.fn(async () => false);
    rerender(
      <AccionesEstadoViaje
        viaje={viaje}
        tramo={tramo1}
        deshabilitado={false}
        guardando={false}
        enviar={enviarFalla}
      />,
    );

    fireEvent.click(screen.getByRole("button", { name: "Iniciar tramo" }));
    const dialogo = await screen.findByRole("dialog");
    fireEvent.click(within(dialogo).getByRole("button", { name: "Confirmar" }));

    await waitFor(() => expect(enviarFalla).toHaveBeenCalledTimes(1));
    expect(screen.getByRole("dialog")).toBeTruthy();
  });

  it("R37: muestra el aviso opcional dentro del modal activo cuando el padre reporta fallo", async () => {
    const tramo1 = crearTramo({ id: 1001, tramo_numero: 1, estado: "en_curso" });
    const tramo2 = crearTramo({ id: 1002, tramo_numero: 2, estado: "pendiente" });
    const viaje = crearViaje([tramo1, tramo2], { estado: "en_curso" });

    render(
      <AccionesEstadoViaje
        viaje={viaje}
        tramo={tramo1}
        deshabilitado={false}
        guardando={false}
        aviso={<p role="alert">El viaje cambió. Revisa los datos antes de guardar.</p>}
        enviar={vi.fn(async () => false)}
      />,
    );

    expect(screen.queryByRole("alert")).toBeNull();

    fireEvent.click(screen.getByRole("button", { name: "Completar tramo" }));
    const dialogo = await screen.findByRole("dialog");
    expect(within(dialogo).getByText(/se activará el Tramo 2/i)).toBeTruthy();
    expect(within(dialogo).getByRole("alert").textContent).toBe(
      "El viaje cambió. Revisa los datos antes de guardar.",
    );
  });
});
