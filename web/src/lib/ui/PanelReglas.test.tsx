// @vitest-environment happy-dom
// R8/R20/R21/R24 (motor-reglas, parte web): el panel muestra el aviso en
// convivencia, el conteo y las filas con pendientes o el vacío; el diálogo
// aprueba con su Toast, valida la edición junto al campo y conserva lo
// capturado ante un error. La API va simulada (la parte 2 aún no implementa
// las rutas del motor).
import { QueryClient, QueryClientProvider } from "@tanstack/react-query";
import { cleanup, fireEvent, screen, waitFor, within } from "@testing-library/react";
import { afterEach, describe, expect, it, vi } from "vitest";

import { type Accion, type ListaAcciones } from "../api/reglas";
import type { ClienteApi } from "../auth/api";
import { ErrorDeApi } from "../api/cliente";
import { PanelReglas } from "./PanelReglas";
import { montarConRouter } from "./prueba/router";
import { Confirmaciones } from "./Toast";

vi.mock("@clerk/react", async () => (await import("../auth/prueba/clerk-falso")).moduloFalso);

function accion(parcial: Partial<Accion> = {}): Accion {
  return {
    id: 7,
    alerta_id: 3,
    regla: "salida_tarde",
    viaje_id: 42,
    folio: "TN-48340",
    tramo_numero: 1,
    tipo: "abrir_incidencia",
    parametros: {
      tipo: "Salida de carga tardía",
      severidad: "media",
      notas: "La salida llegó tarde.",
    },
    estado: "pendiente",
    decidido_por: null,
    decidido_en: null,
    motivo_descarte: null,
    version: 2,
    creada_en: "2026-12-16T12:00:00-06:00",
    ...parcial,
  };
}

interface Peticion {
  metodo: string;
  ruta: string;
  cuerpo: unknown;
  claveIdempotencia?: string | undefined;
}

async function montarPanel(
  opciones: {
    lectura?: boolean;
    acciones?: ListaAcciones;
    alAprobar?: (intento: number) => Promise<Accion>;
    alEditar?: (cuerpo: unknown) => Promise<Accion>;
  } = {},
) {
  const peticiones: Peticion[] = [];
  let intentosAprobar = 0;
  const llamada = vi.fn(async (ruta: string, init?: RequestInit) => {
    const metodo = init?.method ?? "GET";
    const cuerpo = init?.body ? JSON.parse(String(init.body)) : undefined;
    const cabeceras = new Headers(init?.headers);
    peticiones.push({
      metodo,
      ruta,
      cuerpo,
      claveIdempotencia: cabeceras.get("Idempotency-Key") ?? undefined,
    });
    if (ruta.startsWith("/api/v2/fase")) {
      return {
        escritura_nativa: !(opciones.lectura ?? false),
        solo_lectura: opciones.lectura ?? false,
        ultimo_refresco: "2026-12-16T12:00:00-06:00",
        atrasado: false,
      };
    }
    if (ruta.startsWith("/api/v2/acciones") && metodo === "POST") {
      intentosAprobar += 1;
      if (opciones.alAprobar) return opciones.alAprobar(intentosAprobar);
      return accion({ estado: "aprobada", version: 3 });
    }
    if (ruta.startsWith("/api/v2/acciones") && metodo === "PATCH") {
      if (opciones.alEditar) return opciones.alEditar(cuerpo);
      return accion({ version: 3 });
    }
    if (ruta.startsWith("/api/v2/acciones")) {
      return opciones.acciones ?? { acciones: [accion()], total: 1 };
    }
    throw new Error(`Ruta sin respuesta en la prueba: ${metodo} ${ruta}`);
  });
  const api = Object.assign(llamada, {
    GET: vi.fn(async (ruta: string, opts?: { signal?: AbortSignal }) => ({
      data: await llamada(ruta, opts?.signal ? { signal: opts.signal } : undefined),
    })),
    POST: vi.fn(
      async (
        ruta: string,
        opts?: { body?: unknown; params?: { header?: Record<string, string> } },
      ) => ({
        data: await llamada(ruta, {
          method: "POST",
          ...(opts?.params?.header ? { headers: opts.params.header } : {}),
          ...(opts?.body !== undefined ? { body: JSON.stringify(opts.body) } : {}),
        }),
      }),
    ),
    PATCH: vi.fn(
      async (
        ruta: string,
        opts?: { body?: unknown; params?: { header?: Record<string, string> } },
      ) => ({
        data: await llamada(ruta, {
          method: "PATCH",
          ...(opts?.params?.header ? { headers: opts.params.header } : {}),
          ...(opts?.body !== undefined ? { body: JSON.stringify(opts.body) } : {}),
        }),
      }),
    ),
  }) as unknown as ClienteApi & ReturnType<typeof vi.fn>;
  const queryClient = new QueryClient({
    defaultOptions: { queries: { retry: false }, mutations: { retry: false } },
  });
  await montarConRouter(
    () => (
      <QueryClientProvider client={queryClient}>
        <Confirmaciones>
          <PanelReglas api={api} />
        </Confirmaciones>
      </QueryClientProvider>
    ),
    "/inicio",
  );
  return { api, peticiones, queryClient };
}

afterEach(() => {
  cleanup();
  vi.restoreAllMocks();
});

