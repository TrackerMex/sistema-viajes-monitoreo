// @vitest-environment happy-dom
import { QueryClient, QueryClientProvider, useQuery } from "@tanstack/react-query";
import { act, cleanup, renderHook, waitFor } from "@testing-library/react";
import { type ReactNode } from "react";
import { afterEach, describe, expect, it, vi } from "vitest";

import { ErrorDeApi, type ClienteApi } from "../auth/api";
import { entreComillas, useOperacionPortal } from "./portal";

afterEach(cleanup);

const FASE_OK = {
  escritura_nativa: true,
  solo_lectura: false,
  atrasado: false,
  ultimo_refresco: null,
};

function conFase(
  peticion: ReturnType<typeof vi.fn>,
  fase: () => Promise<{ data: unknown }> = async () => ({ data: { ...FASE_OK } }),
): ClienteApi {
  return Object.assign(peticion, { GET: fase }) as unknown as ClienteApi;
}

function montar(peticion: ReturnType<typeof vi.fn>, fase?: () => Promise<{ data: unknown }>) {
  const cliente = new QueryClient({ defaultOptions: { queries: { retry: false } } });
  const api = conFase(peticion, fase);
  const { result } = renderHook(() => useOperacionPortal(api), {
    wrapper: ({ children }: { children: ReactNode }) => (
      <QueryClientProvider client={cliente}>{children}</QueryClientProvider>
    ),
  });
  return { result, cliente };
}

