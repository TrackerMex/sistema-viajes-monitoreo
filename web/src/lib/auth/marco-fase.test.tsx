// @vitest-environment happy-dom
// migracion-convivencia-lectura, R22–R24: MarcoDeUsuario conecta useFase() con
// MarcoApp.aviso y oculta la línea cuando escritura_nativa es true.
import { act, fireEvent, screen, waitFor } from "@testing-library/react";
import { describe, expect, it, vi } from "vitest";

import type { RespuestaFase } from "../api/fase";
import { falso } from "./prueba/clerk-falso";
import {
  YO,
  error,
  fetchFalso,
  montar,
  respuestas,
  rutasPedidas,
  usarEntornoDePrueba,
  yo,
} from "./prueba/entorno";

vi.mock("@clerk/react", async () => (await import("./prueba/clerk-falso")).moduloFalso);

usarEntornoDePrueba();

const FASE = "/api/v2/fase";

describe("R22–R24: MarcoDeUsuario y la línea de fase", () => {
  it("R22: con escritura_nativa=false muestra la línea arriba del encabezado", async () => {
    const haceTresMin = new Date(Date.now() - 3 * 60_000).toISOString();
    respuestas.set(YO, yo("admin"));
    respuestas.set(FASE, {
      estado: 200,
      cuerpo: {
        escritura_nativa: false,
        solo_lectura: true,
        ultimo_refresco: haceTresMin,
        atrasado: false,
      } satisfies RespuestaFase,
    });

    montar("/inicio");

    expect(await screen.findByRole("heading", { level: 1 })).toBeTruthy();
    expect(await screen.findByText(/Solo lectura\. Datos .* \(hace 3 min\)\./)).toBeTruthy();
  });

  it("R22: con escritura_nativa=true no muestra la línea ni la hora del último refresco", async () => {
    respuestas.set(YO, yo("cliente_editor"));
    respuestas.set(FASE, {
      estado: 200,
      cuerpo: {
        escritura_nativa: true,
        solo_lectura: false,
        ultimo_refresco: "2026-12-16T10:42:00-06:00",
        atrasado: false,
      } satisfies RespuestaFase,
    });

    montar("/mis-viajes");

    expect(await screen.findByRole("heading", { name: "Mis viajes" })).toBeTruthy();
    expect(screen.queryByText(/Solo lectura/)).toBeNull();
    expect(screen.queryByText(/10:42/)).toBeNull();
  });

  it("R12/M10: el marco del cliente pide la campana de mensajes con su sesión", async () => {
    respuestas.set(YO, yo("cliente_editor"));
    respuestas.set(FASE, {
      estado: 200,
      cuerpo: {
        escritura_nativa: true,
        solo_lectura: false,
        ultimo_refresco: "2026-12-16T10:42:00-06:00",
        atrasado: false,
      } satisfies RespuestaFase,
    });
    respuestas.set("/api/v2/notificaciones/mensajes", {
      estado: 200,
      cuerpo: { conversaciones: [], no_leidos: 0, solo_lectura: false },
    });

    montar("/mis-viajes");

    expect(await screen.findByRole("heading", { name: "Mis viajes" })).toBeTruthy();
    await waitFor(() => expect(rutasPedidas()).toContain("/api/v2/notificaciones/mensajes"));
  });
});

const DETALLE = "/api/v2/viajes/7";
const GUARDAR = DETALLE + "/tramos/2/seguimiento";
const fase = (escritura_nativa: boolean) =>
  ({
    escritura_nativa,
    solo_lectura: !escritura_nativa,
    ultimo_refresco: null,
    atrasado: false,
  }) satisfies RespuestaFase;

