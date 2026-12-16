// @vitest-environment happy-dom
import { QueryClient, QueryClientProvider } from "@tanstack/react-query";
import { act, cleanup, renderHook } from "@testing-library/react";
import type { ReactNode } from "react";
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";

import type { ClienteApi } from "../auth/api";
import {
  type NotificacionPlanificacion,
  type RespuestaPlanificaciones,
  useNotificacionesPlanificacion,
} from "./notificaciones";

function lote(parcial: Partial<NotificacionPlanificacion> = {}): NotificacionPlanificacion {
  return {
    id: 1,
    cliente_id: 10,
    cliente: "Transportes del Norte",
    creador: "Carlos Ruiz",
    lote_fecha: "2026-12-16",
    total_viajes: 3,
    viajes_nuevos: 2,
    leida: false,
    fecha_viaje_desde: "2026-12-16",
    fecha_viaje_hasta: "2026-12-17",
    registrado_at: "2026-12-16T10:00:00-06:00",
    ...parcial,
  };
}

function respuesta(
  notificaciones: NotificacionPlanificacion[],
  solo_lectura = false,
): RespuestaPlanificaciones {
  return {
    notificaciones,
    no_leidas: notificaciones.filter((n) => !n.leida).length,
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
    defaultOptions: {
      queries: { retry: false },
      mutations: { retry: false },
    },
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

describe("R16: useNotificacionesPlanificacion (sondeo, toast y avisos de escritorio)", () => {
  const NotificationOriginal = globalThis.Notification;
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
    if (NotificationOriginal) {
      Object.defineProperty(globalThis, "Notification", {
        configurable: true,
        writable: true,
        value: NotificationOriginal,
      });
    } else {
      delete (globalThis as Record<string, unknown>).Notification;
    }
  });

  it("R16: la primera carga no dispara toast ni aviso de escritorio", async () => {
    const mockNotification = vi.fn();
    Object.defineProperty(mockNotification, "permission", { value: "granted", configurable: true });
    Object.defineProperty(mockNotification, "requestPermission", {
      value: vi.fn().mockResolvedValue("granted"),
      configurable: true,
    });
    Object.defineProperty(globalThis, "Notification", {
      configurable: true,
      writable: true,
      value: mockNotification,
    });

    const confirmar = vi.fn();
    const api = crearApiFalsa(async () => respuesta([lote({ id: 1, viajes_nuevos: 3 })]));
    const { Wrapper } = crearEnvoltorio();

    const { result } = renderHook(
      () =>
        useNotificacionesPlanificacion({
          api,
          idSesion: "ses-1",
          habilitado: true,
          confirmar,
        }),
      { wrapper: Wrapper },
    );

    await avanzarYVaciar(0);
    expect(result.current.notificaciones).toHaveLength(1);
    expect(confirmar).not.toHaveBeenCalled();
    expect(mockNotification).not.toHaveBeenCalled();
  });

  it("R16: sondea cada 30 s, dispara toast cuando aumenta viajes_nuevos y aviso de escritorio si está oculta con permiso", async () => {
    const mockNotification = vi.fn();
    Object.defineProperty(mockNotification, "permission", { value: "granted", configurable: true });
    Object.defineProperty(mockNotification, "requestPermission", {
      value: vi.fn().mockResolvedValue("granted"),
      configurable: true,
    });
    Object.defineProperty(globalThis, "Notification", {
      configurable: true,
      writable: true,
      value: mockNotification,
    });

    let llamada = 0;
    const api = crearApiFalsa(async () => {
      llamada += 1;
      if (llamada === 1) {
        return respuesta([lote({ id: 1, viajes_nuevos: 1 })]);
      }
      return respuesta([
        lote({ id: 1, viajes_nuevos: 3, total_viajes: 4 }),
        lote({ id: 2, cliente_id: 20, cliente: "Logística Bajío", viajes_nuevos: 2 }),
      ]);
    });

    const confirmar = vi.fn();
    const { Wrapper } = crearEnvoltorio();

    renderHook(
      () =>
        useNotificacionesPlanificacion({
          api,
          idSesion: "ses-1",
          habilitado: true,
          confirmar,
        }),
      { wrapper: Wrapper },
    );

    await avanzarYVaciar(0);
    expect(api).toHaveBeenCalledTimes(1);
    expect(confirmar).not.toHaveBeenCalled();

    // Pestaña oculta con permiso concedido: el sondeo sigue corriendo a los 30 s.
    visibilidad = "hidden";
    await avanzarYVaciar(30_000);
    await avanzarYVaciar(1);
    expect(api).toHaveBeenCalledTimes(2);
    expect(confirmar).toHaveBeenCalledTimes(1);
    expect(mockNotification).toHaveBeenCalledTimes(1);
  });

  it("R16: con pestaña oculta y sin permiso concedido, el sondeo se pausa", async () => {
    const mockNotification = vi.fn();
    Object.defineProperty(mockNotification, "permission", { value: "default", configurable: true });
    const requestPermission = vi.fn().mockResolvedValue("granted");
    Object.defineProperty(mockNotification, "requestPermission", {
      value: requestPermission,
      configurable: true,
    });
    Object.defineProperty(globalThis, "Notification", {
      configurable: true,
      writable: true,
      value: mockNotification,
    });

    const api = crearApiFalsa(async () => respuesta([lote()]));
    const { Wrapper } = crearEnvoltorio();

    const { result } = renderHook(
      () =>
        useNotificacionesPlanificacion({
          api,
          idSesion: "ses-1",
          habilitado: true,
        }),
      { wrapper: Wrapper },
    );

    await avanzarYVaciar(0);
    expect(api).toHaveBeenCalledTimes(1);
    // Nunca pide permiso solo al montar.
    expect(requestPermission).not.toHaveBeenCalled();

    visibilidad = "hidden";
    document.dispatchEvent(new Event("visibilitychange"));
    await avanzarYVaciar(60_000);
    expect(api).toHaveBeenCalledTimes(1);

    // Al pulsar la opción del pie se solicita el permiso.
    await act(async () => {
      await result.current.solicitarPermisoEscritorio();
    });
    expect(requestPermission).toHaveBeenCalledTimes(1);
  });

  it("R14/R15: si falla el marcado, conserva los lotes y el contador anteriores", async () => {
    const confirmar = vi.fn();
    const api = crearApiFalsa(async (ruta) => {
      if (ruta.endsWith("/marcar-leida")) {
        throw new Error("Fallo de red");
      }
      return respuesta([lote({ id: 7, viajes_nuevos: 2 })]);
    });
    const { Wrapper } = crearEnvoltorio();

    const { result } = renderHook(
      () =>
        useNotificacionesPlanificacion({
          api,
          idSesion: "ses-1",
          habilitado: true,
          confirmar,
        }),
      { wrapper: Wrapper },
    );

    await avanzarYVaciar(0);
    expect(result.current.noLeidas).toBe(1);
    expect(result.current.notificaciones).toHaveLength(1);

    await act(async () => {
      await expect(result.current.marcarLeida(7)).rejects.toThrow("Fallo de red");
    });
    await avanzarYVaciar(0);

    expect(result.current.error).toBe(true);
    expect(result.current.noLeidas).toBe(1);
    expect(result.current.notificaciones).toHaveLength(1);
  });

  it("R16 (corr 1): cancela un sondeo lento previo para que no pise el marcado", async () => {
    let resolverSondeoLento!: (valor: RespuestaPlanificaciones) => void;
    let llamada = 0;
    const api = crearApiFalsa(async (ruta) => {
      if (ruta.endsWith("/marcar-leida")) {
        return respuesta([lote({ id: 1, viajes_nuevos: 0, leida: true })]);
      }
      llamada += 1;
      if (llamada === 1) {
        return respuesta([lote({ id: 1, viajes_nuevos: 2, leida: false })]);
      }
      return new Promise<RespuestaPlanificaciones>((resolve) => {
        resolverSondeoLento = resolve;
      });
    });

    const confirmar = vi.fn();
    const { Wrapper } = crearEnvoltorio();

    const { result } = renderHook(
      () =>
        useNotificacionesPlanificacion({
          api,
          idSesion: "ses-1",
          habilitado: true,
          confirmar,
        }),
      { wrapper: Wrapper },
    );

    await avanzarYVaciar(0);
    expect(result.current.noLeidas).toBe(1);

    // Empieza un sondeo lento a los 30 s.
    await avanzarYVaciar(30_000);
    expect(api).toHaveBeenCalledTimes(2);

    // El usuario marca como leído mientras el sondeo lento aún no responde.
    await act(async () => {
      await result.current.marcarLeida(1);
    });
    await avanzarYVaciar(1);
    expect(result.current.noLeidas).toBe(0);
    expect(result.current.notificaciones[0]?.leida).toBe(true);

    // Llega la respuesta tardía del sondeo anterior: no debe pisar el marcado ni disparar toast.
    await act(async () => {
      resolverSondeoLento(respuesta([lote({ id: 1, viajes_nuevos: 2, leida: false })]));
    });
    await avanzarYVaciar(1);

    expect(result.current.noLeidas).toBe(0);
    expect(result.current.notificaciones[0]?.leida).toBe(true);
    expect(confirmar).not.toHaveBeenCalled();
  });

  it("R16 (corr 1): si un sondeo empieza mientras el marcado sigue pendiente, no lo pisa", async () => {
    let resolverMarcado!: (valor: RespuestaPlanificaciones) => void;
    let resolverSondeoDuranteMarcado!: (valor: RespuestaPlanificaciones) => void;
    let llamadaGet = 0;

    const api = crearApiFalsa(async (ruta) => {
      if (ruta.endsWith("/marcar-leida")) {
        return new Promise<RespuestaPlanificaciones>((resolve) => {
          resolverMarcado = resolve;
        });
      }
      llamadaGet += 1;
      if (llamadaGet === 1) {
        return respuesta([lote({ id: 1, viajes_nuevos: 2, leida: false })]);
      }
      return new Promise<RespuestaPlanificaciones>((resolve) => {
        resolverSondeoDuranteMarcado = resolve;
      });
    });

    const { Wrapper } = crearEnvoltorio();
    const { result } = renderHook(
      () =>
        useNotificacionesPlanificacion({
          api,
          idSesion: "ses-1",
          habilitado: true,
        }),
      { wrapper: Wrapper },
    );

    await avanzarYVaciar(0);
    expect(result.current.noLeidas).toBe(1);

    // Inicia marcado (queda pendiente).
    let promesaMarcado!: Promise<RespuestaPlanificaciones>;
    act(() => {
      promesaMarcado = result.current.marcarLeida(1);
    });
    await avanzarYVaciar(0);

    // Mientras el marcado sigue pendiente, ocurre un refetch por foco de ventana.
    act(() => {
      window.dispatchEvent(new Event("focus"));
    });
    await avanzarYVaciar(0);

    // Termina el marcado primero.
    await act(async () => {
      resolverMarcado(respuesta([lote({ id: 1, viajes_nuevos: 0, leida: true })]));
      await promesaMarcado;
    });
    await avanzarYVaciar(1);
    expect(result.current.noLeidas).toBe(0);

    // Si el sondeo que inició durante el marcado llegó a ejecutarse y responde después, no pisa.
    if (resolverSondeoDuranteMarcado) {
      await act(async () => {
        resolverSondeoDuranteMarcado(respuesta([lote({ id: 1, viajes_nuevos: 2, leida: false })]));
      });
      await avanzarYVaciar(1);
    }
    expect(result.current.noLeidas).toBe(0);
  });

  it("R16 (corr 2): si new Notification lanza TypeError, conserva el toast y no rompe la pantalla", async () => {
    const mockNotification = vi.fn(() => {
      throw new TypeError("Illegal constructor");
    });
    Object.defineProperty(mockNotification, "permission", { value: "granted", configurable: true });
    Object.defineProperty(globalThis, "Notification", {
      configurable: true,
      writable: true,
      value: mockNotification,
    });

    let llamada = 0;
    const api = crearApiFalsa(async () => {
      llamada += 1;
      return llamada === 1
        ? respuesta([lote({ id: 1, viajes_nuevos: 1 })])
        : respuesta([lote({ id: 1, viajes_nuevos: 3, total_viajes: 4 })]);
    });

    const confirmar = vi.fn();
    const { Wrapper } = crearEnvoltorio();

    const { result } = renderHook(
      () =>
        useNotificacionesPlanificacion({
          api,
          idSesion: "ses-1",
          habilitado: true,
          confirmar,
        }),
      { wrapper: Wrapper },
    );

    await avanzarYVaciar(0);
    visibilidad = "hidden";
    await avanzarYVaciar(30_000);
    await avanzarYVaciar(1);

    expect(mockNotification).toHaveBeenCalledTimes(1);
    expect(confirmar).toHaveBeenCalledTimes(1);
    expect(result.current.notificaciones).toHaveLength(1);
  });

  it("R14/R15 (corr 4): reintentar repite el marcado que falló (lote o marcar-todas)", async () => {
    let fallarLote = true;
    let fallarTodas = true;
    const api = crearApiFalsa(async (ruta) => {
      if (ruta.endsWith("/marcar-leida")) {
        if (fallarLote) {
          fallarLote = false;
          throw new Error("500 lote");
        }
        return respuesta([lote({ id: 7, viajes_nuevos: 0, leida: true })]);
      }
      if (ruta.endsWith("/marcar-todas")) {
        if (fallarTodas) {
          fallarTodas = false;
          throw new Error("500 todas");
        }
        return respuesta([lote({ id: 7, viajes_nuevos: 0, leida: true })]);
      }
      return respuesta([lote({ id: 7, viajes_nuevos: 2, leida: false })]);
    });

    const { Wrapper } = crearEnvoltorio();
    const { result } = renderHook(
      () =>
        useNotificacionesPlanificacion({
          api,
          idSesion: "ses-1",
          habilitado: true,
        }),
      { wrapper: Wrapper },
    );

    await avanzarYVaciar(0);
    await act(async () => {
      await expect(result.current.marcarLeida(7)).rejects.toThrow("500 lote");
    });
    await avanzarYVaciar(0);
    expect(result.current.error).toBe(true);

    // Reintentar debe repetir POST /marcar-leida, no solo GET.
    await act(async () => {
      await result.current.reintentar();
    });
    await avanzarYVaciar(1);
    expect(api).toHaveBeenCalledWith(
      "/api/v2/notificaciones/planificaciones/marcar-leida",
      expect.objectContaining({ method: "POST", body: JSON.stringify({ id: 7 }) }),
    );
    expect(result.current.error).toBe(false);
    expect(result.current.noLeidas).toBe(0);

    // Igual para marcar-todas.
    await act(async () => {
      await expect(result.current.marcarTodas()).rejects.toThrow("500 todas");
    });
    await avanzarYVaciar(0);
    expect(result.current.error).toBe(true);

    const llamadasPrevias = api.mock.calls.filter(([r]) =>
      String(r).endsWith("/marcar-todas"),
    ).length;
    await act(async () => {
      await result.current.reintentar();
    });
    await avanzarYVaciar(1);
    const llamadasDespues = api.mock.calls.filter(([r]) =>
      String(r).endsWith("/marcar-todas"),
    ).length;
    expect(llamadasDespues).toBe(llamadasPrevias + 1);
    expect(result.current.error).toBe(false);
  });

  it("R16 (corr 5): relee el permiso de escritorio al recuperar el foco", async () => {
    let permisoActual: NotificationPermission = "default";
    const mockNotification = vi.fn();
    Object.defineProperty(mockNotification, "permission", {
      get: () => permisoActual,
      configurable: true,
    });
    Object.defineProperty(globalThis, "Notification", {
      configurable: true,
      writable: true,
      value: mockNotification,
    });

    const api = crearApiFalsa(async () => respuesta([lote()]));
    const { Wrapper } = crearEnvoltorio();
    const { result } = renderHook(
      () =>
        useNotificacionesPlanificacion({
          api,
          idSesion: "ses-1",
          habilitado: true,
        }),
      { wrapper: Wrapper },
    );

    await avanzarYVaciar(0);
    expect(result.current.permisoEscritorio).toBe("default");

    permisoActual = "granted";
    act(() => {
      window.dispatchEvent(new Event("focus"));
    });
    expect(result.current.permisoEscritorio).toBe("granted");
  });

  it("R16 (corr 6): al cambiar de cuenta en la misma pestaña no pasan lotes ni ya vistos ni sale aviso", async () => {
    const api = crearApiFalsa(async () => respuesta([lote({ id: 1, cliente: "Cuenta Uno" })]));
    const api2 = crearApiFalsa(async () =>
      respuesta([lote({ id: 2, cliente: "Cuenta Dos", viajes_nuevos: 4 })]),
    );
    const confirmar = vi.fn();
    const { Wrapper } = crearEnvoltorio();

    const { result, rerender } = renderHook(
      ({ sesion, clienteApi }) =>
        useNotificacionesPlanificacion({
          api: clienteApi,
          idSesion: sesion,
          habilitado: true,
          confirmar,
        }),
      {
        wrapper: Wrapper,
        initialProps: { sesion: "ses-1", clienteApi: api },
      },
    );

    await avanzarYVaciar(0);
    expect(result.current.notificaciones[0]?.cliente).toBe("Cuenta Uno");
    expect(confirmar).not.toHaveBeenCalled();

    rerender({ sesion: "ses-2", clienteApi: api2 });
    await avanzarYVaciar(1);

    expect(result.current.notificaciones).toHaveLength(1);
    expect(result.current.notificaciones[0]?.cliente).toBe("Cuenta Dos");
    expect(confirmar).not.toHaveBeenCalled();
  });
});