describe("R42 R66: envío del portal", () => {
  it("bloquea mientras la fase no confirma escritura y no llama a la API", async () => {
    const peticion = vi.fn(async () => ({}));
    const { result } = montar(peticion, () => new Promise(() => {}));
    expect(
      await result.current.enviar(
        "POST",
        "/api/v2/unidades",
        { economico: "101" },
        undefined,
        "Unidad guardada",
      ),
    ).toBe(false);
    expect(peticion).not.toHaveBeenCalled();
  });

  it("el alta lleva Idempotency-Key sin If-Match y la edición lleva ambos", async () => {
    const peticion = vi.fn(async (_ruta: string, _init: RequestInit) => ({}));
    const { result } = montar(peticion);
    await waitFor(() => expect(result.current.deshabilitado).toBe(false));
    await act(async () => {
      expect(
        await result.current.enviar(
          "POST",
          "/api/v2/operadores",
          { nombre: "Juan" },
          undefined,
          "Operador guardado",
        ),
      ).toBe(true);
      expect(
        await result.current.enviar(
          "PATCH",
          "/api/v2/operadores/3",
          { nombre: "Juan P." },
          "v3",
          "Operador guardado",
        ),
      ).toBe(true);
      expect(
        await result.current.enviar(
          "DELETE",
          "/api/v2/contactos/4",
          null,
          "v4",
          "Contacto quitado",
        ),
      ).toBe(true);
    });
    const cabecerasDe = (llamada: readonly [string, RequestInit] | undefined) =>
      llamada?.[1].headers as Record<string, string> | undefined;
    const [alta, cambio, baja] = peticion.mock.calls;
    expect(cabecerasDe(alta)?.["Idempotency-Key"]).toMatch(/^[0-9a-f-]{36}$/);
    expect(cabecerasDe(alta)?.["If-Match"]).toBeUndefined();
    expect(alta?.[1].body).toBe(JSON.stringify({ nombre: "Juan" }));
    expect(cabecerasDe(cambio)?.["If-Match"]).toBe('"v3"');
    expect(cabecerasDe(cambio)?.["Idempotency-Key"]).toMatch(/^[0-9a-f-]{36}$/);
    expect(baja?.[1].method).toBe("DELETE");
    expect(cabecerasDe(baja)?.["If-Match"]).toBe('"v4"');
    expect(baja?.[1].body).toBeUndefined();
  });

  it("R66: el DELETE va sin cuerpo ni Content-Type", async () => {
    const peticion = vi.fn(async (_ruta: string, _init: RequestInit) => ({}));
    const { result } = montar(peticion);
    await waitFor(() => expect(result.current.deshabilitado).toBe(false));
    await act(async () => {
      expect(
        await result.current.enviar(
          "DELETE",
          "/api/v2/contactos/4",
          null,
          "v4",
          "Contacto quitado",
        ),
      ).toBe(true);
    });
    const cabeceras = peticion.mock.calls[0]?.[1].headers as Record<string, string>;
    expect(peticion.mock.calls[0]?.[1].body).toBeUndefined();
    expect(cabeceras["Content-Type"]).toBeUndefined();
    expect(cabeceras["Idempotency-Key"]).toMatch(/^[0-9a-f-]{36}$/);
  });

  it("sin versión en PATCH o DELETE no envía nada", async () => {
    const peticion = vi.fn(async () => ({}));
    const { result } = montar(peticion);
    await waitFor(() => expect(result.current.deshabilitado).toBe(false));
    await act(async () => {
      expect(
        await result.current.enviar(
          "PATCH",
          "/api/v2/unidades/1",
          { placas: "X" },
          undefined,
          "Guardado",
        ),
      ).toBe(false);
    });
    expect(peticion).not.toHaveBeenCalled();
  });

  it("reintenta exactamente el mismo envío tras un fallo de red", async () => {
    const peticion = vi
      .fn()
      .mockRejectedValueOnce(new ErrorDeApi(0, "sin_conexion", "Sin respuesta"))
      .mockResolvedValueOnce({});
    const { result } = montar(peticion);
    await waitFor(() => expect(result.current.deshabilitado).toBe(false));
    const confirmar = vi.fn();
    await act(async () => {
      void result.current
        .enviar("PATCH", "/api/v2/unidades/9", { placas: "ABC" }, "v9", "Unidad guardada")
        .then(confirmar);
    });
    expect(confirmar).not.toHaveBeenCalled();
    expect(result.current.reintentar).not.toBeNull();
    await act(async () => {
      expect(await result.current.reintentar?.()).toBe(true);
    });
    expect(confirmar).toHaveBeenCalledExactlyOnceWith(true);
    expect(peticion).toHaveBeenCalledTimes(2);
    expect(peticion.mock.calls[0]?.[0]).toBe(peticion.mock.calls[1]?.[0]);
    expect(peticion.mock.calls[0]?.[1].body).toBe(peticion.mock.calls[1]?.[1].body);
    expect(peticion.mock.calls[0]?.[1].headers).toEqual(peticion.mock.calls[1]?.[1].headers);
  });

  it("cancelar durante el envío aborta la petición y libera la pantalla", async () => {
    const peticion = vi.fn(
      (_ruta: string, init?: RequestInit) =>
        new Promise((_resolver, rechazar) => {
          init?.signal?.addEventListener("abort", () =>
            rechazar(new DOMException("Abortado", "AbortError")),
          );
        }),
    );
    const { result } = montar(peticion as never);
    await waitFor(() => expect(result.current.deshabilitado).toBe(false));
    const confirmar = vi.fn();
    await act(async () => {
      void result.current
        .enviar("POST", "/api/v2/unidades", { economico: "101" }, undefined, "Unidad guardada")
        .then(confirmar);
    });
    expect(result.current.guardando).toBe(true);
    await act(async () => {
      result.current.cancelar();
    });
    await waitFor(() => expect(confirmar).toHaveBeenCalledExactlyOnceWith(false));
    expect(result.current.guardando).toBe(false);
    expect(result.current.reintentar).toBeNull();
  });

  it("cancelar con un reintento pendiente resuelve el envío original en falso", async () => {
    const peticion = vi.fn().mockRejectedValueOnce(new TypeError("Red caída"));
    const { result } = montar(peticion);
    await waitFor(() => expect(result.current.deshabilitado).toBe(false));
    const confirmar = vi.fn();
    await act(async () => {
      void result.current
        .enviar("DELETE", "/api/v2/contactos/2", null, "v2", "Contacto quitado")
        .then(confirmar);
    });
    expect(result.current.reintentar).not.toBeNull();
    await act(async () => {
      result.current.cancelar();
    });
    await waitFor(() => expect(confirmar).toHaveBeenCalledExactlyOnceWith(false));
    expect(result.current.reintentar).toBeNull();
  });

  it("R66 hallazgo 12: entreComillas cita una versión cruda y conserva una ya citada", () => {
    expect(entreComillas("v7")).toBe('"v7"');
    expect(entreComillas('"v7"')).toBe('"v7"');
  });

  it("R66 hallazgo 4: seguir editando descarta el intento, recarga y el siguiente envío usa una clave nueva", async () => {
    const peticion = vi
      .fn()
      .mockRejectedValueOnce(new TypeError("Red caída"))
      .mockResolvedValueOnce({});
    const cliente = new QueryClient({ defaultOptions: { queries: { retry: false } } });
    const api = conFase(peticion);
    let llamadas = 0;
    const { result } = renderHook(
      () => {
        useQuery({
          queryKey: ["portal-unidades", 1],
          queryFn: async () => {
            llamadas += 1;
            return [{ id: 1 }];
          },
          retry: false,
        });
        return useOperacionPortal(api);
      },
      {
        wrapper: ({ children }: { children: ReactNode }) => (
          <QueryClientProvider client={cliente}>{children}</QueryClientProvider>
        ),
      },
    );
    await waitFor(() => expect(llamadas).toBeGreaterThanOrEqual(1));
    await waitFor(() => expect(result.current.deshabilitado).toBe(false));
    const confirmar = vi.fn();
    await act(async () => {
      void result.current
        .enviar("PATCH", "/api/v2/unidades/9", { placas: "PRIMERO" }, "v9", "Unidad guardada")
        .then(confirmar);
    });
    expect(result.current.reintentoPendiente).toBe(true);
    const llamadasAntes = llamadas;
    await act(async () => {
      expect(await result.current.seguirEditando()).toBe(true);
    });
    expect(llamadas).toBeGreaterThan(llamadasAntes);
    expect(result.current.reintentoPendiente).toBe(false);
    await waitFor(() => expect(confirmar).toHaveBeenCalledExactlyOnceWith(false));
    await act(async () => {
      expect(
        await result.current.enviar(
          "PATCH",
          "/api/v2/unidades/9",
          { placas: "EDITADO-DESPUES" },
          "v9",
          "Unidad guardada",
        ),
      ).toBe(true);
    });
    const [primero, segundo] = peticion.mock.calls;
    expect(JSON.parse(primero?.[1].body as string)).toEqual({ placas: "PRIMERO" });
    expect(JSON.parse(segundo?.[1].body as string)).toEqual({ placas: "EDITADO-DESPUES" });
    expect(primero?.[1].headers["Idempotency-Key"]).not.toBe(
      segundo?.[1].headers["Idempotency-Key"],
    );
  });

  it("R66 hallazgo 4: si la recarga de seguir editando falla, los campos siguen bloqueados hasta que ande", async () => {
    const peticion = vi.fn().mockRejectedValueOnce(new TypeError("Red caída"));
    const cliente = new QueryClient({ defaultOptions: { queries: { retry: false } } });
    const api = conFase(peticion);
    let llamadas = 0;
    const recargaFalla = { valor: false };
    const { result } = renderHook(
      () => {
        useQuery({
          queryKey: ["portal-unidades", 1],
          queryFn: async () => {
            llamadas += 1;
            if (llamadas > 1 && recargaFalla.valor) throw new Error("recarga falló");
            return [{ id: 1 }];
          },
          retry: false,
        });
        return useOperacionPortal(api);
      },
      {
        wrapper: ({ children }: { children: ReactNode }) => (
          <QueryClientProvider client={cliente}>{children}</QueryClientProvider>
        ),
      },
    );
    await waitFor(() => expect(llamadas).toBeGreaterThanOrEqual(1));
    await waitFor(() => expect(result.current.deshabilitado).toBe(false));
    await act(async () => {
      void result.current.enviar(
        "PATCH",
        "/api/v2/unidades/9",
        { placas: "PRIMERO" },
        "v9",
        "Unidad guardada",
      );
    });
    expect(result.current.reintentoPendiente).toBe(true);
    recargaFalla.valor = true;
    await act(async () => {
      expect(await result.current.seguirEditando()).toBe(false);
    });
    expect(result.current.reintentoPendiente).toBe(true);
    expect(result.current.fallo?.mensaje).toMatch(/No se pudieron recargar los datos/);
    recargaFalla.valor = false;
    await act(async () => {
      expect(await result.current.seguirEditando()).toBe(true);
    });
    expect(result.current.reintentoPendiente).toBe(false);
  });

  it("un 409 de versión marca conflicto y actualizar solo lo limpia si la recarga funciona", async () => {
    const peticion = vi
      .fn()
      .mockRejectedValueOnce(new ErrorDeApi(409, "conflicto", "Alguien cambió estos datos."));
    const cliente = new QueryClient({ defaultOptions: { queries: { retry: false } } });
    const api = conFase(peticion);
    let llamadas = 0;
    const recargaFalla = { valor: false };
    const { result } = renderHook(
      () => {
        // Una consulta del portal activa para que actualizar() tenga qué recargar.
        useQuery({
          queryKey: ["portal-unidades", 1],
          queryFn: async () => {
            llamadas += 1;
            if (llamadas > 1 && recargaFalla.valor) throw new Error("recarga falló");
            return [{ id: 1 }];
          },
          retry: false,
        });
        return useOperacionPortal(api);
      },
      {
        wrapper: ({ children }: { children: ReactNode }) => (
          <QueryClientProvider client={cliente}>{children}</QueryClientProvider>
        ),
      },
    );
    await waitFor(() => expect(llamadas).toBeGreaterThanOrEqual(1));
    recargaFalla.valor = true;
    await waitFor(() => expect(result.current.deshabilitado).toBe(false));
    await act(async () => {
      expect(
        await result.current.enviar(
          "PATCH",
          "/api/v2/unidades/1",
          { placas: "X" },
          "v1",
          "Guardado",
        ),
      ).toBe(false);
    });
    expect(result.current.conflicto).toBe(true);
    expect(result.current.reintentar).toBeNull();
    await act(async () => {
      expect(await result.current.actualizar()).toBe(false);
    });
    expect(result.current.conflicto).toBe(true);
    // La segunda recarga ya funciona.
    recargaFalla.valor = false;
    await act(async () => {
      expect(await result.current.actualizar()).toBe(true);
    });
    expect(result.current.conflicto).toBe(false);
  });

  it("un 409 de negocio conserva su código para el campo y no ofrece reintento", async () => {
    const peticion = vi
      .fn()
      .mockRejectedValueOnce(
        new ErrorDeApi(409, "operador_repetido", "Ya hay un operador con ese nombre."),
      );
    const { result } = montar(peticion);
    await waitFor(() => expect(result.current.deshabilitado).toBe(false));
    await act(async () => {
      expect(
        await result.current.enviar(
          "POST",
          "/api/v2/operadores",
          { nombre: "Juan" },
          undefined,
          "Guardado",
        ),
      ).toBe(false);
    });
    expect(result.current.conflicto).toBe(false);
    expect(result.current.reintentar).toBeNull();
    expect(result.current.fallo?.codigo).toBe("operador_repetido");
    expect(result.current.fallo?.mensaje).toContain("Ya hay un operador");
  });

  it("un 503 solo_lectura es definitivo y no se reintenta a ciegas", async () => {
    const peticion = vi
      .fn()
      .mockRejectedValueOnce(
        new ErrorDeApi(503, "solo_lectura", "La aplicación está en modo de solo lectura."),
      );
    const { result } = montar(peticion);
    await waitFor(() => expect(result.current.deshabilitado).toBe(false));
    await act(async () => {
      expect(
        await result.current.enviar(
          "POST",
          "/api/v2/unidades",
          { economico: "1" },
          undefined,
          "Guardado",
        ),
      ).toBe(false);
    });
    expect(result.current.fallo?.codigo).toBe("solo_lectura");
    expect(result.current.reintentar).toBeNull();
  });
});
