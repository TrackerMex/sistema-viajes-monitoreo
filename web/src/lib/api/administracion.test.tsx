// @vitest-environment happy-dom
// migracion-administracion, R17, R19, R22 y R23: el envío de administración
// confirma solo con éxito, conserva la captura ante 412/409/red, reintenta
// con la misma clave y bloquea el doble envío.
import { QueryClient, QueryClientProvider, useQuery } from "@tanstack/react-query";
import {
  act,
  cleanup,
  fireEvent,
  render,
  renderHook,
  screen,
  waitFor,
} from "@testing-library/react";
import type { ReactNode } from "react";
import { afterEach, describe, expect, it, vi } from "vitest";

import { ErrorDeApi, type ClienteApi } from "../auth/api";
import { useDenegacionAdmin, useOperacionAdmin, type UsoOperacionAdmin } from "./administracion";

afterEach(cleanup);

function conFase(peticion: ReturnType<typeof vi.fn>, escritura = true): ClienteApi {
  return Object.assign(peticion, {
    GET: async () => ({
      data: {
        escritura_nativa: escritura,
        solo_lectura: !escritura,
        atrasado: false,
        ultimo_refresco: null,
      },
    }),
  }) as unknown as ClienteApi;
}

type LlamadaApi = [string, { method: string; headers: Record<string, string>; body: string }];

function llamadas(peticion: ReturnType<typeof vi.fn>): LlamadaApi[] {
  return peticion.mock.calls as unknown as LlamadaApi[];
}

function envolver(cliente: QueryClient) {
  return function ({ children }: { children: ReactNode }) {
    return <QueryClientProvider client={cliente}>{children}</QueryClientProvider>;
  };
}

function montarProbe(api: ClienteApi, cliente: QueryClient) {
  let actual: UsoOperacionAdmin | null = null;
  function Probe() {
    actual = useOperacionAdmin(api);
    return <>{actual.aviso}</>;
  }
  render(
    <QueryClientProvider client={cliente}>
      <Probe />
    </QueryClientProvider>,
  );
  return () => actual!;
}

/** Probe con una consulta admin activa, para probar el refresco tras guardar. */
function montarProbeConConsulta(
  api: ClienteApi,
  cliente: QueryClient,
  consultarClientes: () => Promise<unknown>,
) {
  let actual: UsoOperacionAdmin | null = null;
  function Probe() {
    actual = useOperacionAdmin(api);
    useQuery({ queryKey: ["admin", "clientes"], queryFn: consultarClientes, retry: false });
    return <>{actual.aviso}</>;
  }
  render(
    <QueryClientProvider client={cliente}>
      <Probe />
    </QueryClientProvider>,
  );
  return () => actual!;
}

