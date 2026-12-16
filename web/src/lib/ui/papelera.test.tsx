// @vitest-environment happy-dom
// migracion-escritura-monitoreo, R23, R24, R33, R35, R37: lista de papelera,
// estado vacío, error con reintentar, bloqueo y restauración confirmada.
import { QueryClient, QueryClientProvider } from "@tanstack/react-query";
import { cleanup, fireEvent, screen, waitFor, within } from "@testing-library/react";
import { afterEach, describe, expect, it, vi } from "vitest";

import { VistaPapelera } from "../../routes/_monitoreo/papelera";
import type { ClienteApi } from "../auth/api";
import { montarConRouter } from "./prueba/router";

const mockOperacion = {
  enviar: vi.fn(async () => true),
  guardando: false,
  aviso: null as React.ReactNode,
  deshabilitado: false,
};

vi.mock("../api/operacion", () => ({
  useOperacion: () => mockOperacion,
}));

afterEach(() => {
  cleanup();
  mockOperacion.enviar.mockReset();
  mockOperacion.enviar.mockResolvedValue(true);
  mockOperacion.guardando = false;
  mockOperacion.aviso = null;
  mockOperacion.deshabilitado = false;
});

function crearApi(respuesta: () => Promise<unknown>): ClienteApi {
  return { GET: vi.fn(async () => ({ data: await respuesta() })) } as unknown as ClienteApi;
}

