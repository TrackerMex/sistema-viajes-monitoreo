// @vitest-environment happy-dom
// R17/R18 (motor-reglas): el flujo SSE invalida por tipo de evento según el
// plan web-sse §1, recarga al (re)conectar, cierra ante 401 una sola vez y
// cuando la sesión deja de ser monitoreo. Nunca invalida ["fase"].
import { QueryClient, QueryClientProvider } from "@tanstack/react-query";
import { act, cleanup, renderHook } from "@testing-library/react";
import type { ReactNode } from "react";
import { afterEach, describe, expect, it, vi } from "vitest";

import { clavesDeEvento, useEventos } from "./useEventos";

function flujo() {
  let controlador!: ReadableStreamDefaultController<Uint8Array>;
  const stream = new ReadableStream<Uint8Array>({
    start(c) {
      controlador = c;
    },
  });
  const codificador = new TextEncoder();
  return {
    stream,
    enviar(texto: string) {
      controlador.enqueue(codificador.encode(texto));
    },
    cerrar() {
      controlador.close();
    },
  };
}

interface Montaje {
  clavesInvalidadas: () => unknown[][];
  senales: AbortSignal[];
  alSinSesion: ReturnType<typeof vi.fn>;
  enviar: (texto: string) => Promise<void>;
  vigente: { valor: boolean };
}

async function montarFlujo(opciones: { estado401?: boolean } = {}): Promise<Montaje> {
  const f = flujo();
  const senales: AbortSignal[] = [];
  const fetchMock = vi.fn(async (_ruta: string, init?: RequestInit) => {
    if (init?.signal) senales.push(init.signal);
    if (opciones.estado401) {
      return { ok: false, status: 401, body: null } as Response;
    }
    return { ok: true, status: 200, body: f.stream } as Response;
  });
  vi.stubGlobal("fetch", fetchMock);
  const queryClient = new QueryClient({
    defaultOptions: { queries: { retry: false } },
  });
  const espia = vi.spyOn(queryClient, "invalidateQueries");
  const alSinSesion = vi.fn();
  const vigente = { valor: true };
  const Wrapper = ({ children }: { children: ReactNode }) => (
    <QueryClientProvider client={queryClient}>{children}</QueryClientProvider>
  );
  renderHook(
    () =>
      useEventos({
        obtenerToken: async () => "token-de-prueba",
        habilitado: true,
        idSesion: "ses-1",
        alSinSesion,
        vigente: () => vigente.valor,
      }),
    { wrapper: Wrapper },
  );
  await act(async () => {
    await vi.waitFor(() => expect(fetchMock).toHaveBeenCalled());
  });
  const clavesInvalidadas = () =>
    espia.mock.calls.map((llamada) => (llamada[0] as { queryKey: unknown[] }).queryKey);
  return {
    clavesInvalidadas,
    senales,
    alSinSesion,
    enviar: async (texto: string) => {
      await act(async () => {
        f.enviar(texto);
        await new Promise((resolve) => setTimeout(resolve, 0));
      });
    },
    vigente,
  };
}

afterEach(() => {
  cleanup();
  vi.unstubAllGlobals();
  vi.restoreAllMocks();
});

describe("R18: clavesDeEvento (web-sse-plan §1)", () => {
  const base = { alerta_id: null, accion_id: null, viaje_id: null, lote_id: null };

  it("R18: una alerta invalida viajes, kpis, bitácora, las del motor y el viaje; nunca fase ni notificaciones", () => {
    const claves = clavesDeEvento({ ...base, tipo: "alerta", viaje_id: 42 }, "ses-1");
    expect(claves).toContainEqual(["viajes"]);
    expect(claves).toContainEqual(["kpis"]);
    expect(claves).toContainEqual(["bitacora"]);
    expect(claves).toContainEqual(["alertas"]);
    expect(claves).toContainEqual(["acciones"]);
    expect(claves).toContainEqual(["alertas-resumen"]);
    expect(claves).toContainEqual(["viaje", 42]);
    expect(claves).toContainEqual(["viaje-mapa", 42]);
    expect(claves).not.toContainEqual(["viaje", 7]);
    expect(claves.some((c) => c[0] === "fase")).toBe(false);
    expect(claves.some((c) => c[0] === "notificaciones")).toBe(false);
  });

  it("R18: una acción invalida además incidencias-contador y mensajes; una planificación, solo las suyas", () => {
    const deAccion = clavesDeEvento({ ...base, tipo: "accion", accion_id: 9 }, "ses-1");
    expect(deAccion).toContainEqual(["incidencias", "contador", "ses-1"]);
    expect(deAccion).toContainEqual(["notificaciones", "mensajes", "ses-1"]);

    expect(clavesDeEvento({ ...base, tipo: "planificacion", lote_id: 5 }, "ses-1")).toEqual([
      ["notificaciones", "planificaciones", "ses-1"],
    ]);
    expect(clavesDeEvento({ ...base, tipo: "ping" }, "ses-1")).toEqual([]);
    expect(clavesDeEvento({ ...base, tipo: "desconocido" }, "ses-1")).toEqual([]);
  });
});

describe("R17/R18: useEventos", () => {
  it("R18: al conectar recarga y al llegar una alerta invalida sus claves", async () => {
    const montaje = await montarFlujo();
    // La recarga al conectar ya invalidó viajes sin esperar eventos.
    expect(montaje.clavesInvalidadas()).toContainEqual(["viajes"]);
    expect(montaje.clavesInvalidadas()).toContainEqual([
      "notificaciones",
      "planificaciones",
      "ses-1",
    ]);

    await montaje.enviar('event: alerta\ndata: {"tipo":"alerta","alerta_id":3,"viaje_id":42}\n\n');
    await vi.waitFor(() => {
      expect(montaje.clavesInvalidadas()).toContainEqual(["viaje", 42]);
    });
  });

  it("R17: un ping no invalida nada", async () => {
    const montaje = await montarFlujo();
    const antes = montaje.clavesInvalidadas().length;
    await montaje.enviar("event: ping\ndata: {}\n\n");
    await montaje.enviar(": ping\n\n");
    expect(montaje.clavesInvalidadas()).toHaveLength(antes);
  });

  it("R17: un 401 cierra la sesión una sola vez y no reintenta", async () => {
    const montaje = await montarFlujo({ estado401: true });
    await act(async () => {
      await new Promise((resolve) => setTimeout(resolve, 30));
    });
    expect(montaje.alSinSesion).toHaveBeenCalledTimes(1);
    expect(montaje.senales).toHaveLength(1);
  });

  it("R17: si la sesión deja de ser monitoreo, el flujo se cierra en el siguiente evento", async () => {
    const montaje = await montarFlujo();
    montaje.vigente.valor = false;
    await montaje.enviar("event: ping\ndata: {}\n\n");
    await vi.waitFor(() => {
      expect(montaje.senales[0]?.aborted).toBe(true);
    });
  });
});