describe("R22 R23: useOperacionAdmin", () => {
  it("R5 R17 R23: crear es POST con Idempotency-Key, confirma solo con éxito e invalida solo admin", async () => {
    const peticion = vi.fn(async () => ({ id: 7, nombre: "Bajío" }));
    const api = conFase(peticion);
    const cliente = new QueryClient();
    const invalidar = vi.spyOn(cliente, "invalidateQueries");
    const { result } = renderHook(() => useOperacionAdmin(api), { wrapper: envolver(cliente) });
    await waitFor(() => expect(result.current.deshabilitado).toBe(false));

    const ok = await result.current.crear(
      "/api/v2/admin/clientes",
      { nombre: "Bajío" },
      "Cliente guardado. Consulta el cambio en Clientes.",
    );

    expect(ok).toBe(true);
    expect(peticion).toHaveBeenCalledTimes(1);
    const [ruta, opciones] = llamadas(peticion)[0]!;
    expect(ruta).toBe("/api/v2/admin/clientes");
    expect(opciones.method).toBe("POST");
    expect(opciones.headers["Idempotency-Key"]).toMatch(
      /^[0-9a-f]{8}-[0-9a-f]{4}-[0-9a-f]{4}-[0-9a-f]{4}-[0-9a-f]{12}$/i,
    );
    expect(opciones.headers["If-Match"]).toBeUndefined();
    expect(JSON.parse(opciones.body)).toEqual({ nombre: "Bajío" });
    const llamada = invalidar.mock.calls.at(-1)?.[0] as unknown as {
      predicate: (q: { queryKey: unknown[] }) => boolean;
    };
    expect(llamada.predicate({ queryKey: ["admin", "clientes"] })).toBe(true);
    expect(llamada.predicate({ queryKey: ["admin", "resumen"] })).toBe(true);
    expect(llamada.predicate({ queryKey: ["viajes"] })).toBe(false);
    expect(llamada.predicate({ queryKey: ["fase"] })).toBe(false);
    expect(llamada.predicate({ queryKey: ["sesion"] })).toBe(false);
  });

  it("R6 R22: editar es PATCH y reemplazar es PUT, ambos con If-Match entre comillas", async () => {
    const peticion = vi.fn(async () => ({ id: 7 }));
    const api = conFase(peticion);
    const cliente = new QueryClient();
    const { result } = renderHook(() => useOperacionAdmin(api), { wrapper: envolver(cliente) });
    await waitFor(() => expect(result.current.deshabilitado).toBe(false));

    expect(
      await result.current.editar(
        "/api/v2/admin/clientes/7",
        "v-1",
        { nombre: "Bajío Norte" },
        "Cliente guardado. Consulta el cambio en Clientes.",
      ),
    ).toBe(true);
    expect(
      await result.current.reemplazar(
        "/api/v2/admin/usuarios/3/clientes",
        "v-2",
        { cliente_ids: [7] },
        "Usuario guardado en Usuarios. Su acceso está pendiente de vinculación.",
      ),
    ).toBe(true);

    const [rutaEditar, opcionesEditar] = llamadas(peticion)[0]!;
    expect(rutaEditar).toBe("/api/v2/admin/clientes/7");
    expect(opcionesEditar.method).toBe("PATCH");
    expect(opcionesEditar.headers["If-Match"]).toBe('"v-1"');
    const [rutaReemplazar, opcionesReemplazar] = llamadas(peticion)[1]!;
    expect(rutaReemplazar).toBe("/api/v2/admin/usuarios/3/clientes");
    expect(opcionesReemplazar.method).toBe("PUT");
    expect(opcionesReemplazar.headers["If-Match"]).toBe('"v-2"');
  });

  it("R22: 412 muestra el aviso de ficha cambiada, conserva el envío bloqueado y Recargar lo libera", async () => {
    const peticion = vi
      .fn()
      .mockRejectedValueOnce(
        new ErrorDeApi(
          412,
          "ficha_actualizada",
          "Esta ficha cambió. Vuelve a cargarla antes de guardar.",
        ),
      )
      .mockResolvedValue({ id: 7 });
    const api = conFase(peticion);
    const cliente = new QueryClient();
    const actual = montarProbe(api, cliente);
    await waitFor(() => expect(actual().deshabilitado).toBe(false));

    let ok: boolean | undefined;
    await act(async () => {
      ok = await actual().editar(
        "/api/v2/admin/clientes/7",
        "v-vieja",
        { nombre: "Captura conservada" },
        "Cliente guardado. Consulta el cambio en Clientes.",
      );
    });

    expect(ok).toBe(false);
    expect(
      await screen.findByText("Esta ficha cambió. Vuelve a cargarla antes de guardar."),
    ).toBeTruthy();
    expect(actual().deshabilitado).toBe(true);
    // Sin recargar, guardar de nuevo no repite el envío.
    await act(async () => {
      expect(
        await actual().editar("/api/v2/admin/clientes/7", "v-vieja", { nombre: "Otra" }, "x"),
      ).toBe(false);
    });
    expect(peticion).toHaveBeenCalledTimes(1);

    fireEvent.click(screen.getByRole("button", { name: "Recargar" }));
    await waitFor(() => expect(actual().deshabilitado).toBe(false));
    expect(screen.queryByText("Esta ficha cambió. Vuelve a cargarla antes de guardar.")).toBeNull();
  });

  it("R22: 409 muestra el mensaje de la API, permite corregir y el nuevo intento usa otra clave", async () => {
    const peticion = vi
      .fn()
      .mockRejectedValueOnce(
        new ErrorDeApi(409, "cliente_ya_existe", "Ya existe un cliente con ese nombre."),
      )
      .mockResolvedValue({ id: 8 });
    const api = conFase(peticion);
    const cliente = new QueryClient();
    const actual = montarProbe(api, cliente);
    await waitFor(() => expect(actual().deshabilitado).toBe(false));

    let ok: boolean | undefined;
    await act(async () => {
      ok = await actual().crear("/api/v2/admin/clientes", { nombre: "Bajío" }, "Cliente guardado.");
    });

    expect(ok).toBe(false);
    expect(await screen.findByText("Ya existe un cliente con ese nombre.")).toBeTruthy();
    expect(screen.queryByRole("button", { name: "Recargar" })).toBeNull();
    expect(actual().deshabilitado).toBe(false);

    await act(async () => {
      ok = await actual().crear(
        "/api/v2/admin/clientes",
        { nombre: "Bajío Norte" },
        "Cliente guardado.",
      );
    });
    expect(ok).toBe(true);
    expect(peticion).toHaveBeenCalledTimes(2);
    expect(llamadas(peticion)[0]?.[1].headers["Idempotency-Key"]).not.toBe(
      llamadas(peticion)[1]?.[1].headers["Idempotency-Key"],
    );
  });

  it("R22 R23: red caída o 5xx conserva la promesa, bloquea el doble envío y Reintentar repite el mismo envío y la misma clave", async () => {
    const peticion = vi
      .fn()
      .mockRejectedValueOnce(new ErrorDeApi(503, "base_no_disponible", "Base no disponible."))
      .mockResolvedValue({ id: 9 });
    const api = conFase(peticion);
    const cliente = new QueryClient();
    const actual = montarProbe(api, cliente);
    await waitFor(() => expect(actual().deshabilitado).toBe(false));

    const confirmar = vi.fn();
    await act(async () => {
      void actual()
        .crear("/api/v2/admin/clientes", { nombre: "Bajío" }, "Cliente guardado.")
        .then(confirmar);
    });
    await screen.findByRole("button", { name: "Reintentar" });
    expect(confirmar).not.toHaveBeenCalled();

    await act(async () => {
      expect(await actual().crear("/api/v2/admin/clientes", { nombre: "Otro" }, "x")).toBe(false);
    });
    expect(peticion).toHaveBeenCalledTimes(1);

    fireEvent.click(screen.getByRole("button", { name: "Reintentar" }));
    await waitFor(() => expect(confirmar).toHaveBeenCalledWith(true));
    expect(peticion).toHaveBeenCalledTimes(2);
    expect(peticion.mock.calls[1]).toEqual(peticion.mock.calls[0]);
    expect(actual().deshabilitado).toBe(false);
  });

  it("R17: en solo lectura deshabilita y no envía nada", async () => {
    const peticion = vi.fn(async () => ({ id: 1 }));
    const api = conFase(peticion, false);
    const cliente = new QueryClient();
    const { result } = renderHook(() => useOperacionAdmin(api), { wrapper: envolver(cliente) });
    await waitFor(() => expect(result.current.deshabilitado).toBe(true));

    expect(await result.current.crear("/api/v2/admin/clientes", { nombre: "Bajío" }, "x")).toBe(
      false,
    );
    expect(peticion).not.toHaveBeenCalled();
  });

  it("R19: un 403 de la API retira las consultas admin de la caché", async () => {
    const peticion = vi.fn(async () => {
      throw new ErrorDeApi(403, "sin_permiso", "Sin permiso.");
    });
    const api = conFase(peticion);
    const cliente = new QueryClient();
    cliente.setQueryData(["admin", "clientes"], { clientes: [] });
    const { result } = renderHook(() => useOperacionAdmin(api), { wrapper: envolver(cliente) });
    await waitFor(() => expect(result.current.deshabilitado).toBe(false));

    expect(
      await result.current.editar(
        "/api/v2/admin/clientes/7",
        "v-1",
        { activo: false },
        "Cliente guardado.",
      ),
    ).toBe(false);
    expect(cliente.getQueryData(["admin", "clientes"])).toBeUndefined();
  });

  it("R22: si el refresco tras guardar falla, muestra «Cambio guardado. No se pudo actualizar la consulta.»", async () => {
    const peticion = vi.fn(async () => ({ id: 9 }));
    const api = conFase(peticion);
    const cliente = new QueryClient({ defaultOptions: { queries: { retry: false } } });
    const consultarClientes = vi
      .fn()
      .mockResolvedValueOnce({ clientes: [], escritura_nativa: true })
      .mockRejectedValueOnce(new Error("Red caída"));
    const actual = montarProbeConConsulta(api, cliente, consultarClientes);
    await waitFor(() => expect(actual().deshabilitado).toBe(false));
    await waitFor(() => expect(consultarClientes).toHaveBeenCalledTimes(1));

    let ok: boolean | undefined;
    await act(async () => {
      ok = await actual().crear(
        "/api/v2/admin/clientes",
        { nombre: "Bajío" },
        "Cliente guardado. Consulta el cambio en Clientes.",
      );
    });

    expect(ok).toBe(true);
    expect(
      await screen.findByText("Cambio guardado. No se pudo actualizar la consulta."),
    ).toBeTruthy();
  });

  it("R22: si «Recargar» falla conserva el bloqueo y muestra el error; al recargar bien, desbloquea", async () => {
    const peticion = vi.fn(async () => {
      throw new ErrorDeApi(
        412,
        "ficha_actualizada",
        "Esta ficha cambió. Vuelve a cargarla antes de guardar.",
      );
    });
    const api = conFase(peticion);
    const cliente = new QueryClient({ defaultOptions: { queries: { retry: false } } });
    const consultarClientes = vi
      .fn()
      .mockResolvedValueOnce({ clientes: [], escritura_nativa: true })
      .mockRejectedValueOnce(new Error("Red caída"))
      .mockResolvedValueOnce({ clientes: [], escritura_nativa: true });
    const actual = montarProbeConConsulta(api, cliente, consultarClientes);
    await waitFor(() => expect(actual().deshabilitado).toBe(false));
    await act(async () => {
      expect(
        await actual().editar(
          "/api/v2/admin/clientes/7",
          "v-vieja",
          { nombre: "Captura" },
          "Cliente guardado.",
        ),
      ).toBe(false);
    });
    expect(actual().deshabilitado).toBe(true);

    fireEvent.click(await screen.findByRole("button", { name: "Recargar" }));
    expect(await screen.findByText(/No se pudo recargar la ficha/)).toBeTruthy();
    expect(actual().deshabilitado).toBe(true);

    fireEvent.click(screen.getByRole("button", { name: "Recargar" }));
    await waitFor(() => expect(actual().deshabilitado).toBe(false));
    expect(screen.queryByText(/No se pudo recargar la ficha/)).toBeNull();
  });
});

