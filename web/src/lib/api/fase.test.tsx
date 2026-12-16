// @vitest-environment happy-dom
// migracion-convivencia-lectura, R24: consulta compartida de /api/v2/fase,
// sondeo cada 60 s, vuelta al foco (focus aislado y visibilitychange sin
// duplicados), montaje y remontaje dentro de staleTime, múltiples consumidores,
// validación de respuesta, invalidación al cambiar ultimo_refresco o
// escritura_nativa y 503 solo_lectura.
import { QueryClient, QueryClientProvider, useQuery } from "@tanstack/react-query";
import { act, cleanup, render, screen } from "@testing-library/react";
import { afterEach, describe, expect, expectTypeOf, it, vi } from "vitest";

import { crearClienteApi } from "../auth/api";
import { bloquearEscritura, useFase, type RespuestaFase } from "./fase";
import type { components } from "./tipos";

afterEach(() => {
  cleanup();
  vi.useRealTimers();
  vi.unstubAllGlobals();
});

async function vaciarPromesas() {
  await act(async () => {
    await vi.advanceTimersByTimeAsync(1);
  });
}

function contarLlamadasFase(pedir: ReturnType<typeof vi.fn>): number {
  return pedir.mock.calls.filter(
    ([u]) => new URL(u instanceof Request ? u.url : String(u)).pathname === "/api/v2/fase",
  ).length;
}

function montarPrueba({ conSegundoConsumidor = false } = {}) {
  vi.useFakeTimers();
  vi.setSystemTime(new Date("2026-12-16T10:45:00-06:00"));

  let respuestaFase: () => Response | Promise<Response> = () =>
    Response.json({
      escritura_nativa: false,
      solo_lectura: true,
      ultimo_refresco: "2026-12-16T10:42:00-06:00",
      atrasado: false,
    } satisfies RespuestaFase);
  const respuestaViajes = () => Response.json({ items: ["v1"] });
  let respuestaMutacion: () => Response = () => new Response(null, { status: 404 });

  const pedir = vi.fn(async (entrada: RequestInfo | URL): Promise<Response> => {
    const url = new URL(entrada instanceof Request ? entrada.url : String(entrada));
    if (url.pathname === "/api/v2/fase") return respuestaFase();
    if (url.pathname === "/api/v2/viajes") return respuestaViajes();
    if (url.pathname === "/api/v2/mutacion") return respuestaMutacion();
    return new Response(null, { status: 404 });
  });
  vi.stubGlobal("fetch", pedir);

  const queryClient = new QueryClient();
  const api = crearClienteApi({
    obtenerToken: async () => "token-prueba",
    alPerderLaSesion: vi.fn(),
    alResponderSoloLectura: () => bloquearEscritura(queryClient),
  });

  let peticionesViajes = 0;

  function SegundoConsumidor() {
    const fase = useFase(api);
    return <span data-testid="escritura-2">{String(fase.escrituraNativa)}</span>;
  }

  function Vista({ mostrarSegundo = conSegundoConsumidor }: { mostrarSegundo?: boolean }) {
    const fase = useFase(api);
    useQuery({
      queryKey: ["viajes"],
      queryFn: async () => {
        peticionesViajes += 1;
        const { data } = await api.GET("/api/v2/viajes");
        return data;
      },
      retry: false,
    });
    return (
      <div>
        <span data-testid="estado">{fase.estado}</span>
        <span data-testid="escritura">{String(fase.escrituraNativa)}</span>
        <span data-testid="solo-lectura">{String(fase.soloLectura)}</span>
        <span data-testid="refresco">{fase.ultimoRefresco ?? "null"}</span>
        {mostrarSegundo ? <SegundoConsumidor /> : null}
      </div>
    );
  }

  const vista = render(
    <QueryClientProvider client={queryClient}>
      <Vista />
    </QueryClientProvider>,
  );

  return {
    api,
    pedir,
    queryClient,
    Vista,
    rerender: vista.rerender,
    unmount: vista.unmount,
    getPeticionesViajes: () => peticionesViajes,
    setRespuestaFase: (fn: () => Response | Promise<Response>) => {
      respuestaFase = fn;
    },
    setRespuestaMutacion: (fn: () => Response) => {
      respuestaMutacion = fn;
    },
  };
}

