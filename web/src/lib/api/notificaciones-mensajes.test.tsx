// @vitest-environment happy-dom
// R12: gancho de la campana de mensajes: sondeo cada 30 s en primer plano,
// marcas con su error visible derivado de un solo estado (B7/B9) y
// cancelQueries también en onError (N16), clave con la sesión.
import { QueryClient, QueryClientProvider } from "@tanstack/react-query";
import { act, cleanup, renderHook } from "@testing-library/react";
import type { ReactNode } from "react";
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";

import type { ClienteApi } from "../auth/api";
import {
  claveMensajes,
  INTERVALO_SONDEO_MENSAJES_MS,
  type ConversacionMensaje,
  type RespuestaMensajes,
  useNotificacionesMensajes,
} from "./notificaciones-mensajes";

function conversacion(parcial: Partial<ConversacionMensaje> = {}): ConversacionMensaje {
  return {
    viaje_id: 101,
    folio: "TN-48340",
    cliente: "Transportes del Norte",
    ultimo_mensaje: {
      id: 10,
      autor_nombre: "Ana Ruiz",
      origen: "monitoreo",
      cuerpo: "Salimos a las ocho.",
      created_at: "2026-12-16T10:00:00-06:00",
    },
    no_leidos: 2,
    ...parcial,
  };
}

function respuesta(conversaciones: ConversacionMensaje[], solo_lectura = false): RespuestaMensajes {
  return {
    conversaciones,
    no_leidos: conversaciones.reduce((acc, c) => acc + c.no_leidos, 0),
    solo_lectura,
  };
}

function crearApiFalsa(handler: (ruta: string, init?: RequestInit) => Promise<unknown>) {
  const llamada = vi.fn((ruta: string, init?: RequestInit) => handler(ruta, init));
  return Object.assign(llamada, {
    GET: vi.fn(async (ruta: string, opts?: { signal?: AbortSignal }) => ({
      data: await llamada(ruta, opts?.signal ? { signal: opts.signal } : undefined),
    })),
    POST: vi.fn(async (ruta: string, opts?: { body?: unknown }) => ({
      data: await llamada(ruta, {
        method: "POST",
        ...(opts?.body !== undefined ? { body: JSON.stringify(opts.body) } : {}),
      }),
    })),
  }) as unknown as ClienteApi & ReturnType<typeof vi.fn>;
}

function crearEnvoltorio() {
  const queryClient = new QueryClient({
    defaultOptions: { queries: { retry: false }, mutations: { retry: false } },
  });
  const Wrapper = ({ children }: { children: ReactNode }) => (
    <QueryClientProvider client={queryClient}>{children}</QueryClientProvider>
  );
  return { queryClient, Wrapper };
}

async function avanzarYVaciar(ms: number) {
  await act(async () => {
    await vi.advanceTimersByTimeAsync(ms);
  });
}