describe("R19: useDenegacionAdmin", () => {
  it("ante un 403 de una consulta admin retira la caché admin y marca la denegación", async () => {
    const cliente = new QueryClient({ defaultOptions: { queries: { retry: false } } });
    const { result } = renderHook(() => useDenegacionAdmin(), { wrapper: envolver(cliente) });

    await expect(
      cliente.fetchQuery({
        queryKey: ["admin", "clientes"],
        queryFn: async () => {
          throw new ErrorDeApi(403, "sin_permiso", "Sin permiso.");
        },
      }),
    ).rejects.toThrowError("Sin permiso.");

    await waitFor(() => expect(result.current).toBe(true));
    expect(cliente.getQueryCache().findAll({ queryKey: ["admin"] })).toEqual([]);
  });

  it("un 403 doble_factor_requerido no marca denegación de rol ni retira la caché", async () => {
    const cliente = new QueryClient({ defaultOptions: { queries: { retry: false } } });
    const { result } = renderHook(() => useDenegacionAdmin(), { wrapper: envolver(cliente) });

    await expect(
      cliente.fetchQuery({
        queryKey: ["admin", "clientes"],
        queryFn: async () => {
          throw new ErrorDeApi(403, "doble_factor_requerido", "Falta el segundo factor.");
        },
      }),
    ).rejects.toThrowError("Falta el segundo factor.");

    // El manejo común de la sesión (doble-factor) actúa; aquí no hay denegación.
    expect(result.current).toBe(false);
    expect(cliente.getQueryCache().findAll({ queryKey: ["admin"] })).toHaveLength(1);
  });
});
