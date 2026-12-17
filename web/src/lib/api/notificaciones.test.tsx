// @vitest-environment happy-dom
import { QueryClient, QueryClientProvider } from "@tanstack/react-query";
import { act, cleanup, renderHook } from "@testing-library/react";
import type { ReactNode } from "react";
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";

import type { ClienteApi } from "../auth/api";
import {
  claveNotificaciones,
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

async function alVolverYVaciar() {
  await act(async () => {
    window.dispatchEvent(new Event("focus"));
    await vi.advanceTimersByTimeAsync(0);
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

  it("R18 (motor): sin sondeo de 30 s; al volver el foco refresca, dispara toast cuando aumenta viajes_nuevos y aviso de escritorio si está oculta con permiso", async () => {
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

    // Sin intervalo: un minuto de timers no produce ninguna petición nueva
    // (las planificaciones se refrescan por SSE/foco, R18 de la 18).
    await avanzarYVaciar(60_000);
    expect(api).toHaveBeenCalledTimes(1);

    // Pestaña oculta con permiso concedido: al volver el foco sí refresca.
    visibilidad = "hidden";
    await alVolverYVaciar();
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
    await alVolverYVaciar();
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

    // Mientras el marcado sigue pendiente, ocurre un refetch: TanStack Query
    // escucha visibilitychange, no focus. En happy-dom el documento no tiene
    // el foco, y sin eso el gestor de foco ignora el regreso.
    vi.spyOn(document, "hasFocus").mockReturnValue(true);
    act(() => {
      document.dispatchEvent(new Event("visibilitychange", { bubbles: true }));
    });
    await avanzarYVaciar(1);
    // El segundo GET tuvo que salir de verdad (si no, la prueba no prueba nada).
    expect(llamadaGet).toBe(2);

    // Termina el marcado primero.
    await act(async () => {
      resolverMarcado(respuesta([lote({ id: 1, viajes_nuevos: 0, leida: true })]));
      await promesaMarcado;
    });
    await avanzarYVaciar(1);
    expect(result.current.noLeidas).toBe(0);

    // El sondeo que inició durante el marcado responde después y no pisa.
    await act(async () => {
      resolverSondeoDuranteMarcado(respuesta([lote({ id: 1, viajes_nuevos: 2, leida: false })]));
    });
    await avanzarYVaciar(1);
    expect(result.current.noLeidas).toBe(0);
  });

  it("R14/N11: un sondeo que empezó durante «Marcar todas» no pisa la respuesta al terminar", async () => {
    let resolverMarcado!: (valor: RespuestaPlanificaciones) => void;
    let resolverSondeoDuranteMarcado!: (valor: RespuestaPlanificaciones) => void;
    let llamadaGet = 0;

    const api = crearApiFalsa(async (ruta) => {
      if (ruta.endsWith("/marcar-todas")) {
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

    let promesaMarcado!: Promise<RespuestaPlanificaciones>;
    act(() => {
      promesaMarcado = result.current.marcarTodas();
    });
    await avanzarYVaciar(0);

    // Mientras el marcado sigue pendiente, un refetch (foco) sale de verdad.
    vi.spyOn(document, "hasFocus").mockReturnValue(true);
    act(() => {
      document.dispatchEvent(new Event("visibilitychange", { bubbles: true }));
    });
    await avanzarYVaciar(1);
    expect(llamadaGet).toBe(2);

    // Termina «Marcar todas» primero: su cancelQueries cancela el sondeo.
    await act(async () => {
      resolverMarcado(respuesta([lote({ id: 1, viajes_nuevos: 0, leida: true })]));
      await promesaMarcado;
    });
    await avanzarYVaciar(1);
    expect(result.current.noLeidas).toBe(0);

    // El sondeo cancelado responde después con lo viejo y no pisa.
    await act(async () => {
      resolverSondeoDuranteMarcado(respuesta([lote({ id: 1, viajes_nuevos: 2, leida: false })]));
    });
    await avanzarYVaciar(1);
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
    await alVolverYVaciar();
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

  it("R16/B1: al remontar el hook con el mismo QueryClient y sesión, lo ya visto se conserva y el lote nuevo avisa una vez", async () => {
    let conSegundoLote = false;
    const api = crearApiFalsa(async () =>
      conSegundoLote
        ? respuesta([
            lote({ id: 1, viajes_nuevos: 2 }),
            lote({ id: 2, cliente_id: 20, cliente: "Logística Bajío", viajes_nuevos: 3 }),
          ])
        : respuesta([lote({ id: 1, viajes_nuevos: 2 })]),
    );
    const confirmar = vi.fn();
    const { queryClient, Wrapper } = crearEnvoltorio();
    const opciones = () => ({ api, idSesion: "ses-1", habilitado: true, confirmar });

    const primero = renderHook(() => useNotificacionesPlanificacion(opciones()), {
      wrapper: Wrapper,
    });
    await avanzarYVaciar(0);
    expect(primero.result.current.notificaciones).toHaveLength(1);
    expect(confirmar).not.toHaveBeenCalled();
    primero.unmount();
    // Como el marco al revisar la sesión con una copia nueva: la caché de
    // lotes se vacía y la campana se remonta con la sesión intacta.
    queryClient.removeQueries({ queryKey: claveNotificaciones("ses-1") });

    // El marco desmonta la campana (copia nueva) y vuelve a montarla: mismo
    // QueryClient y misma sesión, pero la copia ya trae el lote nuevo.
    conSegundoLote = true;
    renderHook(() => useNotificacionesPlanificacion(opciones()), { wrapper: Wrapper });
    await avanzarYVaciar(0);
    await avanzarYVaciar(1);

    expect(confirmar).toHaveBeenCalledTimes(1);
    expect(confirmar).toHaveBeenCalledWith(expect.stringContaining("Logística Bajío"), true);
  });

  it("R16/B2: un lote que llega en la respuesta de una marca avisa una vez y marcar todas no repite", async () => {
    const api = crearApiFalsa(async (ruta) => {
      if (ruta.endsWith("/marcar-leida")) {
        return respuesta([
          lote({ id: 1, viajes_nuevos: 0, leida: true }),
          lote({ id: 2, cliente_id: 20, cliente: "Lote Nuevo", viajes_nuevos: 5 }),
        ]);
      }
      if (ruta.endsWith("/marcar-todas")) {
        return respuesta([
          lote({ id: 1, viajes_nuevos: 0, leida: true }),
          lote({ id: 2, cliente_id: 20, cliente: "Lote Nuevo", viajes_nuevos: 0, leida: true }),
        ]);
      }
      return respuesta([lote({ id: 1, viajes_nuevos: 2 })]);
    });
    const confirmar = vi.fn();
    const { Wrapper } = crearEnvoltorio();
    const { result } = renderHook(
      () => useNotificacionesPlanificacion({ api, idSesion: "ses-1", habilitado: true, confirmar }),
      { wrapper: Wrapper },
    );

    await avanzarYVaciar(0);
    await act(async () => {
      await result.current.marcarLeida(1);
    });
    await avanzarYVaciar(1);
    // Avisa solo del lote nuevo que trajo la respuesta, no del marcado.
    expect(confirmar).toHaveBeenCalledTimes(1);
    expect(confirmar).toHaveBeenCalledWith(expect.stringContaining("Lote Nuevo"), true);

    await act(async () => {
      await result.current.marcarTodas();
    });
    await avanzarYVaciar(1);
    // Marcar todas confirma una vez y no repite el aviso del lote nuevo.
    const avisosDeNuevas = confirmar.mock.calls.filter(([texto]) =>
      String(texto).includes("Lote Nuevo"),
    );
    expect(avisosDeNuevas).toHaveLength(1);
  });

  it("R16/B4: volver desde otra ventana sin ocultar la pestaña refresca una sola vez", async () => {
    const api = crearApiFalsa(async () => respuesta([lote()]));
    const { Wrapper } = crearEnvoltorio();
    renderHook(() => useNotificacionesPlanificacion({ api, idSesion: "ses-1", habilitado: true }), {
      wrapper: Wrapper,
    });
    await avanzarYVaciar(0);
    expect(api).toHaveBeenCalledTimes(1);

    act(() => {
      window.dispatchEvent(new Event("focus"));
    });
    await avanzarYVaciar(1);
    expect(api).toHaveBeenCalledTimes(2);

    // Con foco y visibilidad a la vez (el regreso normal) sale una sola consulta.
    act(() => {
      window.dispatchEvent(new Event("focus"));
      document.dispatchEvent(new Event("visibilitychange"));
    });
    await avanzarYVaciar(1);
    expect(api).toHaveBeenCalledTimes(3);
  });

  it("R15/B5 (hook): si la cuenta cambia con la marca pendiente, su respuesta no pisa la caché ni avisa", async () => {
    let resolverMarcado!: (valor: RespuestaPlanificaciones) => void;
    const api = crearApiFalsa(async (ruta) => {
      if (ruta.endsWith("/marcar-leida")) {
        return new Promise<RespuestaPlanificaciones>((resolve) => {
          resolverMarcado = resolve;
        });
      }
      return respuesta([lote({ id: 1, viajes_nuevos: 2 })]);
    });
    const api2 = crearApiFalsa(async () => respuesta([lote({ id: 2, cliente: "Cuenta Dos" })]));
    const confirmar = vi.fn();
    const { queryClient, Wrapper } = crearEnvoltorio();
    const { result, rerender } = renderHook(
      ({ sesion, clienteApi }) =>
        useNotificacionesPlanificacion({
          api: clienteApi,
          idSesion: sesion,
          habilitado: true,
          confirmar,
        }),
      { wrapper: Wrapper, initialProps: { sesion: "ses-1", clienteApi: api } },
    );

    await avanzarYVaciar(0);
    let promesaMarcado!: Promise<RespuestaPlanificaciones>;
    act(() => {
      promesaMarcado = result.current.marcarLeida(1);
    });
    await avanzarYVaciar(0);

    rerender({ sesion: "ses-2", clienteApi: api2 });
    await avanzarYVaciar(1);

    await act(async () => {
      resolverMarcado(respuesta([lote({ id: 1, viajes_nuevos: 0, leida: true })]));
      await promesaMarcado;
    });
    await avanzarYVaciar(1);

    const cacheAnterior = queryClient.getQueryData<RespuestaPlanificaciones>(
      claveNotificaciones("ses-1"),
    );
    expect(cacheAnterior?.notificaciones[0]?.leida).not.toBe(true);
    // La lista de la sesión activa tampoco se pisa con la respuesta tardía:
    // sigue siendo la de «Cuenta Dos», sin marcar.
    const cacheActiva = queryClient.getQueryData<RespuestaPlanificaciones>(
      claveNotificaciones("ses-2"),
    );
    expect(cacheActiva?.notificaciones[0]?.cliente).toBe("Cuenta Dos");
    expect(cacheActiva?.notificaciones[0]?.leida).not.toBe(true);
    expect(confirmar).not.toHaveBeenCalled();
  });

  it("R14/N3: el aviso de error se quita cuando un sondeo posterior sale bien", async () => {
    let fallarSondeos = false;
    const api = crearApiFalsa(async (ruta) => {
      if (ruta.endsWith("/marcar-leida")) throw new Error("500 al marcar");
      if (fallarSondeos) throw new Error("500 al sondear");
      return respuesta([lote({ id: 7, viajes_nuevos: 2 })]);
    });
    const { Wrapper } = crearEnvoltorio();
    const { result } = renderHook(
      () => useNotificacionesPlanificacion({ api, idSesion: "ses-1", habilitado: true }),
      { wrapper: Wrapper },
    );

    await avanzarYVaciar(0);
    await act(async () => {
      await expect(result.current.marcarLeida(7)).rejects.toThrow("500 al marcar");
    });
    await avanzarYVaciar(0);
    expect(result.current.error).toBe(true);

    fallarSondeos = false;
    await avanzarYVaciar(1);
    await alVolverYVaciar();
    expect(result.current.error).toBe(false);
  });

  it("R16/N6+N8: el aviso de escritorio lleva tag y no sale con la pestaña visible; sondear lo mismo no repite el aviso", async () => {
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
      if (llamada === 1) return respuesta([lote({ id: 1, viajes_nuevos: 1 })]);
      if (llamada === 4 || llamada === 5)
        return respuesta([
          lote({ id: 1, viajes_nuevos: 3, total_viajes: 4 }),
          lote({ id: 9, cliente: "Oculta", viajes_nuevos: 2 }),
        ]);
      if (llamada >= 6)
        return respuesta([
          lote({ id: 1, viajes_nuevos: 3, total_viajes: 4 }),
          lote({ id: 9, cliente: "Oculta", viajes_nuevos: 2 }),
          lote({ id: 10, cliente: "Oculta Dos", viajes_nuevos: 1 }),
        ]);
      return respuesta([lote({ id: 1, viajes_nuevos: 3, total_viajes: 4 })]);
    });
    const confirmar = vi.fn();
    const { Wrapper } = crearEnvoltorio();
    renderHook(
      () => useNotificacionesPlanificacion({ api, idSesion: "ses-1", habilitado: true, confirmar }),
      { wrapper: Wrapper },
    );

    await avanzarYVaciar(0);
    // Sondeo con la pestaña visible: hay aviso (toast) pero no aviso de escritorio.
    visibilidad = "visible";
    await alVolverYVaciar();
    await avanzarYVaciar(1);
    expect(confirmar).toHaveBeenCalledTimes(1);
    expect(mockNotification).not.toHaveBeenCalled();

    // Otro sondeo con los mismos datos: no repite ninguno de los dos avisos.
    await alVolverYVaciar();
    await avanzarYVaciar(1);
    expect(confirmar).toHaveBeenCalledTimes(1);
    expect(mockNotification).not.toHaveBeenCalled();

    // Oculta y con un lote nuevo: el aviso de escritorio sale una vez, con
    // un tag que incluye el id del lote (N10).
    visibilidad = "hidden";
    await alVolverYVaciar();
    await avanzarYVaciar(1);
    expect(mockNotification).toHaveBeenCalledTimes(1);
    expect(mockNotification).toHaveBeenCalledWith(
      "TrackerMex · Planificaciones",
      expect.objectContaining({ tag: "planificaciones-9-3" }),
    );

    // Otro sondeo igual no repite; uno con un lote distinto avisa otra vez
    // con otro tag, sin reemplazar el anterior.
    await alVolverYVaciar();
    await avanzarYVaciar(1);
    expect(mockNotification).toHaveBeenCalledTimes(1);
    await alVolverYVaciar();
    await avanzarYVaciar(1);
    expect(mockNotification).toHaveBeenCalledTimes(2);
    expect(mockNotification).toHaveBeenLastCalledWith(
      "TrackerMex · Planificaciones",
      expect.objectContaining({ tag: "planificaciones-10-3" }),
    );
  });

  it("N15: un lote que crece cambia de tag", async () => {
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
      if (llamada === 1) return respuesta([lote({ id: 9, viajes_nuevos: 2, total_viajes: 2 })]);
      return respuesta([lote({ id: 9, viajes_nuevos: 5, total_viajes: 5 })]);
    });
    const { Wrapper } = crearEnvoltorio();
    visibilidad = "hidden";
    renderHook(() => useNotificacionesPlanificacion({ api, idSesion: "ses-1", habilitado: true }), {
      wrapper: Wrapper,
    });

    await avanzarYVaciar(0);
    expect(mockNotification).not.toHaveBeenCalled();

    // Fuerza crecimiento en el siguiente sondeo con pestaña visible primero? No: en hidden
    // el intervalo está activo porque permiso es granted.
    await alVolverYVaciar();
    await avanzarYVaciar(1);
    expect(mockNotification).toHaveBeenCalledTimes(1);
    expect(mockNotification).toHaveBeenLastCalledWith(
      "TrackerMex · Planificaciones",
      expect.objectContaining({ tag: "planificaciones-9-5" }),
    );
  });

  it("N14: un sondeo en curso antes del clic que responde tras fallar la marca no borra el error", async () => {
    let resolverSondeo!: (valor: RespuestaPlanificaciones) => void;
    let rechazarMarca!: (err: Error) => void;
    let llamadasGet = 0;
    const api = {
      GET: vi.fn(async (_ruta: string, opciones?: { signal?: AbortSignal }) => {
        llamadasGet += 1;
        if (llamadasGet === 1) return { data: respuesta([lote({ id: 1 })]) };
        return {
          data: await new Promise<RespuestaPlanificaciones>((resolve, reject) => {
            resolverSondeo = resolve;
            opciones?.signal?.addEventListener("abort", () =>
              reject(new DOMException("Aborted", "AbortError")),
            );
          }),
        };
      }),
      POST: vi.fn(
        async () =>
          new Promise<never>((_resolve, reject) => {
            rechazarMarca = reject;
          }),
      ),
    } as unknown as ClienteApi;

    const { Wrapper } = crearEnvoltorio();
    const { result } = renderHook(
      () => useNotificacionesPlanificacion({ api, idSesion: "ses-1", habilitado: true }),
      { wrapper: Wrapper },
    );

    await avanzarYVaciar(0);
    expect(result.current.error).toBe(false);

    // Arranca un sondeo en segundo plano (al volver el foco, sin intervalo).
    await act(async () => {
      window.dispatchEvent(new Event("focus"));
    });
    await avanzarYVaciar(0);
    expect(llamadasGet).toBe(2);

    // Pulsa marcar lote mientras el sondeo sigue pendiente; luego falla la marca.
    let promesaMarca!: Promise<unknown>;
    await act(async () => {
      promesaMarca = result.current.marcarLeida(1).catch(() => undefined);
    });
    await act(async () => {
      rechazarMarca(new Error("fallo de red"));
      await promesaMarca;
    });
    expect(result.current.error).toBe(true);

    // Si el sondeo previo no fue cancelado y responde 10 ms después, retiraría el error.
    await avanzarYVaciar(10);
    await act(async () => {
      resolverSondeo?.(respuesta([lote({ id: 1 })]));
    });
    await avanzarYVaciar(1);
    expect(result.current.error).toBe(true);
  });

  it("N16: el onError cancela el sondeo arrancado durante la marca para que su respuesta tardía no retire el error", async () => {
    let resolverSondeo!: (valor: RespuestaPlanificaciones) => void;
    let rechazarMarca!: (err: Error) => void;
    let llamadasGet = 0;
    const api = {
      GET: vi.fn(async (_ruta: string, opciones?: { signal?: AbortSignal }) => {
        llamadasGet += 1;
        if (llamadasGet === 1) return { data: respuesta([lote({ id: 1 })]) };
        return {
          data: await new Promise<RespuestaPlanificaciones>((resolve, reject) => {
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
      () => useNotificacionesPlanificacion({ api, idSesion: "ses-1", habilitado: true }),
      { wrapper: Wrapper },
    );
    await avanzarYVaciar(0);
    expect(llamadasGet).toBe(1);

    // La marca queda pendiente…
    let promesaMarca!: Promise<unknown>;
    await act(async () => {
      promesaMarca = result.current.marcarLeida(1).catch(() => undefined);
    });
    // …y un foco arranca un sondeo que queda en curso durante la marca.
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

    // Si el onError no cancelara, esta respuesta tardía retiraría el error.
    await act(async () => {
      resolverSondeo(respuesta([lote({ id: 1 })]));
    });
    await avanzarYVaciar(1);
    expect(result.current.error).toBe(true);
  });

  it("N13 (contexto.idSesion): si la cuenta cambia con «Marcar todas» pendiente, su respuesta no pisa la caché ni avisa", async () => {
    let resolverTodas!: (valor: RespuestaPlanificaciones) => void;
    const api = {
      GET: vi.fn(async () => ({ data: respuesta([lote({ id: 1 })]) })),
      POST: vi.fn(async () => new Promise<never>(() => undefined)),
    } as unknown as ClienteApi;
    (api.POST as ReturnType<typeof vi.fn>).mockImplementation(async () => ({
      data: await new Promise<RespuestaPlanificaciones>((resolve) => {
        resolverTodas = resolve;
      }),
    }));

    const confirmar = vi.fn();
    const { Wrapper, queryClient } = crearEnvoltorio();
    let sesion = "ses-1";
    const { result, rerender } = renderHook(
      () => useNotificacionesPlanificacion({ api, idSesion: sesion, habilitado: true, confirmar }),
      { wrapper: Wrapper },
    );

    await avanzarYVaciar(0);
    let promesaTodas!: Promise<unknown>;
    await act(async () => {
      promesaTodas = result.current.marcarTodas();
    });
    await avanzarYVaciar(1);

    sesion = "ses-2";
    rerender();
    await avanzarYVaciar(0);
    expect(
      (queryClient.getQueryData(claveNotificaciones("ses-2")) as RespuestaPlanificaciones)
        .no_leidas,
    ).toBe(1);

    await act(async () => {
      resolverTodas(respuesta([lote({ id: 1, viajes_nuevos: 0, leida: true })]));
      await promesaTodas;
    });
    expect(confirmar).not.toHaveBeenCalled();
    expect(
      (queryClient.getQueryData(claveNotificaciones("ses-2")) as RespuestaPlanificaciones)
        .no_leidas,
    ).toBe(1);
  });
});
