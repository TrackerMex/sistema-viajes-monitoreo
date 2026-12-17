// @vitest-environment happy-dom
// migracion-escritura-monitoreo, R18 y R31: RegistrarIncidencia abre el
// diálogo desde «Registrar incidencia», muestra folio, ruta y tramo, y al
// guardar hace POST al tramo con tipo, fecha y hora CDMX, severidad,
// dirección y notas; el aviso vive dentro del diálogo y sigue fuera al
// cerrarlo tras el éxito.
import { cleanup, render, screen, within } from "@testing-library/react";
import userEvent from "@testing-library/user-event";
import { afterEach, beforeEach, describe, expect, it, vi, type Mock } from "vitest";

import type { ClienteApi } from "../auth/api";
import type { components } from "../api/tipos";

vi.mock("../api/operacion", () => ({ useOperacion: vi.fn() }));

import { useOperacion } from "../api/operacion";
import { RegistrarIncidencia } from "./RegistrarIncidencia";

type Viaje = components["schemas"]["Viaje"];
type Tramo = components["schemas"]["Tramo"];

const usoMock = useOperacion as unknown as Mock<() => unknown>;

afterEach(cleanup);
beforeEach(() => {
  usoMock.mockReset();
});

const VERSION = '"v1"';

function crearViaje(): Viaje {
  return {
    id: 101,
    folio: "TN-48291",
    cliente_id: 1,
    cliente_nombre: "Transportes del Norte",
    economico: "TN-101",
    unidad_id: 11,
    estado: "en_curso",
    con_retraso: false,
    con_incidencias: false,
    es_multi_dia: false,
    fecha_inicio: "2026-12-16",
    total_tramos: 1,
    tramos_completados: 0,
    created_at: "2026-12-16T06:00:00-06:00",
    updated_at: "2026-12-16T06:00:00-06:00",
  };
}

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
    ruta: "León → Querétaro",
    origen: "Patio León",
    destino: "Patio Querétaro",
    created_at: "2026-12-16T06:00:00-06:00",
    updated_at: "2026-12-16T06:00:00-06:00",
    ...parcial,
  };
}

function montar(
  opciones: {
    resultado?: boolean;
    aviso?: React.ReactNode;
    deshabilitado?: boolean;
    guardando?: boolean;
  } = {},
) {
  const enviar = vi.fn().mockResolvedValue(opciones.resultado ?? true);
  usoMock.mockReturnValue({
    enviar,
    guardando: opciones.guardando ?? false,
    aviso: opciones.aviso ?? null,
    deshabilitado: opciones.deshabilitado ?? false,
  });
  const api = {} as ClienteApi;
  const utilidad = render(
    <RegistrarIncidencia api={api} viaje={crearViaje()} tramo={crearTramo()} version={VERSION} />,
  );
  return { enviar, ...utilidad };
}

async function abrirYCompletar(usuario: ReturnType<typeof userEvent.setup>) {
  await usuario.click(screen.getByRole("button", { name: "Registrar incidencia" }));
  await usuario.type(screen.getByLabelText(/Tipo de incidencia/), "Demora en carga");
  await usuario.type(screen.getByLabelText(/Fecha del hecho/), "2026-12-16");
  await usuario.type(screen.getByLabelText(/Hora del hecho/), "0952");
}

