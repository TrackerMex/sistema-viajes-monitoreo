// @vitest-environment happy-dom
// migracion-administracion, R20, R21 y R22: las rutas de Administración
// reservan espacio mientras cargan, muestran el vacío y la solo lectura, y
// ofrecen Reintentar ante un error de consulta.
import { QueryClient, QueryClientProvider } from "@tanstack/react-query";
import { act, cleanup, fireEvent, screen, waitFor, within } from "@testing-library/react";
import { afterEach, describe, expect, it, vi } from "vitest";

import type { ClienteApi } from "../../auth/api";
import { montarConRouter } from "../prueba/router";
import { VistaClientesAdmin } from "../../../routes/_monitoreo/admin/clientes";
import { VistaResumenAdmin } from "../../../routes/_monitoreo/admin/index";

afterEach(cleanup);

const VERSION = "a".repeat(64);

function crearApi(
  datos: Record<string, unknown>,
  opciones: { escritura?: boolean; tardar?: boolean } = {},
): ClienteApi {
  const peticion = vi.fn(async (ruta: string) => {
    if (opciones.tardar) return new Promise(() => {});
    const dato = datos[ruta];
    if (dato instanceof Error) throw dato;
    return dato;
  });
  return Object.assign(peticion, {
    GET: async () => ({
      data: {
        escritura_nativa: opciones.escritura ?? true,
        solo_lectura: !(opciones.escritura ?? true),
        atrasado: false,
        ultimo_refresco: null,
      },
    }),
  }) as unknown as ClienteApi;
}

describe("R20 R22: VistaResumenAdmin", () => {
  it("mientras carga muestra «Cargando administración…» con la región ocupada, sin vacíos anticipados", async () => {
    const api = crearApi({}, { tardar: true });
    const queryClient = new QueryClient({ defaultOptions: { queries: { retry: false } } });
    await montarConRouter(() => (
      <QueryClientProvider client={queryClient}>
        <VistaResumenAdmin api={api} />
      </QueryClientProvider>
    ));
    const texto = await screen.findByText("Cargando administración…");
    expect(texto.closest('[aria-busy="true"]')).toBeTruthy();
    expect(screen.queryByText("Aún no hay clientes recientes.")).toBeNull();
    queryClient.clear();
  });

  it("con éxito muestra los totales del resumen", async () => {
    const api = crearApi({
      "/api/v2/admin/resumen": {
        clientes_activos: 2,
        usuarios_activos: 3,
        unidades_activas: 4,
        despachos_hoy: 5,
        clientes_recientes: [],
        usuarios_recientes: [],
        escritura_nativa: true,
      },
    });
    const queryClient = new QueryClient({ defaultOptions: { queries: { retry: false } } });
    await montarConRouter(() => (
      <QueryClientProvider client={queryClient}>
        <VistaResumenAdmin api={api} />
      </QueryClientProvider>
    ));
    expect(await screen.findByText("Clientes activos")).toBeTruthy();
    expect(screen.getByText("Aún no hay clientes recientes.")).toBeTruthy();
  });

  it("R22: ante un fallo ofrece «Reintentar» y recupera la consulta", async () => {
    const peticion = vi.fn().mockRejectedValueOnce(new Error("Red caída")).mockResolvedValue({
      clientes_activos: 1,
      usuarios_activos: 1,
      unidades_activas: 1,
      despachos_hoy: 1,
      clientes_recientes: [],
      usuarios_recientes: [],
      escritura_nativa: true,
    });
    const api = Object.assign(peticion, {
      GET: async () => ({
        data: {
          escritura_nativa: true,
          solo_lectura: false,
          atrasado: false,
          ultimo_refresco: null,
        },
      }),
    }) as unknown as ClienteApi;
    const queryClient = new QueryClient({ defaultOptions: { queries: { retry: false } } });
    await montarConRouter(() => (
      <QueryClientProvider client={queryClient}>
        <VistaResumenAdmin api={api} />
      </QueryClientProvider>
    ));
    fireEvent.click(await screen.findByRole("button", { name: "Reintentar" }));
    expect(await screen.findByText("Clientes activos")).toBeTruthy();
    await waitFor(() => expect(peticion).toHaveBeenCalledTimes(2));
  });

  it("R22: con datos, un error de recarga conserva el resumen y muestra el error aparte con «Reintentar»", async () => {
    const resumen = {
      clientes_activos: 2,
      usuarios_activos: 3,
      unidades_activas: 4,
      despachos_hoy: 5,
      clientes_recientes: [],
      usuarios_recientes: [],
      escritura_nativa: true,
    };
    const peticion = vi
      .fn()
      .mockResolvedValueOnce(resumen)
      .mockRejectedValueOnce(new Error("Red caída"))
      .mockResolvedValueOnce(resumen);
    const api = Object.assign(peticion, {
      GET: async () => ({
        data: {
          escritura_nativa: true,
          solo_lectura: false,
          atrasado: false,
          ultimo_refresco: null,
        },
      }),
    }) as unknown as ClienteApi;
    const queryClient = new QueryClient({ defaultOptions: { queries: { retry: false } } });
    await montarConRouter(() => (
      <QueryClientProvider client={queryClient}>
        <VistaResumenAdmin api={api} />
      </QueryClientProvider>
    ));
    expect(await screen.findByText("Clientes activos")).toBeTruthy();

    await act(async () => {
      await queryClient.invalidateQueries({ queryKey: ["admin", "resumen"] });
    });

    // Los datos siguen visibles y el error va aparte, con su «Reintentar».
    expect(screen.getByText("Clientes activos")).toBeTruthy();
    expect(await screen.findByText(/No se pudo cargar el resumen\./)).toBeTruthy();
    fireEvent.click(screen.getByRole("button", { name: "Reintentar" }));
    await waitFor(() => expect(screen.queryByText(/No se pudo cargar el resumen\./)).toBeNull());
    expect(screen.getByText("Clientes activos")).toBeTruthy();
  });
});