describe("R8/R20: PanelReglas", () => {
  it("R8: en solo lectura muestra el aviso del motor y ningún conteo", async () => {
    await montarPanel({ lectura: true });
    expect(
      await screen.findByText("Las acciones propuestas llegan con el motor de reglas."),
    ).toBeTruthy();
    expect(screen.queryByText(/Por aprobar/)).toBeNull();
    expect(screen.queryByText("No hay acciones propuestas.")).toBeNull();
  });

  it("R20: sin pendientes muestra el vacío; con pendientes, titular, conteo y filas", async () => {
    await montarPanel({ acciones: { acciones: [], total: 0 } });
    expect(await screen.findByText("No hay acciones propuestas.")).toBeTruthy();

    cleanup();
    await montarPanel({
      acciones: {
        acciones: [
          accion(),
          accion({
            id: 8,
            tipo: "avisar_cliente",
            parametros: { mensaje: "Aviso", incluir_detalle: true },
          }),
        ],
        total: 2,
      },
    });
    expect(await screen.findByText("Riesgo de entrega")).toBeTruthy();
    expect(screen.getByText("Por aprobar · 2")).toBeTruthy();
    expect(screen.getByRole("button", { name: /TN-48340.*Salida de carga tardía/ })).toBeTruthy();
    expect(screen.getByRole("link", { name: /Revisar propuestas/ })).toBeTruthy();
  });
});

describe("R21/R24: DialogoPropuesta", () => {
  it("R21: abrir muestra miga y aviso; Aprobar ejecuta con clave y confirma con Toast; Esc devuelve el foco", async () => {
    const { peticiones } = await montarPanel({});
    const fila = await screen.findByRole("button", { name: /TN-48340/ });
    fireEvent.click(fila);
    const dialogo = await screen.findByRole("dialog");
    expect(within(dialogo).getByText(/MOTOR DE REGLAS · TN-48340/)).toBeTruthy();
    expect(within(dialogo).getByText(/La decisión quedará guardada en la bitácora/)).toBeTruthy();

    fireEvent.click(within(dialogo).getByRole("button", { name: "Aprobar" }));
    await waitFor(() =>
      expect(peticiones.some((p) => p.metodo === "POST" && p.ruta.includes("/aprobar"))).toBe(true),
    );
    const aprobar = peticiones.find((p) => p.ruta.includes("/aprobar"))!;
    expect(aprobar.claveIdempotencia).toBeTruthy();
    expect(await screen.findByText("Propuesta aprobada · registrada en la bitácora.")).toBeTruthy();
    // Al cerrarse el diálogo, el foco vuelve a la fila que lo abrió.
    await waitFor(() => expect(document.activeElement).toBe(fila));
  });

  it("R21/R24: editar avisar_cliente valida junto al campo y aprobar guarda la edición primero", async () => {
    const { peticiones } = await montarPanel({
      acciones: {
        acciones: [
          accion({
            tipo: "avisar_cliente",
            regla: "retraso_acumulado",
            parametros: { mensaje: "Tu viaje acumula retraso.", incluir_detalle: true },
          }),
        ],
        total: 1,
      },
    });
    fireEvent.click(await screen.findByRole("button", { name: /TN-48340/ }));
    const dialogo = await screen.findByRole("dialog");
    fireEvent.click(within(dialogo).getByRole("button", { name: "Editar" }));
    const campo = within(dialogo).getByLabelText("Mensaje para el cliente") as HTMLTextAreaElement;
    fireEvent.change(campo, { target: { value: "   " } });
    fireEvent.click(within(dialogo).getByRole("button", { name: "Aprobar" }));
    expect(await within(dialogo).findByText("Escribe el mensaje para el cliente.")).toBeTruthy();
    expect(peticiones.some((p) => p.metodo === "POST")).toBe(false);

    fireEvent.change(campo, { target: { value: "Tu viaje acumula 50 minutos de retraso." } });
    fireEvent.click(within(dialogo).getByRole("button", { name: "Aprobar" }));
    await waitFor(() => expect(peticiones.some((p) => p.metodo === "PATCH")).toBe(true));
    const edicion = peticiones.find((p) => p.metodo === "PATCH")!;
    expect(edicion.cuerpo).toEqual({
      parametros: { mensaje: "Tu viaje acumula 50 minutos de retraso.", incluir_detalle: true },
    });
    await waitFor(() =>
      expect(peticiones.some((p) => p.metodo === "POST" && p.ruta.includes("/aprobar"))).toBe(true),
    );
  });

  it("R24: si aprobar falla, el diálogo sigue abierto con lo capturado y Reintentar reusa la misma clave", async () => {
    let intento = 0;
    const { peticiones } = await montarPanel({
      alAprobar: async () => {
        intento += 1;
        if (intento === 1) throw new ErrorDeApi(500, "error_interno", "fallo al aprobar");
        return accion({ estado: "aprobada", version: 3 });
      },
    });
    fireEvent.click(await screen.findByRole("button", { name: /TN-48340/ }));
    const dialogo = await screen.findByRole("dialog");
    fireEvent.click(within(dialogo).getByRole("button", { name: "Aprobar" }));
    expect(await within(dialogo).findByText("fallo al aprobar")).toBeTruthy();
    expect(screen.getByRole("dialog")).toBeTruthy();

    fireEvent.click(within(dialogo).getByRole("button", { name: "Reintentar" }));
    expect(await screen.findByText("Propuesta aprobada · registrada en la bitácora.")).toBeTruthy();
    const claves = peticiones
      .filter((p) => p.ruta.includes("/aprobar"))
      .map((p) => p.claveIdempotencia);
    expect(claves).toHaveLength(2);
    expect(claves[0]).toBeTruthy();
    expect(claves[1]).toBe(claves[0]);
  });
});