describe("R12: useNotificacionesMensajes (sondeo, marcas y error visible)", () => {
  let visibilidad: DocumentVisibilityState = "visible";

  beforeEach(() => {
    vi.useFakeTimers();
    visibilidad = "visible";
    Object.defineProperty(document, "visibilityState", {
      configurable: true,
      get: () => visibilidad,
    });
  });

  afterEach(() => {
    cleanup();
    vi.useRealTimers();
    vi.restoreAllMocks();
  });

  it("R12: la primera carga expone conversaciones y no leídos, y la clave lleva la sesión", async () => {
    const api = crearApiFalsa(async () => respuesta([conversacion()]));
    const { Wrapper, queryClient } = crearEnvoltorio();
    const { result } = renderHook(
      () => useNotificacionesMensajes({ api, idSesion: "ses-1", habilitado: true }),
      { wrapper: Wrapper },
    );
    await avanzarYVaciar(0);
    expect(claveMensajes("ses-1")).not.toEqual(claveMensajes("ses-2"));
    expect(result.current.noLeidos).toBe(2);
    expect(result.current.conversaciones[0]?.folio).toBe("TN-48340");
    expect(result.current.error).toBe(false);
    expect((queryClient.getQueryData(claveMensajes("ses-1")) as RespuestaMensajes).no_leidos).toBe(
      2,
    );
    expect(queryClient.getQueryData(claveMensajes("ses-2"))).toBeUndefined();
  });

  it("R12: sondea cada 30 s en primer plano y no en segundo plano; al volver dispara el GET", async () => {
    expect(INTERVALO_SONDEO_MENSAJES_MS).toBe(30_000);
    let gets = 0;
    const api = crearApiFalsa(async (ruta) => {
      if (ruta.includes("/mensajes")) gets += 1;
      return respuesta([conversacion()]);
    });
    const { Wrapper } = crearEnvoltorio();
    renderHook(() => useNotificacionesMensajes({ api, idSesion: "ses-1", habilitado: true }), {
      wrapper: Wrapper,
    });
    await avanzarYVaciar(0);
    expect(gets).toBe(1);

    await avanzarYVaciar(30_000);
    expect(gets).toBe(2);

    // En segundo plano el sondeo no dispara…
    visibilidad = "hidden";
    await avanzarYVaciar(60_000);
    expect(gets).toBe(2);

    // …y al volver al frente, el GET sale de verdad (focus + visibilidad).
    visibilidad = "visible";
    await act(async () => {
      document.dispatchEvent(new Event("visibilitychange"));
      window.dispatchEvent(new Event("focus"));
    });
    await avanzarYVaciar(0);
    expect(gets).toBeGreaterThanOrEqual(3);
  });

  it("R12/R8: marcar una conversación manda {viaje_id, hasta} y la respuesta reemplaza la caché", async () => {
    const cuerpos: unknown[] = [];
    const api = crearApiFalsa(async (ruta, init) => {
      if (init?.method === "POST") {
        cuerpos.push(ruta);
        expect(JSON.parse(String((init as RequestInit).body))).toEqual({
          viaje_id: 101,
          hasta: 10,
        });
        return respuesta([conversacion({ no_leidos: 0 })]);
      }
      return respuesta([conversacion()]);
    });
    const { Wrapper } = crearEnvoltorio();
    const { result } = renderHook(
      () => useNotificacionesMensajes({ api, idSesion: "ses-1", habilitado: true }),
      { wrapper: Wrapper },
    );
    await avanzarYVaciar(0);
    await act(async () => {
      await result.current.marcarLeida({ viajeId: 101, hasta: 10 });
    });
    expect(cuerpos).toEqual(["/api/v2/notificaciones/mensajes/marcar-leida"]);
    expect(result.current.noLeidos).toBe(0);
    expect(result.current.error).toBe(false);
  });

  it("R12/B7/B9: una marca que falla se ve, un sondeo bueno la oculta y otra marca que falla vuelve a mostrarse; Reintentar repite solo la visible", async () => {
    let fallarMarca = true;
    let posts = 0;
    const api = crearApiFalsa(async (_ruta, init) => {
      if (init?.method === "POST") {
        posts += 1;
        if (fallarMarca) throw new Error("fallo de red");
        return respuesta([conversacion({ no_leidos: 0 })]);
      }
      return respuesta([conversacion()]);
    });
    const { Wrapper } = crearEnvoltorio();
    const { result } = renderHook(
      () => useNotificacionesMensajes({ api, idSesion: "ses-1", habilitado: true }),
      { wrapper: Wrapper },
    );
    await avanzarYVaciar(0);

    await act(async () => {
      await result.current.marcarLeida({ viajeId: 101, hasta: 10 }).catch(() => undefined);
    });
    expect(result.current.error).toBe(true);

    // Un sondeo bueno posterior oculta el error de la marca.
    await avanzarYVaciar(30_000);
    await avanzarYVaciar(1);
    expect(result.current.error).toBe(false);

    // Otra acción distinta que falla: el segundo error se ve.
    await act(async () => {
      await result.current.marcarTodas(10).catch(() => undefined);
    });
    expect(result.current.error).toBe(true);

    // Reintentar repite solo «marcar todas», no la anterior.
    fallarMarca = false;
    const postsAntes = posts;
    await act(async () => {
      await result.current.reintentar();
    });
    expect(posts).toBe(postsAntes + 1);
    expect(result.current.error).toBe(false);
    expect(result.current.noLeidos).toBe(0);
  });

  it("R12/N16: el onError cancela el sondeo en curso para que su respuesta tardía no retire el error de la marca", async () => {
    let resolverSondeo!: (valor: RespuestaMensajes) => void;
    let rechazarMarca!: (err: Error) => void;
    let llamadasGet = 0;
    let senalSondeo: AbortSignal | undefined;
    const api = {
      GET: vi.fn(async (_ruta: string, opciones?: { signal?: AbortSignal }) => {
        llamadasGet += 1;
        if (llamadasGet === 1) return { data: respuesta([conversacion()]) };
        senalSondeo = opciones?.signal;
        return {
          data: await new Promise<RespuestaMensajes>((resolve, reject) => {
            resolverSondeo = resolve;
            opciones?.signal?.addEventListener("abort", () =>
              reject(new DOMException("Aborted", "AbortError")),
            );
          }),
        };
      }),
      POST: vi.fn(
        () =>
          new Promise<never>((_resolve, reject) => {
            rechazarMarca = reject;
          }),
      ),
    } as unknown as ClienteApi;

    const { Wrapper } = crearEnvoltorio();
    const { result } = renderHook(
      () => useNotificacionesMensajes({ api, idSesion: "ses-1", habilitado: true }),
      { wrapper: Wrapper },
    );
    await avanzarYVaciar(0);
    expect(llamadasGet).toBe(1);

    // La marca queda pendiente…
    let promesaMarca!: Promise<unknown>;
    await act(async () => {
      promesaMarca = result.current.marcarLeida({ viajeId: 101, hasta: 10 }).catch(() => undefined);
    });
    // …y con ella en curso, un foco arranca un sondeo que queda pendiente
    // (el intervalo está pausado mientras la marca está en curso).
    await act(async () => {
      window.dispatchEvent(new Event("focus"));
    });
    await avanzarYVaciar(0);
    expect(llamadasGet).toBe(2);

    // La marca falla: el onError cancela ese sondeo antes de mostrar el error.
    await act(async () => {
      rechazarMarca(new Error("fallo de red"));
      await promesaMarca;
    });
    expect(result.current.error).toBe(true);
    // M9: el onError de marcarLeida aborta de verdad la señal del sondeo.
    expect(senalSondeo?.aborted).toBe(true);

    // Si el onError no cancelara, esta respuesta tardía retiraría el error.
    await act(async () => {
      resolverSondeo(respuesta([conversacion()]));
    });
    await avanzarYVaciar(1);
    expect(result.current.error).toBe(true);
  });

  it("R12/N16/M9: el onError de marcarTodas también cancela el sondeo en curso", async () => {
    let resolverSondeo!: (valor: RespuestaMensajes) => void;
    let rechazarMarca!: (err: Error) => void;
    let llamadasGet = 0;
    let senalSondeo: AbortSignal | undefined;
    const api = {
      GET: vi.fn(async (_ruta: string, opciones?: { signal?: AbortSignal }) => {
        llamadasGet += 1;
        if (llamadasGet === 1) return { data: respuesta([conversacion()]) };
        senalSondeo = opciones?.signal;
        return {
          data: await new Promise<RespuestaMensajes>((resolve, reject) => {
            resolverSondeo = resolve;
            opciones?.signal?.addEventListener("abort", () =>
              reject(new DOMException("Aborted", "AbortError")),
            );
          }),
        };
      }),
      POST: vi.fn(
        () =>
          new Promise<never>((_resolve, reject) => {
            rechazarMarca = reject;
          }),
      ),
    } as unknown as ClienteApi;

    const { Wrapper } = crearEnvoltorio();
    const { result } = renderHook(
      () => useNotificacionesMensajes({ api, idSesion: "ses-1", habilitado: true }),
      { wrapper: Wrapper },
    );
    await avanzarYVaciar(0);
    expect(llamadasGet).toBe(1);

    let promesaMarca!: Promise<unknown>;
    await act(async () => {
      promesaMarca = result.current.marcarTodas(10).catch(() => undefined);
    });
    await act(async () => {
      window.dispatchEvent(new Event("focus"));
    });
    await avanzarYVaciar(0);
    expect(llamadasGet).toBe(2);

    await act(async () => {
      rechazarMarca(new Error("fallo de red"));
      await promesaMarca;
    });
    expect(result.current.error).toBe(true);
    expect(senalSondeo?.aborted).toBe(true);

    await act(async () => {
      resolverSondeo(respuesta([conversacion()]));
    });
    await avanzarYVaciar(1);
    expect(result.current.error).toBe(true);
  });
});