describe("R21: VistaClientesAdmin", () => {
  it("en solo lectura muestra el catálogo sin acciones de escritura", async () => {
    const api = crearApi(
      {
        "/api/v2/admin/clientes": {
          clientes: [
            {
              id: 7,
              nombre: "Transportes del Norte",
              slug: "transportes-del-norte",
              activo: true,
              created_at: "2026-12-15T08:00:00-06:00",
              unidades_activas: 0,
              usuarios_asignados: 0,
              version: VERSION,
            },
          ],
          escritura_nativa: false,
        },
      },
      { escritura: false },
    );
    const queryClient = new QueryClient({ defaultOptions: { queries: { retry: false } } });
    await montarConRouter(() => (
      <QueryClientProvider client={queryClient}>
        <VistaClientesAdmin api={api} />
      </QueryClientProvider>
    ));
    expect(await screen.findByText("Transportes del Norte")).toBeTruthy();
    expect(screen.queryByRole("button", { name: "Agregar cliente" })).toBeNull();
    expect(screen.queryByRole("button", { name: "Renombrar" })).toBeNull();
  });

  it("R22: con datos y el diálogo abierto, un error de recarga conserva catálogo y captura y muestra el error aparte", async () => {
    const lista = {
      clientes: [
        {
          id: 7,
          nombre: "Transportes del Norte",
          slug: "transportes-del-norte",
          activo: true,
          created_at: "2026-12-15T08:00:00-06:00",
          unidades_activas: 0,
          usuarios_asignados: 0,
          version: VERSION,
        },
      ],
      escritura_nativa: true,
    };
    const peticion = vi
      .fn()
      .mockResolvedValueOnce(lista)
      .mockRejectedValueOnce(new Error("Red caída"))
      .mockResolvedValueOnce(lista);
    const api = Object.assign(peticion, {
      GET: async () => ({
        data: {
          escritura_nativa: true,
          solo_lectura: false,
          atrasado: false,
          ultimo_refresco: null,
        },
      }),
    }) as unknown as ClienteApi;
    const queryClient = new QueryClient({ defaultOptions: { queries: { retry: false } } });
    await montarConRouter(() => (
      <QueryClientProvider client={queryClient}>
        <VistaClientesAdmin api={api} />
      </QueryClientProvider>
    ));
    expect(await screen.findByText("Transportes del Norte")).toBeTruthy();

    fireEvent.click(screen.getByRole("button", { name: "Renombrar" }));
    const dialogo = within(await screen.findByRole("dialog"));
    const campo = dialogo.getByLabelText(/Nuevo nombre del cliente/) as HTMLInputElement;
    fireEvent.change(campo, { target: { value: "Transportes del Norte SA" } });

    await act(async () => {
      await queryClient.invalidateQueries({ queryKey: ["admin", "clientes"] });
    });

    expect(await screen.findByText(/No se pudo cargar el catálogo de clientes\./)).toBeTruthy();
    expect(screen.getByText("Transportes del Norte")).toBeTruthy();
    expect((dialogo.getByLabelText(/Nuevo nombre del cliente/) as HTMLInputElement).value).toBe(
      "Transportes del Norte SA",
    );

    // Con el modal abierto el fondo queda inerte: se cierra el diálogo y
    // el «Reintentar» del error aparte vuelve a ser operable.
    fireEvent.click(dialogo.getByRole("button", { name: "Cancelar" }));
    await waitFor(() => expect(screen.queryByRole("dialog")).toBeNull());
    fireEvent.click(screen.getByRole("button", { name: "Reintentar" }));
    await waitFor(() =>
      expect(screen.queryByText(/No se pudo cargar el catálogo de clientes\./)).toBeNull(),
    );
    expect(screen.getByText("Transportes del Norte")).toBeTruthy();
  });
});
