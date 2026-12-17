// @vitest-environment happy-dom
// enlace-publico-seguimiento (19, correccion-4/H1, R18): la entrada real
// (`Aplicacion`, sin el doble de Clerk) no pide ni monta Clerk en
// `/s/<token>`, y la vista aparece aunque no haya clave configurada.
// Tampoco consulta `/api/v2/fase`: la única petición es la pública.
import { QueryClient } from "@tanstack/react-query";
import { createMemoryHistory } from "@tanstack/react-router";
import { cleanup, render, screen, waitFor } from "@testing-library/react";
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";

import { crearRouter } from "../../router";
import { Aplicacion } from "./aplicacion";

const TOKEN = "aBcD0123".repeat(5) + "xYz";

const VIAJE = {
  folio: "TN-48340",
  economico: "101",
  estado: "en_curso",
  con_retraso: false,
  operador: null,
  tramos: [
    {
      tramo_numero: 1,
      ruta: "León → Querétaro",
      origen: "Patio León",
      lugar_carga: "Planta Silao",
      destino: "Patio Querétaro",
    },
  ],
};

let rutasPedidas: string[] = [];

beforeEach(() => {
  rutasPedidas = [];
  vi.stubGlobal(
    "fetch",
    vi.fn(async (entrada: RequestInfo | URL) => {
      const url = String(entrada instanceof Request ? entrada.url : entrada);
      rutasPedidas.push(url);
      return new Response(JSON.stringify(VIAJE), {
        status: 200,
        headers: { "Content-Type": "application/json" },
      });
    }),
  );
});

afterEach(() => {
  cleanup();
  vi.unstubAllGlobals();
});

function montar(ruta: string, clavePublicable: string, cargarClerk: () => Promise<never>) {
  const queryClient = new QueryClient();
  const router = crearRouter(queryClient, createMemoryHistory({ initialEntries: [ruta] }));
  render(
    <Aplicacion
      clavePublicable={clavePublicable}
      router={router}
      queryClient={queryClient}
      cargarClerk={cargarClerk}
    />,
  );
  return router;
}

describe("correccion-4/H1: /s/<token> arranca sin Clerk (R18)", () => {
  it("correccion-4/H1: en /s/<token> no se llama cargarClerk y la vista carga solo su ruta", async () => {
    const cargar = vi.fn(async (): Promise<never> => {
      throw new Error("Clerk no debía pedirse en la ruta pública");
    });
    montar(`/s/${TOKEN}`, "clave-de-prueba", cargar);
    expect(await screen.findByText(/TN-48340/)).toBeTruthy();
    expect(cargar).not.toHaveBeenCalled();
    // Solo la ruta pública sale por la red: ni Clerk ni `/api/v2/fase`.
    expect(rutasPedidas.length).toBeGreaterThan(0);
    expect(rutasPedidas.every((ruta) => ruta === `/api/v2/s/${TOKEN}`)).toBe(true);
    expect(
      screen.queryByText(/No se pudo conectar con el servicio de inicio de sesión/),
    ).toBeNull();
    await waitFor(() => expect(rutasPedidas.length).toBeGreaterThan(0));
  });

  it("detalles-4/3: con diagonal final (/s/<token>/) abre sin Clerk y sin clave", async () => {
    const cargar = vi.fn(async (): Promise<never> => {
      throw new Error("Clerk no debía pedirse con diagonal final");
    });
    montar(`/s/${TOKEN}/`, "", cargar);
    expect(await screen.findByText(/TN-48340/)).toBeTruthy();
    expect(cargar).not.toHaveBeenCalled();
    expect(rutasPedidas.every((ruta) => ruta === `/api/v2/s/${TOKEN}`)).toBe(true);
  });

  it("correccion-4/H1: sin VITE_CLERK_PUBLISHABLE_KEY la vista pública aparece igual", async () => {
    const cargar = vi.fn(async (): Promise<never> => {
      throw new Error("Clerk no debía pedirse sin clave en la ruta pública");
    });
    montar(`/s/${TOKEN}`, "", cargar);
    expect(await screen.findByText(/TN-48340/)).toBeTruthy();
    expect(cargar).not.toHaveBeenCalled();
    expect(
      screen.queryByText(/No se pudo conectar con el servicio de inicio de sesión/),
    ).toBeNull();
  });

  it("correccion-4/H4: la regla compartida solo exime /s/ más un segmento", async () => {
    const { esRutaDelEnlacePublico } = await import("../ruta-del-enlace");
    expect(esRutaDelEnlacePublico(`/s/${TOKEN}`)).toBe(true);
    // detalles-4/3: con la diagonal final que agregan algunos mensajeros
    // también es la ruta pública; el resto de formas sigue fuera.
    expect(esRutaDelEnlacePublico(`/s/${TOKEN}/`)).toBe(true);
    expect(esRutaDelEnlacePublico("/s//")).toBe(false);
    expect(esRutaDelEnlacePublico("/s/a/b/")).toBe(false);
    expect(esRutaDelEnlacePublico("/s/")).toBe(false);
    expect(esRutaDelEnlacePublico("/s/a/b")).toBe(false);
    expect(esRutaDelEnlacePublico("/s")).toBe(false);
    expect(esRutaDelEnlacePublico("/inicio")).toBe(false);
  });
});