describe("R31: RegistrarIncidencia", () => {
  it("R31: el botón abre el diálogo con folio, ruta y tramo identificados", async () => {
    const usuario = userEvent.setup();
    montar();

    await usuario.click(screen.getByRole("button", { name: "Registrar incidencia" }));

    const dialogo = await screen.findByRole("dialog");
    expect(within(dialogo).getByText(/TN-48291/)).toBeTruthy();
    expect(within(dialogo).getByText(/León → Querétaro/)).toBeTruthy();
    expect(within(dialogo).getByText(/Tramo 2/)).toBeTruthy();
    expect(within(dialogo).getByLabelText(/Tipo de incidencia/)).toBeTruthy();
    expect(within(dialogo).getByLabelText(/Severidad/)).toBeTruthy();
  });

  it("R18: guarda con POST al tramo, fecha CDMX con segundos y severidad media por omisión", async () => {
    const usuario = userEvent.setup();
    const { enviar } = montar();
    await abrirYCompletar(usuario);

    await usuario.click(screen.getByRole("button", { name: "Guardar incidencia" }));

    expect(enviar).toHaveBeenCalledTimes(1);
    expect(enviar).toHaveBeenCalledWith(
      "POST",
      "/api/v2/viajes/101/tramos/1001/incidencias",
      VERSION,
      {
        tipo: "Demora en carga",
        fecha: "2026-12-16T09:52:00-06:00",
        severidad: "media",
      },
      expect.stringContaining("Incidencia registrada"),
    );
  });

  it("R18: dirección, notas y severidad elegida viajan cuando se capturan", async () => {
    const usuario = userEvent.setup();
    const { enviar } = montar();
    await usuario.click(screen.getByRole("button", { name: "Registrar incidencia" }));
    await usuario.type(screen.getByLabelText(/Tipo de incidencia/), "  Tráfico  ");
    await usuario.type(screen.getByLabelText(/Fecha del hecho/), "2026-12-16");
    await usuario.type(screen.getByLabelText(/Hora del hecho/), "1000");
    await usuario.selectOptions(screen.getByLabelText(/Severidad/), "alta");
    await usuario.type(screen.getByLabelText(/Dirección/), " Carretera 45 km 120 ");
    await usuario.type(screen.getByLabelText(/Notas/), "Se avisa al cliente.");

    await usuario.click(screen.getByRole("button", { name: "Guardar incidencia" }));

    expect(enviar).toHaveBeenCalledWith(
      "POST",
      "/api/v2/viajes/101/tramos/1001/incidencias",
      VERSION,
      {
        tipo: "Tráfico",
        fecha: "2026-12-16T10:00:00-06:00",
        severidad: "alta",
        direccion: "Carretera 45 km 120",
        notas: "Se avisa al cliente.",
      },
      expect.any(String),
    );
  });

  it("R18: sin tipo no envía y el error queda junto al campo", async () => {
    const usuario = userEvent.setup();
    const { enviar } = montar();
    await usuario.click(screen.getByRole("button", { name: "Registrar incidencia" }));
    await usuario.type(screen.getByLabelText(/Fecha del hecho/), "2026-12-16");
    await usuario.type(screen.getByLabelText(/Hora del hecho/), "0952");

    await usuario.click(screen.getByRole("button", { name: "Guardar incidencia" }));

    expect(enviar).not.toHaveBeenCalled();
    expect(screen.getByText(/Escribe el tipo de incidencia/)).toBeTruthy();
  });

  it("R18: fecha sin hora no envía y muestra el error junto al campo", async () => {
    const usuario = userEvent.setup();
    const { enviar } = montar();
    await usuario.click(screen.getByRole("button", { name: "Registrar incidencia" }));
    await usuario.type(screen.getByLabelText(/Tipo de incidencia/), "Demora");
    await usuario.type(screen.getByLabelText(/Fecha del hecho/), "2026-12-16");

    await usuario.click(screen.getByRole("button", { name: "Guardar incidencia" }));

    expect(enviar).not.toHaveBeenCalled();
    expect(screen.getByText(/Completa la fecha y la hora/)).toBeTruthy();
  });

  it("R31: al confirmarse el diálogo cierra y el aviso queda fuera de él", async () => {
    const usuario = userEvent.setup();
    montar({ aviso: <p>Incidencia registrada en la bitácora.</p> });
    await abrirYCompletar(usuario);

    await usuario.click(screen.getByRole("button", { name: "Guardar incidencia" }));

    expect(screen.queryByRole("dialog")).toBeNull();
    expect(screen.getByText("Incidencia registrada en la bitácora.")).toBeTruthy();
  });

  it("R31: si falla, el diálogo sigue abierto y el aviso se ve dentro", async () => {
    const usuario = userEvent.setup();
    montar({
      resultado: false,
      aviso: <p>El viaje cambió. Revisa los datos antes de guardar.</p>,
    });
    await abrirYCompletar(usuario);

    await usuario.click(screen.getByRole("button", { name: "Guardar incidencia" }));

    const dialogo = screen.getByRole("dialog");
    expect(
      within(dialogo).getByText("El viaje cambió. Revisa los datos antes de guardar."),
    ).toBeTruthy();
  });

  it("R31: cancelar cierra sin escribir", async () => {
    const usuario = userEvent.setup();
    const { enviar } = montar();
    await usuario.click(screen.getByRole("button", { name: "Registrar incidencia" }));
    await usuario.type(screen.getByLabelText(/Tipo de incidencia/), "Demora");

    await usuario.click(screen.getByRole("button", { name: "Cancelar" }));

    expect(screen.queryByRole("dialog")).toBeNull();
    expect(enviar).not.toHaveBeenCalled();
  });

  it("R34: con la escritura apagada el disparador queda deshabilitado", () => {
    montar({ deshabilitado: true });
    expect(screen.getByRole("button", { name: "Registrar incidencia" })).toHaveProperty(
      "disabled",
      true,
    );
    expect(screen.queryByRole("dialog")).toBeNull();
  });
});