describe("R24: useFase", () => {
  it("el tipo RespuestaFase coincide con EstadoFase del contrato OpenAPI", () => {
    expectTypeOf<RespuestaFase>().toEqualTypeOf<components["schemas"]["EstadoFase"]>();
  });

  it("mientras carga informa escrituraNativa=false y estado='cargando'", async () => {
    montarPrueba();
    expect(screen.getByTestId("estado").textContent).toBe("cargando");
    expect(screen.getByTestId("escritura").textContent).toBe("false");
    expect(screen.getByTestId("solo-lectura").textContent).toBe("true");
    await vaciarPromesas();
    expect(screen.getByTestId("estado").textContent).toBe("al_dia");
  });

  it("refresca cada 60 s, invalida las demás consultas cuando cambia ultimo_refresco o escritura_nativa, y no en la primera respuesta", async () => {
    const { getPeticionesViajes, setRespuestaFase } = montarPrueba({ conSegundoConsumidor: true });

    await vaciarPromesas();
    expect(screen.getByTestId("estado").textContent).toBe("al_dia");
    expect(screen.getByTestId("refresco").textContent).toBe("2026-12-16T10:42:00-06:00");
    expect(getPeticionesViajes()).toBe(1);

    // A los 60 s vuelve a pedir /fase con el mismo ultimo_refresco: no invalida viajes.
    await act(async () => {
      await vi.advanceTimersByTimeAsync(60_000);
    });
    expect(getPeticionesViajes()).toBe(1);

    // Cambia ultimo_refresco: invalida viajes.
    setRespuestaFase(() =>
      Response.json({
        escritura_nativa: false,
        solo_lectura: true,
        ultimo_refresco: "2026-12-16T10:47:00-06:00",
        atrasado: false,
      } satisfies RespuestaFase),
    );
    await act(async () => {
      await vi.advanceTimersByTimeAsync(60_000);
    });
    expect(screen.getByTestId("refresco").textContent).toBe("2026-12-16T10:47:00-06:00");
    expect(getPeticionesViajes()).toBe(2);

    // Cambia escritura_nativa a true: invalida viajes.
    setRespuestaFase(() =>
      Response.json({
        escritura_nativa: true,
        solo_lectura: false,
        ultimo_refresco: "2026-12-16T10:47:00-06:00",
        atrasado: false,
      } satisfies RespuestaFase),
    );
    await act(async () => {
      await vi.advanceTimersByTimeAsync(60_000);
    });
    expect(screen.getByTestId("escritura").textContent).toBe("true");
    expect(screen.getByTestId("solo-lectura").textContent).toBe("false");
    expect(getPeticionesViajes()).toBe(3);
  });

  it("al volver el foco a la ventana (solo evento focus, sin ocultar la pestaña) refresca antes de 30 s y sin duplicados con varios consumidores", async () => {
    const { pedir, setRespuestaFase } = montarPrueba({ conSegundoConsumidor: true });
    await vaciarPromesas();
    expect(contarLlamadasFase(pedir)).toBe(1);

    await act(async () => {
      await vi.advanceTimersByTimeAsync(5_000);
    });
    setRespuestaFase(() =>
      Response.json({
        escritura_nativa: true,
        solo_lectura: false,
        ultimo_refresco: "2026-12-16T10:45:00-06:00",
        atrasado: false,
      } satisfies RespuestaFase),
    );

    // Solo evento focus (sin visibilitychange), con dos consumidores activos.
    await act(async () => {
      window.dispatchEvent(new Event("focus"));
      await vi.advanceTimersByTimeAsync(1);
    });

    expect(contarLlamadasFase(pedir)).toBe(2);
    expect(screen.getByTestId("escritura").textContent).toBe("true");
    expect(screen.getByTestId("escritura-2").textContent).toBe("true");
  });

  it("al volver desde una pestaña oculta (visibilitychange + focus) hace una sola petición", async () => {
    const { pedir, setRespuestaFase } = montarPrueba({ conSegundoConsumidor: true });
    await vaciarPromesas();
    expect(contarLlamadasFase(pedir)).toBe(1);

    await act(async () => {
      await vi.advanceTimersByTimeAsync(5_000);
    });
    setRespuestaFase(() =>
      Response.json({
        escritura_nativa: true,
        solo_lectura: false,
        ultimo_refresco: "2026-12-16T10:45:00-06:00",
        atrasado: false,
      } satisfies RespuestaFase),
    );

    await act(async () => {
      window.dispatchEvent(new Event("visibilitychange"));
      window.dispatchEvent(new Event("focus"));
      await vi.advanceTimersByTimeAsync(1);
    });

    expect(contarLlamadasFase(pedir)).toBe(2);
    expect(screen.getByTestId("escritura").textContent).toBe("true");
  });

  it("al remontar el marco dentro de 30 s vuelve a pedir /api/v2/fase, pero montar un segundo consumidor con el marco activo no duplica", async () => {
    const { pedir, queryClient, Vista, rerender, unmount, setRespuestaFase } = montarPrueba({
      conSegundoConsumidor: false,
    });
    await vaciarPromesas();
    expect(contarLlamadasFase(pedir)).toBe(1);

    // Pasan 5 s (< staleTime de 30 s) y se monta una pantalla que también usa useFase().
    await act(async () => {
      await vi.advanceTimersByTimeAsync(5_000);
    });
    rerender(
      <QueryClientProvider client={queryClient}>
        <Vista mostrarSegundo />
      </QueryClientProvider>,
    );
    await vaciarPromesas();
    expect(contarLlamadasFase(pedir)).toBe(1);

    // Se desmonta todo (el marco sale) y se vuelve a montar dentro de los 30 s: sí consulta.
    unmount();
    setRespuestaFase(() =>
      Response.json({
        escritura_nativa: true,
        solo_lectura: false,
        ultimo_refresco: "2026-12-16T10:45:10-06:00",
        atrasado: false,
      } satisfies RespuestaFase),
    );
    render(
      <QueryClientProvider client={queryClient}>
        <Vista mostrarSegundo={false} />
      </QueryClientProvider>,
    );
    await vaciarPromesas();
    expect(contarLlamadasFase(pedir)).toBe(2);
    expect(screen.getByTestId("escritura").textContent).toBe("true");
  });

  it("ante un 503 solo_lectura en otra petición vuelve a pedir /api/v2/fase de inmediato", async () => {
    const { api, pedir, setRespuestaFase, setRespuestaMutacion } = montarPrueba();
    await vaciarPromesas();
    expect(contarLlamadasFase(pedir)).toBe(1);

    setRespuestaMutacion(() =>
      Response.json(
        {
          error: {
            code: "solo_lectura",
            message: "La aplicación está en modo de solo lectura.",
          },
        },
        { status: 503 },
      ),
    );
    setRespuestaFase(() =>
      Response.json({
        escritura_nativa: false,
        solo_lectura: true,
        ultimo_refresco: "2026-12-16T10:48:00-06:00",
        atrasado: false,
      } satisfies RespuestaFase),
    );

    await expect(api("/api/v2/mutacion", { method: "POST" })).rejects.toMatchObject({
      estado: 503,
      codigo: "solo_lectura",
    });

    await vaciarPromesas();
    expect(screen.getByTestId("refresco").textContent).toBe("2026-12-16T10:48:00-06:00");
  });

  it("R34: el 503 bloquea a todos los consumidores e ignora un sondeo previo hasta confirmar la fase", async () => {
    const { api, pedir, setRespuestaFase, setRespuestaMutacion } = montarPrueba({
      conSegundoConsumidor: true,
    });
    const activa = () =>
      Response.json({
        escritura_nativa: true,
        solo_lectura: false,
        ultimo_refresco: null,
        atrasado: false,
      } satisfies RespuestaFase);
    await vaciarPromesas();
    setRespuestaFase(activa);
    window.dispatchEvent(new Event("focus"));
    await vaciarPromesas();
    expect(screen.getByTestId("escritura").textContent).toBe("true");

    let terminarSondeo!: (r: Response) => void;
    setRespuestaFase(
      () =>
        new Promise<Response>((resolver) => {
          terminarSondeo = resolver;
        }),
    );
    window.dispatchEvent(new Event("focus"));
    await vaciarPromesas();
    let confirmar!: (r: Response) => void;
    setRespuestaFase(
      () =>
        new Promise<Response>((resolver) => {
          confirmar = resolver;
        }),
    );
    setRespuestaMutacion(() => Response.json({ error: { code: "solo_lectura" } }, { status: 503 }));
    await expect(api("/api/v2/mutacion", { method: "POST" })).rejects.toMatchObject({
      codigo: "solo_lectura",
    });
    await vaciarPromesas();
    expect(contarLlamadasFase(pedir)).toBe(4);
    expect(screen.getByTestId("escritura").textContent).toBe("false");
    expect(screen.getByTestId("escritura-2").textContent).toBe("false");
    terminarSondeo(activa());
    await vaciarPromesas();
    expect(screen.getByTestId("solo-lectura").textContent).toBe("true");
    confirmar(Response.json({}));
    await vaciarPromesas();
    expect(screen.getByTestId("estado").textContent).toBe("error");
    expect(screen.getByTestId("escritura-2").textContent).toBe("false");
    setRespuestaFase(activa);
    window.dispatchEvent(new Event("focus"));
    await vaciarPromesas();
    expect(screen.getByTestId("escritura-2").textContent).toBe("true");
  });

  it("ante 503 base_no_disponible informa escrituraNativa=false y estado='error'", async () => {
    const { setRespuestaFase } = montarPrueba();
    setRespuestaFase(() =>
      Response.json(
        { error: { code: "base_no_disponible", message: "Base no disponible." } },
        { status: 503 },
      ),
    );
    await vaciarPromesas();
    expect(screen.getByTestId("estado").textContent).toBe("error");
    expect(screen.getByTestId("escritura").textContent).toBe("false");
    expect(screen.getByTestId("solo-lectura").textContent).toBe("true");
  });

  it("respuestas malformadas o incoherentes de fase no habilitan escritura", async () => {
    const casosInvalidos: unknown[] = [
      null,
      {},
      {
        escritura_nativa: "true",
        solo_lectura: false,
        ultimo_refresco: null,
        atrasado: false,
      },
      {
        escritura_nativa: true,
        solo_lectura: true,
        ultimo_refresco: null,
        atrasado: false,
      },
      {
        escritura_nativa: true,
        solo_lectura: false,
        ultimo_refresco: null,
        atrasado: true,
      },
      {
        escritura_nativa: true,
        solo_lectura: false,
        ultimo_refresco: "no-es-fecha",
        atrasado: false,
      },
    ];

    for (const cuerpo of casosInvalidos) {
      cleanup();
      const { setRespuestaFase } = montarPrueba();
      setRespuestaFase(() => Response.json(cuerpo));
      await vaciarPromesas();
      expect(screen.getByTestId("estado").textContent).toBe("error");
      expect(screen.getByTestId("escritura").textContent).toBe("false");
      expect(screen.getByTestId("solo-lectura").textContent).toBe("true");
    }
  });

  it("si hubo una respuesta buena con escritura_nativa=true y el siguiente refresco falla, la escritura se bloquea", async () => {
    const { setRespuestaFase } = montarPrueba();
    setRespuestaFase(() =>
      Response.json({
        escritura_nativa: true,
        solo_lectura: false,
        ultimo_refresco: "2026-12-16T10:42:00-06:00",
        atrasado: false,
      } satisfies RespuestaFase),
    );
    await vaciarPromesas();
    expect(screen.getByTestId("escritura").textContent).toBe("true");
    expect(screen.getByTestId("solo-lectura").textContent).toBe("false");

    setRespuestaFase(() =>
      Response.json(
        { error: { code: "base_no_disponible", message: "Base no disponible." } },
        { status: 503 },
      ),
    );
    await act(async () => {
      await vi.advanceTimersByTimeAsync(60_000);
    });

    expect(screen.getByTestId("estado").textContent).toBe("error");
    expect(screen.getByTestId("escritura").textContent).toBe("false");
    expect(screen.getByTestId("solo-lectura").textContent).toBe("true");
  });
});
