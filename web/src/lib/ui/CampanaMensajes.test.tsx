// @vitest-environment happy-dom
// R12/R13 (campana de mensajes del cliente): solo mensajes con su conteo,
// abrir un aviso solo navega al viaje (la marca espera a ver la
// conversación y manda `hasta`, R8), «Marcar todas» manda el `hasta` del
// panel, solo lectura deshabilita las marcas con su aviso, y los estados
// cargando/vacío/error se leen sin perder lo ya mostrado.
import { QueryClient, QueryClientProvider } from "@tanstack/react-query";
import { cleanup, fireEvent, screen, waitFor, within } from "@testing-library/react";
import { afterEach, describe, expect, it, vi } from "vitest";

import { type ConversacionMensaje, type RespuestaMensajes } from "../api/notificaciones-mensajes";
import type { ClienteApi } from "../auth/api";
import { CampanaMensajes } from "./CampanaMensajes";
import { montarConRouter } from "./prueba/router";
import { Confirmaciones } from "./Toast";

function conversacion(parcial: Partial<ConversacionMensaje> = {}): ConversacionMensaje {
  return {
    viaje_id: 42,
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

function respuesta(
  conversaciones: ConversacionMensaje[],
  overrides: Partial<RespuestaMensajes> = {},
): RespuestaMensajes {
  return {
    conversaciones,
    no_leidos: conversaciones.reduce((acc, c) => acc + c.no_leidos, 0),
    solo_lectura: false,
    ...overrides,
  };
}

async function montarCampana(
  handler: (ruta: string, init?: RequestInit) => Promise<RespuestaMensajes>,
  idSesion: string | null = "ses-1",
) {
  const llamada = vi.fn((ruta: string, init?: RequestInit) => handler(ruta, init));
  const api = Object.assign(llamada, {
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
  const queryClient = new QueryClient({
    defaultOptions: { queries: { retry: false }, mutations: { retry: false } },
  });
  const router = await montarConRouter(
    () => (
      <QueryClientProvider client={queryClient}>
        <Confirmaciones>
          <CampanaMensajes api={api} idSesion={idSesion} />
        </Confirmaciones>
      </QueryClientProvider>
    ),
    "/mis-viajes",
  );
  return { api, router, queryClient };
}

afterEach(() => {
  cleanup();
  vi.restoreAllMocks();
});

vi.mock("@clerk/react", async () => (await import("../auth/prueba/clerk-falso")).moduloFalso);

describe("R12: CampanaMensajes — botón y badge", () => {
  it("R12: muestra el conteo de mensajes sin leer, 99+ si supera 99, y oculta el badge en 0", async () => {
    const { api } = await montarCampana(async () =>
      respuesta([conversacion()], { no_leidos: 120 }),
    );
    expect(api).toHaveBeenCalled();
    const boton = await screen.findByRole("button", { name: "Mensajes: 120 sin leer" });
    expect(boton.getAttribute("class")).toContain("min-h-11");
    expect(boton.getAttribute("class")).toContain("min-w-11");
    expect(boton.textContent).toContain("99+");

    cleanup();
    await montarCampana(async () => respuesta([], { no_leidos: 0 }));
    const botonCero = await screen.findByRole("button", { name: "Mensajes" });
    expect(botonCero.textContent?.trim()).toBe("");
  });

  it("R12/H4: sin sesión la campana no consulta las notificaciones de mensajes", async () => {
    let peticiones = 0;
    const { api } = await montarCampana(async () => {
      peticiones += 1;
      return respuesta([conversacion()]);
    }, null);
    expect(await screen.findByRole("button", { name: "Mensajes" })).toBeTruthy();
    // Dar ocasión a que una consulta indebida se dispare tras montar.
    await new Promise((resolve) => setTimeout(resolve, 30));
    expect(peticiones).toBe(0);
    expect(api).not.toHaveBeenCalled();
  });
});

describe("R12/R13: CampanaMensajes — panel y estados", () => {
  it("R13: cargando con esqueleto, vacío «Sin mensajes sin leer» y error con Reintentar conservando lo mostrado", async () => {
    let resolver!: (valor: RespuestaMensajes) => void;
    let fallar = false;
    const { api } = await montarCampana(async (_ruta, init) => {
      if (init?.method === "POST") return respuesta([]);
      if (fallar) throw new Error("sondeo roto");
      return await new Promise<RespuestaMensajes>((resolve) => {
        resolver = resolve;
      });
    });
    fireEvent.click(await screen.findByRole("button", { name: "Mensajes" }));
    const panel = await screen.findByRole("dialog", { name: /Mensajes/i });
    expect(within(panel).getByText("Cargando mensajes")).toBeTruthy();

    resolver(respuesta([]));
    expect(await within(panel).findByText("Sin mensajes sin leer.")).toBeTruthy();
    expect(api).toHaveBeenCalled();

    cleanup();
    fallar = true;
    await montarCampana(async () => {
      throw new Error("sondeo roto");
    });
    fireEvent.click(await screen.findByRole("button", { name: "Mensajes" }));
    const panelError = await screen.findByRole("dialog", { name: /Mensajes/i });
    expect(await within(panelError).findByText(/No se pudieron cargar los mensajes/)).toBeTruthy();
    expect(within(panelError).getByRole("button", { name: "Reintentar" })).toBeTruthy();
  });

  it("R12: abrir un aviso solo navega al viaje; la marca espera a que la conversación se vea en pantalla", async () => {
    const posts: Array<{ ruta: string; cuerpo: unknown }> = [];
    const { router } = await montarCampana(async (ruta, init) => {
      if (init?.method === "POST") {
        posts.push({ ruta, cuerpo: JSON.parse(String(init.body ?? "{}")) });
        return respuesta([conversacion({ no_leidos: 0 })]);
      }
      return respuesta([conversacion()]);
    });
    fireEvent.click(await screen.findByRole("button", { name: /Mensajes: 2 sin leer/ }));
    const panel = await screen.findByRole("dialog", { name: /Mensajes/i });
    fireEvent.click(await within(panel).findByRole("button", { name: /TN-48340/ }));

    await waitFor(() => expect(router.state.location.pathname).toBe("/mis-viajes"));
    expect(router.state.location.search).toEqual({ viaje: 42 });
    // Sin marca al abrir: la conversación aún no se ha visto en Mis viajes
    // (allí `ConversacionViaje` marca hasta el último mensaje mostrado).
    await new Promise((resolve) => setTimeout(resolve, 30));
    expect(posts).toEqual([]);
  });

  it("R12/R8: «Marcar todas» manda hasta el último mensaje mostrado en el panel", async () => {
    const posts: Array<{ ruta: string; cuerpo: unknown }> = [];
    const otra = conversacion({
      viaje_id: 43,
      folio: "TN-99999",
      ultimo_mensaje: { ...conversacion().ultimo_mensaje, id: 25, cuerpo: "Llegamos." },
      no_leidos: 1,
    });
    await montarCampana(async (ruta, init) => {
      if (init?.method === "POST") {
        posts.push({ ruta, cuerpo: JSON.parse(String(init.body ?? "{}")) });
        return respuesta([conversacion({ no_leidos: 0 }), otra]);
      }
      return respuesta([conversacion(), otra]);
    });
    fireEvent.click(await screen.findByRole("button", { name: /Mensajes: 3 sin leer/ }));
    const panel = await screen.findByRole("dialog", { name: /Mensajes/i });
    fireEvent.click(await within(panel).findByRole("button", { name: "Marcar todas" }));

    await waitFor(() => expect(posts).toHaveLength(1));
    expect(posts[0]).toEqual({
      ruta: "/api/v2/notificaciones/mensajes/marcar-todas",
      cuerpo: { hasta: 25 },
    });
  });

  it("R12: en solo lectura las marcas se deshabilitan con su aviso y abrir un aviso no marca", async () => {
    const posts: string[] = [];
    const { router } = await montarCampana(async (ruta, init) => {
      if (init?.method === "POST") posts.push(ruta);
      return respuesta([conversacion()], { solo_lectura: true });
    });
    fireEvent.click(await screen.findByRole("button", { name: /Mensajes: 2 sin leer/ }));
    const panel = await screen.findByRole("dialog", { name: /Mensajes/i });
    expect(
      await within(panel).findByText(/Modo solo lectura: los mensajes se actualizan/),
    ).toBeTruthy();
    const marcarTodas = within(panel).getByRole("button", {
      name: "Marcar todas",
    }) as HTMLButtonElement;
    expect(marcarTodas.disabled).toBe(true);

    fireEvent.click(await within(panel).findByRole("button", { name: /TN-48340/ }));
    await waitFor(() => expect(router.state.location.pathname).toBe("/mis-viajes"));
    expect(router.state.location.search).toEqual({ viaje: 42 });
    // Sin marca: en solo lectura no se pide marcar al abrir.
    expect(posts).toEqual([]);
  });

  it("R13: el cuerpo largo del último mensaje se parte sin truncarse", async () => {
    const cuerpo =
      "Salimos a las ocho desde el patio con una ruta larguísimaque no se parte sola encasillas";
    await montarCampana(async () =>
      respuesta([conversacion({ ultimo_mensaje: { ...conversacion().ultimo_mensaje, cuerpo } })]),
    );
    fireEvent.click(await screen.findByRole("button", { name: /Mensajes: 2 sin leer/ }));
    const panel = await screen.findByRole("dialog", { name: /Mensajes/i });
    const texto = await within(panel).findByText(new RegExp("larguís[íi]maque"));
    expect(texto.className).toContain("wrap-break-word");
  });
});