async function abrirBorrador() {
  respuestas.set(YO, yo("monitorista"));
  respuestas.set(FASE, { estado: 200, cuerpo: fase(true) });
  const fecha = "2026-12-16T17:00:00Z";
  respuestas.set(DETALLE, {
    estado: 200,
    cuerpo: {
      viaje: {
        id: 7,
        folio: "V-7",
        version: "a".repeat(64),
        cliente_id: 3,
        cliente_nombre: "Transportes",
        unidad_id: 4,
        economico: "T-21",
        estado: "en_curso",
        fecha_inicio: "2026-12-16",
        es_multi_dia: false,
        total_tramos: 1,
        tramos_completados: 0,
        con_incidencias: false,
        con_retraso: false,
        created_at: fecha,
        updated_at: fecha,
        tramos: [
          {
            id: 2,
            viaje_id: 7,
            tramo_numero: 1,
            estado: "en_curso",
            origen: "León",
            destino: "Puebla",
            operador_monitoreo: "GEO-04",
            requiere_regreso_origen: false,
            es_favorito: false,
            es_ruta_frecuente: false,
            veces_usada: 0,
            incidencias: [],
            con_retraso: false,
            created_at: fecha,
            updated_at: fecha,
          },
        ],
      },
    },
  });
  montar("/viajes/7");
  const campo = await screen.findByLabelText("Operador de monitoreo");
  await waitFor(() => expect(campo).toHaveProperty("disabled", false));
  fireEvent.change(campo, { target: { value: "GEO-05" } });
  return screen.getByRole("button", { name: "Guardar seguimiento" });
}

it("R34: un 503 bloquea antes del GET de fase y conserva el borrador solo para esa sesión", async () => {
  const guardar = await abrirBorrador();
  let confirmar!: (r: Response) => void;
  const pendiente = new Promise<Response>((resolver) => {
    confirmar = resolver;
  });
  const original = fetchFalso.getMockImplementation()!;
  respuestas.set(GUARDAR, error(503, "solo_lectura"));
  fetchFalso.mockImplementationOnce(original).mockImplementationOnce(() => pendiente);
  fireEvent.click(guardar);
  await waitFor(() => expect(rutasPedidas().slice(-2)).toEqual([GUARDAR, FASE]));
  await waitFor(() => expect(guardar).toHaveProperty("disabled", true));
  fireEvent.click(guardar);
  expect(rutasPedidas().filter((r) => r === GUARDAR)).toHaveLength(1);
  expect(screen.getByLabelText("Operador de monitoreo")).toHaveProperty("value", "GEO-05");
  await act(async () => confirmar(Response.json(fase(false))));
  await waitFor(() => expect(rutasPedidas().filter((r) => r === DETALLE)).toHaveLength(2));
  expect(await screen.findByLabelText("Operador de monitoreo")).toHaveProperty("value", "GEO-05");
  expect(screen.getByRole("button", { name: "Guardar seguimiento" })).toHaveProperty(
    "disabled",
    true,
  );
  act(() => falso.poner({ sessionId: "otra-cuenta" }));
  await waitFor(() =>
    expect(screen.getByLabelText("Operador de monitoreo")).toHaveProperty("value", "GEO-04"),
  );
});

it("R34: un 503 tardío de la sesión anterior no bloquea ni revalida la nueva", async () => {
  const guardar = await abrirBorrador();
  let contestar!: (r: Response) => void;
  fetchFalso.mockImplementationOnce(
    () =>
      new Promise<Response>((resolver) => {
        contestar = resolver;
      }),
  );
  fireEvent.click(guardar);
  await waitFor(() => expect(rutasPedidas()).toContain(GUARDAR));
  act(() => falso.poner({ sessionId: "otra-cuenta" }));
  await waitFor(() =>
    expect(screen.getByLabelText("Operador de monitoreo")).toHaveProperty("value", "GEO-04"),
  );
  fireEvent.change(screen.getByLabelText("Operador de monitoreo"), { target: { value: "GEO-06" } });
  const boton = screen.getByRole("button", { name: "Guardar seguimiento" });
  await waitFor(() => expect(boton).toHaveProperty("disabled", false));
  respuestas.set(FASE, "pendiente");
  const rutas = rutasPedidas();
  await act(async () =>
    contestar(Response.json({ error: { code: "solo_lectura" } }, { status: 503 })),
  );
  expect(rutasPedidas()).toEqual(rutas);
  expect(boton).toHaveProperty("disabled", false);
});