describe("R23, R24, R33, R35: VistaPapelera", () => {
  it("R36 R44: pide la página tipada y reserva espacio durante la consulta", async () => {
    const api = crearApi(() => new Promise(() => {}));
    const queryClient = new QueryClient({ defaultOptions: { queries: { retry: false } } });
    await montarConRouter(() => (
      <QueryClientProvider client={queryClient}>
        <VistaPapelera api={api} />
      </QueryClientProvider>
    ));
    expect(api.GET).toHaveBeenCalledWith(
      "/api/v2/papelera",
      expect.objectContaining({
        params: { query: { pagina: 1, limite: 25 } },
      }),
    );
    expect(screen.getByText("Cargando la papelera").closest('[aria-busy="true"]')).toBeTruthy();
    queryClient.clear();
  });

  it("R35: muestra «La papelera está vacía.» y «Volver a Viajes» cuando no hay elementos", async () => {
    const api = crearApi(async () => ({
      pagina: 1,
      limite: 25,
      total: 0,
      elementos: [],
    }));
    const queryClient = new QueryClient({ defaultOptions: { queries: { retry: false } } });

    await montarConRouter(() => (
      <QueryClientProvider client={queryClient}>
        <VistaPapelera api={api} />
      </QueryClientProvider>
    ));

    expect(await screen.findByText("La papelera está vacía.")).toBeTruthy();
    expect(screen.getByRole("link", { name: "Volver a Viajes" }).getAttribute("href")).toBe(
      "/viajes",
    );
  });

  it("R23: un viaje importado muestra el total de tramos aunque falte el conjunto restaurable", async () => {
    const api = crearApi(async () => ({
      pagina: 1,
      limite: 25,
      total: 1,
      elementos: [
        {
          operacion: "viaje-203",
          version: "v-3",
          viaje_id: 203,
          entidad: "viaje",
          id: 203,
          folio: "TN-0003",
          cliente: "Transportes del Norte",
          economico: "TN-101",
          estado: "en_curso",
          total_tramos: 3,
          eliminado_at: "2026-12-16T10:00:00-06:00",
          tramos: [],
          despachos: [],
          puede_restaurar: false,
          bloqueo: "Requiere revisión",
        },
      ],
    }));
    const queryClient = new QueryClient();
    await montarConRouter(() => (
      <QueryClientProvider client={queryClient}>
        <VistaPapelera api={api} />
      </QueryClientProvider>
    ));
    const viaje = within(await screen.findByRole("article"));
    expect(viaje.getByText("Requiere revisión")).toBeTruthy();
    expect(viaje.queryByRole("button", { name: "Restaurar" })).toBeNull();
    expect(viaje.getByText("3 tramos")).toBeTruthy();
    expect(viaje.queryByText(/0 despachos/)).toBeNull();
  });

  it("R23 R24 R37: tras actualizar usa la versión vigente, lista elementos, muestra bloqueo si no puede restaurar y confirma restauración por conjunto", async () => {
    let version = "v-1";
    const api = crearApi(async () => ({
      pagina: 1,
      limite: 25,
      total: 2,
      elementos: [
        {
          operacion: "op-1",
          version,
          viaje_id: 101,
          entidad: "viaje",
          id: 101,
          folio: "TN-48291",
          cliente: "Transportes del Norte",
          economico: "TN-101",
          estado: "en_curso",
          tramo_numero: null,
          total_tramos: 2,
          eliminado_por: "Admin",
          eliminado_at: "2026-12-16T10:00:00-06:00",
          eliminado_motivo: "Duplicado",
          tramos: [1001, 1002],
          despachos: version === "v-1" ? [501] : [501, 502],
          puede_restaurar: true,
          bloqueo: null,
        },
        {
          operacion: "op-2",
          version: "v-2",
          viaje_id: 102,
          entidad: "tramo",
          id: 1003,
          folio: "LB-31077",
          cliente: "Logística Bajío",
          economico: "LB-10",
          estado: "completado",
          tramo_numero: 2,
          total_tramos: 2,
          eliminado_por: "GEO-01",
          eliminado_at: "2026-12-16T09:30:00-06:00",
          eliminado_motivo: "Error de captura",
          tramos: [1003],
          despachos: [],
          puede_restaurar: false,
          bloqueo: "Existe otro viaje activo con el mismo folio.",
        },
      ],
    }));
    const queryClient = new QueryClient({ defaultOptions: { queries: { retry: false } } });

    await montarConRouter(() => (
      <QueryClientProvider client={queryClient}>
        <VistaPapelera api={api} />
      </QueryClientProvider>
    ));

    expect(await screen.findByText("TN-48291")).toBeTruthy();
    expect(screen.getByText("Existe otro viaje activo con el mismo folio.")).toBeTruthy();

    const botonesRestaurar = screen.getAllByRole("button", { name: "Restaurar" });
    expect(botonesRestaurar).toHaveLength(1);

    fireEvent.click(botonesRestaurar[0]!);
    const dialogo = await screen.findByRole("dialog");
    expect(within(dialogo).getByText(/TN-48291/)).toBeTruthy();
    expect(within(dialogo).getByText(/2 tramos/)).toBeTruthy();
    expect(within(dialogo).getByText(/1 despacho/)).toBeTruthy();

    version = "v-actual";
    await queryClient.invalidateQueries({ queryKey: ["papelera"] });
    await within(dialogo).findByText(/2 despachos/);
    fireEvent.click(within(dialogo).getByRole("button", { name: "Confirmar restauración" }));

    await waitFor(() => {
      expect(mockOperacion.enviar).toHaveBeenCalledWith(
        "POST",
        "/api/v2/papelera/op-1/restauraciones",
        "v-actual",
        { operacion: "op-1" },
        "Elemento restaurado desde la papelera.",
      );
    });
  });

  it("R37: muestra «No se pudo cargar la lista.» y botón Reintentar si falla GET /api/v2/papelera", async () => {
    const api = crearApi(async () => {
      throw new Error("Falla de red");
    });
    const queryClient = new QueryClient({ defaultOptions: { queries: { retry: false } } });

    await montarConRouter(() => (
      <QueryClientProvider client={queryClient}>
        <VistaPapelera api={api} />
      </QueryClientProvider>
    ));

    expect(await screen.findByText(/No se pudo cargar la lista\./)).toBeTruthy();
    expect(screen.getByRole("button", { name: "Reintentar" })).toBeTruthy();
  });
});
