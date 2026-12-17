// @vitest-environment happy-dom
import { QueryClient, QueryClientProvider } from "@tanstack/react-query";
import { act, cleanup, fireEvent, screen, waitFor, within } from "@testing-library/react";
import userEvent from "@testing-library/user-event";
import { LayoutGrid } from "lucide-react";
import { afterEach, describe, expect, it, vi } from "vitest";

import {
  claveNotificaciones,
  type NotificacionPlanificacion,
  type RespuestaPlanificaciones,
} from "../api/notificaciones";
import type { ConversacionMensaje, RespuestaMensajes } from "../api/notificaciones-mensajes";
import { falso } from "../auth/prueba/clerk-falso";
import { YO, montar, respuestas, usarEntornoDePrueba, yo } from "../auth/prueba/entorno";
import type { ClienteApi } from "../auth/api";
import { CampanaNotificaciones } from "./CampanaNotificaciones";
import { MarcoApp } from "./MarcoApp";
import { montarConRouter } from "./prueba/router";
import { Confirmaciones, useConfirmacion } from "./Toast";

vi.mock("@clerk/react", async () => (await import("../auth/prueba/clerk-falso")).moduloFalso);

usarEntornoDePrueba();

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
  overrides: Partial<RespuestaPlanificaciones> = {},
): RespuestaPlanificaciones {
  return {
    notificaciones,
    no_leidas: notificaciones.filter((n) => !n.leida).length,
    solo_lectura: false,
    ...overrides,
  };
}

const RESPUESTA_MENSAJES_VACIA: RespuestaMensajes = {
  conversaciones: [],
  no_leidos: 0,
  solo_lectura: false,
};

async function montarCampana(
  handler: (ruta: string, init?: RequestInit) => Promise<RespuestaPlanificaciones>,
  handlerMensajes?: (ruta: string, init?: RequestInit) => Promise<RespuestaMensajes>,
  idSesion: string | null = "ses-1",
) {
  const llamada = vi.fn((ruta: string, init?: RequestInit) => handler(ruta, init));
  const llamadaMensajes = vi.fn((ruta: string, init?: RequestInit) =>
    handlerMensajes ? handlerMensajes(ruta, init) : Promise.resolve(RESPUESTA_MENSAJES_VACIA),
  );
  const api = Object.assign(llamada, {
    GET: vi.fn(async (ruta: string, opts?: { signal?: AbortSignal }) => {
      if (ruta.includes("/notificaciones/mensajes")) {
        return {
          data: await llamadaMensajes(ruta, opts?.signal ? { signal: opts.signal } : undefined),
        };
      }
      return {
        data: await llamada(ruta, opts?.signal ? { signal: opts.signal } : undefined),
      };
    }),
    POST: vi.fn(async (ruta: string, opts?: { body?: unknown }) => {
      const init: RequestInit = {
        method: "POST",
        ...(opts?.body !== undefined ? { body: JSON.stringify(opts.body) } : {}),
      };
      if (ruta.includes("/notificaciones/mensajes")) {
        return { data: await llamadaMensajes(ruta, init) };
      }
      return { data: await llamada(ruta, init) };
    }),
  }) as unknown as ClienteApi & ReturnType<typeof vi.fn>;
  const queryClient = new QueryClient({
    defaultOptions: { queries: { retry: false }, mutations: { retry: false } },
  });
  const router = await montarConRouter(
    () => (
      <QueryClientProvider client={queryClient}>
        <Confirmaciones>
          <CampanaNotificaciones api={api} idSesion={idSesion} />
        </Confirmaciones>
      </QueryClientProvider>
    ),
    "/inicio",
  );
  return { api, router, queryClient };
}

afterEach(() => {
  cleanup();
  vi.restoreAllMocks();
});

describe("R13: CampanaNotificaciones — botón y badge", () => {
  it("R13: muestra aria-label con el conteo, 99+ si supera 99, y oculta el badge en 0", async () => {
    const { api } = await montarCampana(async () => respuesta([lote()], { no_leidas: 120 }));
    expect(api).toHaveBeenCalled();

    const boton = await screen.findByRole("button", {
      name: "Planificaciones registradas por clientes: 120 sin leer",
    });
    expect(boton.getAttribute("class")).toContain("min-h-11");
    expect(boton.getAttribute("class")).toContain("min-w-11");
    expect(boton.textContent).toContain("99+");

    cleanup();
    await montarCampana(async () => respuesta([], { no_leidas: 0 }));
    const botonCero = await screen.findByRole("button", {
      name: "Planificaciones registradas por clientes",
    });
    expect(botonCero.textContent?.trim()).toBe("");
  });
});

describe("R14: CampanaNotificaciones — panel y estados", () => {
  it("R14: muestra cargando con aria-busy, vacío, chip N nuevos, «Sin leer» y truncado con min-w-0", async () => {
    let resolver!: (valor: RespuestaPlanificaciones) => void;
    await montarCampana(
      () =>
        new Promise<RespuestaPlanificaciones>((resolve) => {
          resolver = resolve;
        }),
    );

    const usuario = userEvent.setup();
    const boton = screen.getByRole("button", {
      name: "Planificaciones registradas por clientes",
    });
    await usuario.click(boton);

    const panel = await screen.findByRole("dialog", { name: /Planificaciones/i });
    expect(panel.querySelector('[aria-busy="true"]')).not.toBeNull();

    resolver(
      respuesta([
        lote({
          id: 5,
          cliente: "Nombre de cliente extremadamente largo para probar truncado en panel",
          creador: "Operador con nombre muy largo para truncar",
          total_viajes: 5,
          viajes_nuevos: 2,
          leida: false,
        }),
      ]),
    );

    await waitFor(() => {
      expect(panel.textContent).toContain("2 nuevos");
      expect(panel.textContent).toContain("Sin leer");
    });

    const textoCliente = within(panel).getByText(
      "Nombre de cliente extremadamente largo para probar truncado en panel",
    );
    expect(textoCliente.className).toContain("wrap-break-word");
    expect(textoCliente.closest(".min-w-0")).not.toBeNull();
  });

  it("R14: en vacío muestra el mensaje de los últimos 14 días", async () => {
    await montarCampana(async () => respuesta([]));
    const usuario = userEvent.setup();
    await usuario.click(
      await screen.findByRole("button", {
        name: "Planificaciones registradas por clientes",
      }),
    );

    const panel = await screen.findByRole("dialog", { name: /Planificaciones/i });
    expect(
      await within(panel).findByText("Sin planificaciones registradas en los últimos 14 días."),
    ).toBeTruthy();
  });

  it("R14: en solo_lectura muestra aviso y deshabilita «Marcar todas»", async () => {
    await montarCampana(async () => respuesta([lote()], { solo_lectura: true, no_leidas: 1 }));
    const usuario = userEvent.setup();
    await usuario.click(
      await screen.findByRole("button", {
        name: "Planificaciones registradas por clientes: 1 sin leer",
      }),
    );

    const panel = await screen.findByRole("dialog", { name: /Planificaciones/i });
    expect(
      await within(panel).findByText(
        "Modo solo lectura: las notificaciones se actualizan con la sincronización y aún no se pueden marcar como leídas.",
      ),
    ).toBeTruthy();

    const marcarTodas = within(panel).getByRole("button", { name: "Marcar todas" });
    expect(
      (marcarTodas as HTMLButtonElement).disabled ||
        marcarTodas.getAttribute("aria-disabled") === "true",
    ).toBe(true);
  });

  it("R14: «Marcar todas» actualiza el badge a 0 y muestra confirmación accesible", async () => {
    const { api } = await montarCampana(async (ruta) => {
      if (ruta.endsWith("/marcar-todas")) {
        return respuesta([lote({ viajes_nuevos: 0, leida: true })], { no_leidas: 0 });
      }
      return respuesta([lote({ viajes_nuevos: 2, leida: false })], { no_leidas: 1 });
    });
    const usuario = userEvent.setup();
    await usuario.click(
      await screen.findByRole("button", {
        name: "Planificaciones registradas por clientes: 1 sin leer",
      }),
    );

    const panel = await screen.findByRole("dialog", { name: /Planificaciones/i });
    await usuario.click(within(panel).getByRole("button", { name: "Marcar todas" }));

    await waitFor(() => {
      expect(api).toHaveBeenCalledWith(
        "/api/v2/notificaciones/planificaciones/marcar-todas",
        expect.objectContaining({ method: "POST" }),
      );
      expect(
        screen.getByRole("button", { name: "Planificaciones registradas por clientes" }),
      ).toBeTruthy();
    });
    expect((await screen.findByRole("status")).textContent).toContain(
      "Planificaciones marcadas como leídas.",
    );
  });

  it("R14: si falla la consulta o el marcado muestra error con «Reintentar» y conserva lotes", async () => {
    let fallar = true;
    await montarCampana(async (ruta) => {
      if (ruta.endsWith("/marcar-todas")) {
        throw new Error("500");
      }
      if (fallar) {
        fallar = false;
        return respuesta([lote({ id: 9, cliente: "Cliente Conservado" })], { no_leidas: 1 });
      }
      return respuesta([lote({ id: 9, cliente: "Cliente Conservado" })], { no_leidas: 1 });
    });

    const usuario = userEvent.setup();
    await usuario.click(
      await screen.findByRole("button", {
        name: "Planificaciones registradas por clientes: 1 sin leer",
      }),
    );

    const panel = await screen.findByRole("dialog", { name: /Planificaciones/i });
    await usuario.click(within(panel).getByRole("button", { name: "Marcar todas" }));

    expect(
      await within(panel).findByText(
        "No se pudieron cargar las planificaciones. Reintenta en un momento.",
      ),
    ).toBeTruthy();
    expect(within(panel).getByText("Cliente Conservado")).toBeTruthy();
    expect(within(panel).getByRole("button", { name: "Reintentar" })).toBeTruthy();
  });

  it("R14: si la primera consulta falla muestra el aviso con «Reintentar» y al reintentar carga los lotes", async () => {
    let llamadas = 0;
    await montarCampana(async () => {
      llamadas += 1;
      if (llamadas === 1) throw new Error("500 en la primera consulta");
      return respuesta([lote({ id: 9, cliente: "Cliente Recuperado" })], { no_leidas: 1 });
    });

    const usuario = userEvent.setup();
    await usuario.click(
      await screen.findByRole("button", {
        name: "Planificaciones registradas por clientes",
      }),
    );

    const panel = await screen.findByRole("dialog", { name: /Planificaciones/i });
    expect(
      await within(panel).findByText(
        "No se pudieron cargar las planificaciones. Reintenta en un momento.",
      ),
    ).toBeTruthy();

    await usuario.click(within(panel).getByRole("button", { name: "Reintentar" }));

    await waitFor(() => {
      expect(within(panel).getByText("Cliente Recuperado")).toBeTruthy();
    });
    expect(
      within(panel).queryByText(
        "No se pudieron cargar las planificaciones. Reintenta en un momento.",
      ),
    ).toBeNull();
  });

  it("R14: si falla una recarga con lotes en pantalla conserva los lotes, muestra el aviso y al reintentar recupera", async () => {
    let fallarConsultas = false;
    const { queryClient } = await montarCampana(async () => {
      if (fallarConsultas) throw new Error("500 en la recarga");
      return respuesta([lote({ id: 9, cliente: "Cliente Conservado" })], { no_leidas: 1 });
    });

    const usuario = userEvent.setup();
    await usuario.click(
      await screen.findByRole("button", {
        name: "Planificaciones registradas por clientes: 1 sin leer",
      }),
    );

    const panel = await screen.findByRole("dialog", { name: /Planificaciones/i });
    expect(await within(panel).findByText("Cliente Conservado")).toBeTruthy();

    fallarConsultas = true;
    // Recarga real de la consulta (la misma ruta que el sondeo y el foco).
    await queryClient.refetchQueries({ queryKey: claveNotificaciones("ses-1") });

    expect(
      await within(panel).findByText(
        "No se pudieron cargar las planificaciones. Reintenta en un momento.",
      ),
    ).toBeTruthy();
    expect(within(panel).getByText("Cliente Conservado")).toBeTruthy();

    fallarConsultas = false;
    await usuario.click(within(panel).getByRole("button", { name: "Reintentar" }));

    await waitFor(() => {
      expect(within(panel).getByText("Cliente Conservado")).toBeTruthy();
      expect(
        within(panel).queryByText(
          "No se pudieron cargar las planificaciones. Reintenta en un momento.",
        ),
      ).toBeNull();
    });
  });

  it("R14: sin creador no muestra «Planificador» ni separador, solo la fecha", async () => {
    await montarCampana(async () => respuesta([lote({ creador: null })], { no_leidas: 1 }));
    const usuario = userEvent.setup();
    await usuario.click(
      await screen.findByRole("button", {
        name: "Planificaciones registradas por clientes: 1 sin leer",
      }),
    );

    const panel = await screen.findByRole("dialog", { name: /Planificaciones/i });
    const botonLote = await within(panel).findByRole("button", {
      name: /Transportes del Norte/i,
    });
    expect(botonLote.textContent).not.toContain("Planificador");
    // La fecha del lote sigue visible, sin un hueco con separador frente a ella.
    expect(botonLote.textContent).toContain("16/12/2026");
  });

  it("R14/R16: Escape y clic fuera cierran el panel y devuelven el foco al botón", async () => {
    await montarCampana(async () => respuesta([lote()]));
    const usuario = userEvent.setup();
    const boton = await screen.findByRole("button", {
      name: "Planificaciones registradas por clientes: 1 sin leer",
    });

    await usuario.click(boton);
    await screen.findByRole("dialog", { name: /Planificaciones/i });

    await usuario.keyboard("{Escape}");
    await waitFor(() => {
      expect(screen.queryByRole("dialog", { name: /Planificaciones/i })).toBeNull();
    });
    expect(document.activeElement).toBe(boton);

    await usuario.click(boton);
    await screen.findByRole("dialog", { name: /Planificaciones/i });
    await usuario.click(document.body);
    await waitFor(() => {
      expect(screen.queryByRole("dialog", { name: /Planificaciones/i })).toBeNull();
    });
    expect(document.activeElement).toBe(boton);
  });
});

describe("R15: CampanaNotificaciones — clic en un lote", () => {
  it("R15: en post-corte marca como leído, cierra el panel y navega a /despacho con filtros", async () => {
    const { api, router } = await montarCampana(async (ruta) => {
      if (ruta.endsWith("/marcar-leida")) {
        return respuesta([lote({ id: 42, viajes_nuevos: 0, leida: true })], { no_leidas: 0 });
      }
      return respuesta([
        lote({
          id: 42,
          cliente_id: 77,
          fecha_viaje_desde: "2026-12-16",
          fecha_viaje_hasta: "2026-12-18",
        }),
      ]);
    });

    const usuario = userEvent.setup();
    await usuario.click(
      await screen.findByRole("button", {
        name: "Planificaciones registradas por clientes: 1 sin leer",
      }),
    );

    const panel = await screen.findByRole("dialog", { name: /Planificaciones/i });
    await usuario.click(within(panel).getByRole("button", { name: /Transportes del Norte/i }));

    await waitFor(() => {
      expect(api).toHaveBeenCalledWith(
        "/api/v2/notificaciones/planificaciones/marcar-leida",
        expect.objectContaining({
          method: "POST",
          body: JSON.stringify({ id: 42 }),
        }),
      );
      expect(screen.queryByRole("dialog", { name: /Planificaciones/i })).toBeNull();
      expect(router.state.location.pathname).toBe("/despacho");
      expect(router.state.location.search).toEqual({
        cliente_id: 77,
        desde: "2026-12-16",
        hasta: "2026-12-18",
      });
    });
  });

  it("R15: en solo_lectura navega a /despacho sin llamar a marcar-leida", async () => {
    const { api, router } = await montarCampana(async () =>
      respuesta(
        [
          lote({
            id: 42,
            cliente_id: 77,
            fecha_viaje_desde: "2026-12-16",
            fecha_viaje_hasta: "2026-12-18",
          }),
        ],
        { solo_lectura: true },
      ),
    );

    const usuario = userEvent.setup();
    await usuario.click(
      await screen.findByRole("button", {
        name: "Planificaciones registradas por clientes: 1 sin leer",
      }),
    );

    const panel = await screen.findByRole("dialog", { name: /Planificaciones/i });
    await usuario.click(within(panel).getByRole("button", { name: /Transportes del Norte/i }));

    await waitFor(() => {
      expect(router.state.location.pathname).toBe("/despacho");
      expect(router.state.location.search).toEqual({
        cliente_id: 77,
        desde: "2026-12-16",
        hasta: "2026-12-18",
      });
    });
    expect(api).not.toHaveBeenCalledWith(
      "/api/v2/notificaciones/planificaciones/marcar-leida",
      expect.anything(),
    );
  });
});

describe("Correcciones: permiso al abrir y fila compartida con aviso", () => {
  it("R14/R16 (corr 5): vuelve a leer permiso de escritorio al abrir el panel", async () => {
    const NotificationOriginal = globalThis.Notification;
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

    try {
      await montarCampana(async () => respuesta([lote()]));
      const usuario = userEvent.setup();
      const boton = await screen.findByRole("button", {
        name: "Planificaciones registradas por clientes: 1 sin leer",
      });

      permisoActual = "denied";
      await usuario.click(boton);

      const panel = await screen.findByRole("dialog", { name: /Planificaciones/i });
      expect(panel.textContent).toContain("Avisos de escritorio bloqueados en el navegador");
    } finally {
      if (NotificationOriginal) {
        Object.defineProperty(globalThis, "Notification", {
          configurable: true,
          writable: true,
          value: NotificationOriginal,
        });
      } else {
        delete (globalThis as Record<string, unknown>).Notification;
      }
    }
  });

  it("R13 (corr 3): en MarcoApp la campana comparte fila con el aviso y no se encoge", async () => {
    await montarConRouter(
      () => (
        <MarcoApp
          usuario={{ nombre: "Ana Pérez" }}
          destinos={[[{ nombre: "Inicio", a: "/inicio", icono: LayoutGrid }]]}
          alAbrirMiCuenta={() => {}}
          alCerrarSesion={() => {}}
          aviso={<p>Aviso de prueba</p>}
          campana={<button type="button">Campana</button>}
        >
          <h1>Contenido</h1>
        </MarcoApp>
      ),
      "/inicio",
    );

    const aviso = screen.getByText("Aviso de prueba");
    const campana = screen.getByRole("button", { name: "Campana" });
    const fila = aviso.parentElement?.parentElement;
    expect(fila?.contains(campana)).toBe(true);
    expect(fila?.className).toContain("flex");
    expect(aviso.parentElement?.className).toContain("flex-1");
    expect(aviso.parentElement?.className).toContain("min-w-0");
    expect(campana.parentElement?.className).toContain("shrink-0");
  });
});

describe("B5/N4/N5/N7/N8: marca, íconos y carga", () => {
  it("R15/B5: si la persona cierra el panel con la marca pendiente, al responder no navega", async () => {
    let resolverMarcado!: (valor: RespuestaPlanificaciones) => void;
    const { router } = await montarCampana(async (ruta) => {
      if (ruta.endsWith("/marcar-leida")) {
        return new Promise<RespuestaPlanificaciones>((resolve) => {
          resolverMarcado = resolve;
        });
      }
      return respuesta([lote({ id: 42 })]);
    });
    const usuario = userEvent.setup();
    await usuario.click(
      await screen.findByRole("button", {
        name: "Planificaciones registradas por clientes: 1 sin leer",
      }),
    );
    const panel = await screen.findByRole("dialog", { name: /Planificaciones/i });
    await usuario.click(within(panel).getByRole("button", { name: /Transportes del Norte/i }));
    await usuario.keyboard("{Escape}");
    expect(screen.queryByRole("dialog", { name: /Planificaciones/i })).toBeNull();

    // La marca responde cuando la persona ya se fue del panel.
    await act(async () => {
      resolverMarcado(
        respuesta([lote({ id: 42, viajes_nuevos: 0, leida: true })], { no_leidas: 0 }),
      );
    });
    await waitFor(() => {
      expect(router.state.location.pathname).toBe("/inicio");
    });
  });

  it("R15/N8: si la marca falla no navega y el panel conserva el lote con el aviso", async () => {
    const { router } = await montarCampana(async (ruta) => {
      if (ruta.endsWith("/marcar-leida")) throw new Error("500 al marcar");
      return respuesta([lote({ id: 42 })]);
    });
    const usuario = userEvent.setup();
    await usuario.click(
      await screen.findByRole("button", {
        name: "Planificaciones registradas por clientes: 1 sin leer",
      }),
    );
    const panel = await screen.findByRole("dialog", { name: /Planificaciones/i });
    await usuario.click(within(panel).getByRole("button", { name: /Transportes del Norte/i }));

    expect(
      await within(panel).findByText(
        "No se pudieron cargar las planificaciones. Reintenta en un momento.",
      ),
    ).toBeTruthy();
    expect(router.state.location.pathname).toBe("/inicio");
    expect(screen.getByRole("dialog", { name: /Planificaciones/i })).toBeTruthy();
  });

  it("R14/N4: «Avisos de escritorio activados» no usa el verde de estado", async () => {
    const NotificationOriginal = globalThis.Notification;
    const mockNotification = vi.fn();
    Object.defineProperty(mockNotification, "permission", { value: "granted", configurable: true });
    Object.defineProperty(globalThis, "Notification", {
      configurable: true,
      writable: true,
      value: mockNotification,
    });
    try {
      await montarCampana(async () => respuesta([lote()]));
      const usuario = userEvent.setup();
      await usuario.click(
        await screen.findByRole("button", {
          name: "Planificaciones registradas por clientes: 1 sin leer",
        }),
      );
      const panel = await screen.findByRole("dialog", { name: /Planificaciones/i });
      const texto = await within(panel).findByText("Avisos de escritorio activados");
      const icono = texto.parentElement?.querySelector("svg");
      expect(icono?.getAttribute("class") ?? "").not.toContain("text-ok");
    } finally {
      if (NotificationOriginal) {
        Object.defineProperty(globalThis, "Notification", {
          configurable: true,
          writable: true,
          value: NotificationOriginal,
        });
      } else {
        delete (globalThis as Record<string, unknown>).Notification;
      }
    }
  });

  it("R14/N5: el chip de nuevos lleva ícono y el aviso de lote nuevo no usa el de éxito", async () => {
    const { router } = await montarCampana(async (ruta) => {
      if (ruta.endsWith("/marcar-leida")) {
        return respuesta([
          lote({ id: 1, viajes_nuevos: 0, leida: true }),
          lote({ id: 2, cliente: "Lote Nuevo", viajes_nuevos: 3 }),
        ]);
      }
      return respuesta([lote({ id: 1, total_viajes: 5, viajes_nuevos: 2 })]);
    });
    const usuario = userEvent.setup();
    await usuario.click(
      await screen.findByRole("button", {
        name: "Planificaciones registradas por clientes: 1 sin leer",
      }),
    );
    const panel = await screen.findByRole("dialog", { name: /Planificaciones/i });
    const chip = await within(panel).findByText("2 nuevos");
    expect(chip.querySelector("svg")).not.toBeNull();

    await usuario.click(within(panel).getByRole("button", { name: /Transportes del Norte/i }));
    await waitFor(() => {
      expect(router.state.location.pathname).toBe("/despacho");
    });
    const aviso = await screen.findByRole("status");
    expect(aviso.textContent).toContain("Lote Nuevo");
    const icono = aviso.querySelector("svg");
    expect(icono?.getAttribute("class") ?? "").toContain("lucide-bell-ring");
    expect(icono?.getAttribute("class") ?? "").not.toContain("lucide-circle-check");
  });

  it("R14/N7: la carga se anuncia una sola vez", async () => {
    await montarCampana(
      () =>
        new Promise<RespuestaPlanificaciones>(() => {
          // Nunca resuelve: el panel queda cargando.
        }),
    );
    const usuario = userEvent.setup();
    await usuario.click(
      await screen.findByRole("button", {
        name: "Planificaciones registradas por clientes",
      }),
    );
    const panel = await screen.findByRole("dialog", { name: /Planificaciones/i });
    expect(await within(panel).findByText("Cargando planificaciones")).toBeTruthy();
    expect(within(panel).getAllByText("Cargando planificaciones")).toHaveLength(1);
  });

  it("R13/N8: 99 sin leer se muestra como «99», no «99+»", async () => {
    await montarCampana(async () => respuesta([lote()], { no_leidas: 99 }));
    const boton = await screen.findByRole("button", {
      name: "Planificaciones registradas por clientes: 99 sin leer",
    });
    expect(boton.textContent).toContain("99");
    expect(boton.textContent).not.toContain("99+");
  });
});

describe("R16/B1 con el marco real: la copia nueva no se traga el aviso", () => {
  const FASE = "/api/v2/fase";
  const LOTES = "/api/v2/notificaciones/planificaciones";
  const faseConRefresco = (ultimo: string) => ({
    estado: 200,
    cuerpo: {
      escritura_nativa: true,
      solo_lectura: false,
      ultimo_refresco: ultimo,
      atrasado: false,
    },
  });
  const listaCon = (extra: NotificacionPlanificacion[]) => ({
    estado: 200,
    cuerpo: respuesta([lote({ id: 1 }), ...extra]),
  });
  const AVISO = "Planificación de Logística Bajío: 3 viajes nuevos";

  it("R16/B1: si la fase responde antes que los lotes, sale un solo aviso", async () => {
    respuestas.set(YO, yo("monitorista"));
    respuestas.set(FASE, faseConRefresco("2026-12-16T10:00:00-06:00"));
    respuestas.set(LOTES, listaCon([]));
    montar("/inicio");

    expect(
      await screen.findByRole("button", {
        name: "Planificaciones registradas por clientes: 1 sin leer",
      }),
    ).toBeTruthy();

    // Copia nueva: primero cambia la fase (el marco desmonta la campana) y ya
    // con eso montan los lotes nuevos.
    respuestas.set(FASE, faseConRefresco("2026-12-16T11:00:00-06:00"));
    respuestas.set(
      LOTES,
      listaCon([lote({ id: 2, cliente_id: 20, cliente: "Logística Bajío", viajes_nuevos: 3 })]),
    );
    fireEvent.focus(window);

    expect(await screen.findByText(AVISO)).toBeTruthy();
    expect(
      await screen.findByRole("button", {
        name: "Planificaciones registradas por clientes: 2 sin leer",
      }),
    ).toBeTruthy();
  });

  it("R16/B1: si los lotes llegan antes que la fase, sale un solo aviso y no se repite al remontar", async () => {
    respuestas.set(YO, yo("monitorista"));
    respuestas.set(FASE, faseConRefresco("2026-12-16T10:00:00-06:00"));
    respuestas.set(LOTES, listaCon([]));
    montar("/inicio");

    expect(
      await screen.findByRole("button", {
        name: "Planificaciones registradas por clientes: 1 sin leer",
      }),
    ).toBeTruthy();

    // Primero llegan los lotes nuevos (aviso), después cambia la fase y el
    // marco remonta la campana con los mismos datos: sin segundo aviso.
    respuestas.set(
      LOTES,
      listaCon([lote({ id: 2, cliente_id: 20, cliente: "Logística Bajío", viajes_nuevos: 3 })]),
    );
    fireEvent(document, new Event("visibilitychange", { bubbles: true }));
    expect(await screen.findByText(AVISO)).toBeTruthy();

    fireEvent.click(screen.getByRole("button", { name: "Cerrar confirmación" }));
    await waitFor(() => {
      expect(screen.queryByText(AVISO)).toBeNull();
    });

    respuestas.set(FASE, faseConRefresco("2026-12-16T11:00:00-06:00"));
    fireEvent.focus(window);
    expect(
      await screen.findByRole("button", {
        name: "Planificaciones registradas por clientes: 2 sin leer",
      }),
    ).toBeTruthy();
    await waitFor(() => {
      expect(document.body.textContent).not.toContain(AVISO);
    });
  });
});

describe("R14/B7: «Reintentar» no repite una marca cuyo error ya no se ve", () => {
  const ERROR = "No se pudieron cargar las planificaciones. Reintenta en un momento.";

  async function montarConFallo() {
    let fallarSondeos = false;
    let conRecienLlegado = false;
    let llamadasMarcarTodas = 0;
    let llamadasSondeo = 0;
    const montada = await montarCampana(async (ruta) => {
      if (ruta.endsWith("/marcar-todas")) {
        llamadasMarcarTodas += 1;
        throw new Error("500 al marcar todas");
      }
      llamadasSondeo += 1;
      if (fallarSondeos) throw new Error("500 al sondear");
      const base = [lote({ id: 1 })];
      return respuesta(
        conRecienLlegado
          ? [...base, lote({ id: 2, cliente: "Recién llegado", viajes_nuevos: 1 })]
          : base,
      );
    });
    return {
      ...montada,
      contarMarcarTodas: () => llamadasMarcarTodas,
      contarSondeos: () => llamadasSondeo,
      soltarRecienLlegado: (valor: boolean) => {
        conRecienLlegado = valor;
      },
      soltarFalloSondeos: (valor: boolean) => {
        fallarSondeos = valor;
      },
    };
  }

  async function pasos(
    montar: () => Promise<Awaited<ReturnType<typeof montarConFallo>>>,
    sinLeerFinal: string,
  ) {
    const { contarMarcarTodas, contarSondeos, soltarRecienLlegado, soltarFalloSondeos } =
      await montar();
    const usuario = userEvent.setup();
    await usuario.click(
      await screen.findByRole("button", {
        name: "Planificaciones registradas por clientes: 1 sin leer",
      }),
    );
    const panel = await screen.findByRole("dialog", { name: /Planificaciones/i });
    // 1. «Marcar todas» falla y su error se ve.
    await usuario.click(within(panel).getByRole("button", { name: "Marcar todas" }));
    expect(await within(panel).findByText(ERROR)).toBeTruthy();
    expect(contarMarcarTodas()).toBe(1);

    // 2. Un sondeo bueno retira el error (y puede traer un lote nuevo).
    soltarRecienLlegado(true);
    fireEvent.focus(window);
    await waitFor(() => {
      expect(within(panel).queryByText(ERROR)).toBeNull();
    });

    // 3. Más tarde un sondeo falla y vuelve un error: el de la consulta.
    soltarFalloSondeos(true);
    fireEvent.focus(window);
    expect(await within(panel).findByText(ERROR)).toBeTruthy();

    // 4. «Reintentar» repite la consulta que se ve fallando, no la marca vieja.
    const sondeosAntes = contarSondeos();
    await usuario.click(within(panel).getByRole("button", { name: "Reintentar" }));
    await waitFor(() => {
      expect(contarSondeos()).toBeGreaterThan(sondeosAntes);
    });
    expect(contarMarcarTodas()).toBe(1);
    expect(document.body.textContent).not.toContain("Planificaciones marcadas como leídas.");
    expect(screen.getByRole("button", { name: sinLeerFinal })).toBeTruthy();
  }

  it("R14/B7: con un lote nuevo llegado tras el fallo, reintentar no vuelve a marcar todas", async () => {
    await pasos(montarConFallo, "Planificaciones registradas por clientes: 2 sin leer");
  });

  it("R14/B7: con un solo lote, reintentar tampoco repite el marcar todas fallido", async () => {
    // El sondeo bueno del paso 2 devuelve el mismo lote: sin lote nuevo.
    const montarUnLote = async () => {
      const montada = await montarConFallo();
      return { ...montada, soltarRecienLlegado: (_valor: boolean) => undefined };
    };
    await pasos(montarUnLote, "Planificaciones registradas por clientes: 1 sin leer");
  });
});

describe("R15/B5 con la aplicación real: marca pendiente y cambio de cuenta o cierre de sesión", () => {
  const FASE_REAL = "/api/v2/fase";
  const LOTES_REAL = "/api/v2/notificaciones/planificaciones";

  async function montarConMarcaPendiente() {
    let rolActual: "monitorista" | "cliente_editor" = "monitorista";
    let resolverMarcado!: (valor: Response) => void;
    const json = (cuerpo: unknown, estado = 200) =>
      new Response(JSON.stringify(cuerpo), {
        status: estado,
        headers: { "Content-Type": "application/json" },
      });
    vi.stubGlobal(
      "fetch",
      vi.fn(async (entrada: RequestInfo | URL) => {
        const url = new URL(entrada instanceof Request ? entrada.url : String(entrada));
        const ruta = url.pathname;
        if (ruta === "/api/v2/auth/yo") return json((yo(rolActual) as { cuerpo: unknown }).cuerpo);
        if (ruta === FASE_REAL)
          return json({
            escritura_nativa: true,
            solo_lectura: false,
            ultimo_refresco: "2026-12-16T10:00:00-06:00",
            atrasado: false,
          });
        if (ruta === LOTES_REAL)
          return json(respuesta([lote({ id: 77, cliente_id: 77 })], { no_leidas: 1 }));
        if (ruta.endsWith("/marcar-leida"))
          return new Promise<Response>((resolve) => {
            resolverMarcado = resolve;
          });
        return json({}, 404);
      }),
    );
    const { router, queryClient } = montar("/inicio");
    const usuario = userEvent.setup();
    await usuario.click(
      await screen.findByRole("button", {
        name: "Planificaciones registradas por clientes: 1 sin leer",
      }),
    );
    const panel = await screen.findByRole("dialog", { name: /Planificaciones/i });
    await usuario.click(within(panel).getByRole("button", { name: /Transportes del Norte/i }));
    return {
      router,
      queryClient,
      cambiarRol: (rol: typeof rolActual) => {
        rolActual = rol;
      },
      responderMarca: () =>
        resolverMarcado(
          json(
            respuesta([lote({ id: 77, cliente_id: 77, viajes_nuevos: 0, leida: true })], {
              no_leidas: 0,
            }),
          ),
        ),
    };
  }

  const sinClavesDeNotificaciones = (queryClient: {
    getQueryCache: () => { findAll: (f: { queryKey: string[] }) => unknown[] };
  }) => queryClient.getQueryCache().findAll({ queryKey: ["notificaciones"] });

  it("R15/B5: cambiar a cliente_editor con la marca pendiente no navega ni repinta la sesión anterior", async () => {
    const { router, queryClient, cambiarRol, responderMarca } = await montarConMarcaPendiente();

    // Cambio de cuenta en la misma pestaña: la campana de monitoreo ya no se monta.
    cambiarRol("cliente_editor");
    falso.poner({ sessionId: "sess_prueba_2", isSignedIn: true });
    await waitFor(() => {
      expect(
        screen.queryByRole("button", { name: /Planificaciones registradas por clientes/ }),
      ).toBeNull();
    });
    const ubicacionAlCambiar = `${router.state.location.pathname}${router.state.location.searchStr}`;

    responderMarca();
    // Se espera a que la respuesta tardía se procese de verdad antes de
    // afirmar: sin eso la aserción de abajo pasaría antes de tiempo y la
    // guarda de `activoRef` quedaría sin probar.
    await act(async () => {
      await new Promise((resolve) => setTimeout(resolve, 250));
    });
    await waitFor(() => {
      expect(sinClavesDeNotificaciones(queryClient)).toHaveLength(0);
    });
    expect(`${router.state.location.pathname}${router.state.location.searchStr}`).toBe(
      ubicacionAlCambiar,
    );
    expect(router.state.location.searchStr).not.toContain("cliente_id");
    expect(document.body.textContent).not.toContain("Planificaciones marcadas como leídas.");
  });

  it("R15/B5: cerrar sesión con la marca pendiente no navega ni repinta la sesión anterior", async () => {
    const { router, queryClient, responderMarca } = await montarConMarcaPendiente();

    await act(async () => {
      await falso.signOut();
    });
    await waitFor(() => {
      expect(router.state.location.pathname).toBe("/entrar");
    });

    responderMarca();
    await act(async () => {
      await new Promise((resolve) => setTimeout(resolve, 250));
    });
    await waitFor(() => {
      expect(sinClavesDeNotificaciones(queryClient)).toHaveLength(0);
    });
    expect(router.state.location.pathname).toBe("/entrar");
    expect(router.state.location.searchStr).not.toContain("cliente_id");
  });
});

describe("N11: íconos de la confirmación", () => {
  it("N11: el éxito de las otras pantallas lleva el ícono de éxito y el aviso de la campana, el de campana", async () => {
    function Consumidor() {
      const avisar = useConfirmacion();
      return (
        <>
          <button type="button" onClick={() => avisar?.("Unidad guardada")}>
            Guardar
          </button>
          <button type="button" onClick={() => avisar?.("Planificaciones nuevas", true)}>
            Avisar
          </button>
        </>
      );
    }
    await montarConRouter(
      () => (
        <Confirmaciones>
          <Consumidor />
        </Confirmaciones>
      ),
      "/inicio",
    );
    const usuario = userEvent.setup();
    const toastDe = (texto: string) =>
      screen.getByText(texto).closest('[role="status"]') as HTMLElement;
    await usuario.click(screen.getByRole("button", { name: "Guardar" }));
    expect(await screen.findByText("Unidad guardada")).toBeTruthy();
    // El Toast va en un portal a document.body: se acota al toast visible
    // porque el anterior puede seguir montado en su salida.
    expect(toastDe("Unidad guardada").querySelector(".lucide-circle-check")).not.toBeNull();
    expect(toastDe("Unidad guardada").querySelector(".lucide-bell-ring")).toBeNull();

    await usuario.click(screen.getByRole("button", { name: "Avisar" }));
    expect(await screen.findByText("Planificaciones nuevas")).toBeTruthy();
    expect(toastDe("Planificaciones nuevas").querySelector(".lucide-bell-ring")).not.toBeNull();
    expect(toastDe("Planificaciones nuevas").querySelector(".lucide-circle-check")).toBeNull();
  });
});

describe("B9 y N13 con la aplicación completa", () => {
  const FASE_REAL = "/api/v2/fase";
  const LOTES_REAL = "/api/v2/notificaciones/planificaciones";

  it("B9: tras fallar una acción y limpiarla un sondeo bueno, fallar la otra acción se ve; luego un fallo de consulta al reintentar solo consulta", async () => {
    let falloLote = true;
    let falloTodas = true;
    let falloConsulta = false;
    let version = 1;
    let getsLotes = 0;
    let postLote = 0;
    let postTodas = 0;

    const json = (cuerpo: unknown, estado = 200) =>
      new Response(JSON.stringify(cuerpo), {
        status: estado,
        headers: { "Content-Type": "application/json" },
      });

    vi.stubGlobal(
      "fetch",
      vi.fn(async (entrada: RequestInfo | URL) => {
        const url = new URL(entrada instanceof Request ? entrada.url : String(entrada));
        const ruta = url.pathname;
        if (ruta === "/api/v2/auth/yo")
          return json((yo("monitorista") as { cuerpo: unknown }).cuerpo);
        if (ruta === FASE_REAL)
          return json({
            escritura_nativa: true,
            solo_lectura: false,
            ultimo_refresco: "2026-12-16T10:00:00-06:00",
            atrasado: false,
          });
        if (ruta === LOTES_REAL) {
          getsLotes += 1;
          await new Promise((r) => setTimeout(r, 10));
          if (falloConsulta) return json({ error: "temporal" }, 500);
          return json(
            respuesta(
              version >= 2
                ? [
                    lote({ id: 1, viajes_nuevos: 2 }),
                    lote({ id: 2, cliente: "Recién llegado", viajes_nuevos: 1 }),
                  ]
                : [lote({ id: 1, viajes_nuevos: 2 })],
              { no_leidas: version >= 2 ? 2 : 1 },
            ),
          );
        }
        if (ruta.endsWith("/marcar-leida")) {
          postLote += 1;
          await new Promise((r) => setTimeout(r, 15));
          if (falloLote) return json({ error: "fallo lote" }, 500);
          return json(
            respuesta([lote({ id: 1, viajes_nuevos: 0, leida: true })], { no_leidas: 0 }),
          );
        }
        if (ruta.endsWith("/marcar-todas")) {
          postTodas += 1;
          await new Promise((r) => setTimeout(r, 15));
          if (falloTodas) return json({ error: "fallo todas" }, 500);
          return json(
            respuesta([lote({ id: 1, viajes_nuevos: 0, leida: true })], { no_leidas: 0 }),
          );
        }
        return json({}, 404);
      }),
    );

    montar("/inicio");
    const usuario = userEvent.setup();
    await usuario.click(
      await screen.findByRole("button", {
        name: "Planificaciones registradas por clientes: 1 sin leer",
      }),
    );
    const panel = await screen.findByRole("dialog", { name: /Planificaciones/i });

    // 1) Falla marcar un lote -> se ve el error.
    await usuario.click(within(panel).getByRole("button", { name: /Transportes del Norte/i }));
    expect(
      await within(panel).findByText(
        "No se pudieron cargar las planificaciones. Reintenta en un momento.",
      ),
    ).toBeTruthy();

    // 2) Un sondeo bueno retira el error.
    fireEvent.focus(window);
    await waitFor(() => {
      expect(
        within(panel).queryByText(
          "No se pudieron cargar las planificaciones. Reintenta en un momento.",
        ),
      ).toBeNull();
    });

    // 3) Falla «Marcar todas» -> el segundo error DEBE verse (fallaba por B9).
    await usuario.click(within(panel).getByRole("button", { name: "Marcar todas" }));
    expect(
      await within(panel).findByText(
        "No se pudieron cargar las planificaciones. Reintenta en un momento.",
      ),
    ).toBeTruthy();

    // 4) Un sondeo bueno retira el error; luego falla marcar un lote -> también DEBE verse.
    fireEvent.focus(window);
    await waitFor(() => {
      expect(
        within(panel).queryByText(
          "No se pudieron cargar las planificaciones. Reintenta en un momento.",
        ),
      ).toBeNull();
    });
    await usuario.click(within(panel).getByRole("button", { name: /Transportes del Norte/i }));
    expect(
      await within(panel).findByText(
        "No se pudieron cargar las planificaciones. Reintenta en un momento.",
      ),
    ).toBeTruthy();

    // 5) Otro sondeo bueno trae un lote nuevo; luego falla la consulta y al pulsar Reintentar solo hay GET (ningún POST).
    version = 2;
    fireEvent.focus(window);
    await waitFor(() => {
      expect(
        within(panel).queryByText(
          "No se pudieron cargar las planificaciones. Reintenta en un momento.",
        ),
      ).toBeNull();
    });
    falloConsulta = true;
    fireEvent.focus(window);
    expect(
      await within(panel).findByText(
        "No se pudieron cargar las planificaciones. Reintenta en un momento.",
      ),
    ).toBeTruthy();

    const getsAntes = getsLotes;
    const postLoteAntes = postLote;
    const postTodasAntes = postTodas;
    falloConsulta = false;
    await usuario.click(within(panel).getByRole("button", { name: "Reintentar" }));
    await waitFor(() => {
      expect(getsLotes).toBeGreaterThan(getsAntes);
    });
    expect(postLote).toBe(postLoteAntes);
    expect(postTodas).toBe(postTodasAntes);
  });

  it("N13 (contexto.idSesion): cambiar de cuenta monitorista con «Marcar todas» pendiente no confirma ni pisa la caché nueva", async () => {
    let resolverTodas: ((v: Response) => void) | null = null;
    const json = (cuerpo: unknown, estado = 200) =>
      new Response(JSON.stringify(cuerpo), {
        status: estado,
        headers: { "Content-Type": "application/json" },
      });

    vi.stubGlobal(
      "fetch",
      vi.fn(async (entrada: RequestInfo | URL) => {
        const url = new URL(entrada instanceof Request ? entrada.url : String(entrada));
        const ruta = url.pathname;
        if (ruta === "/api/v2/auth/yo")
          return json((yo("monitorista") as { cuerpo: unknown }).cuerpo);
        if (ruta === FASE_REAL)
          return json({
            escritura_nativa: true,
            solo_lectura: false,
            ultimo_refresco: "2026-12-16T10:00:00-06:00",
            atrasado: false,
          });
        if (ruta === LOTES_REAL) {
          return json(respuesta([lote({ id: 77, cliente_id: 77 })], { no_leidas: 1 }));
        }
        if (ruta.endsWith("/marcar-todas")) {
          return new Promise<Response>((resolve) => {
            resolverTodas = resolve;
          });
        }
        return json({}, 404);
      }),
    );

    const { queryClient } = montar("/inicio");
    const usuario = userEvent.setup();
    await usuario.click(
      await screen.findByRole("button", {
        name: "Planificaciones registradas por clientes: 1 sin leer",
      }),
    );
    const panel = await screen.findByRole("dialog", { name: /Planificaciones/i });
    await usuario.click(within(panel).getByRole("button", { name: "Marcar todas" }));
    await waitFor(() => {
      expect(resolverTodas).not.toBeNull();
    });

    falso.poner({ sessionId: "sess_prueba_2", isSignedIn: true });
    await waitFor(() => {
      expect(queryClient.getQueryData(claveNotificaciones("sess_prueba_2"))).toBeTruthy();
    });
    resolverTodas!(
      json(respuesta([lote({ id: 77, viajes_nuevos: 0, leida: true })], { no_leidas: 0 })),
    );
    await act(async () => {
      await new Promise((r) => setTimeout(r, 150));
    });
    expect(document.body.textContent).not.toContain("Planificaciones marcadas como leídas.");
    expect(
      (queryClient.getQueryData(claveNotificaciones("sess_prueba_2")) as RespuestaPlanificaciones)
        .no_leidas,
    ).toBe(1);
  });

  it("N13 (activoRef): cambiar a cliente_editor con «Marcar todas» pendiente no confirma ni repinta la caché", async () => {
    let rolActual: "monitorista" | "cliente_editor" = "monitorista";
    let resolverTodas: ((v: Response) => void) | null = null;
    const json = (cuerpo: unknown, estado = 200) =>
      new Response(JSON.stringify(cuerpo), {
        status: estado,
        headers: { "Content-Type": "application/json" },
      });

    vi.stubGlobal(
      "fetch",
      vi.fn(async (entrada: RequestInfo | URL) => {
        const url = new URL(entrada instanceof Request ? entrada.url : String(entrada));
        const ruta = url.pathname;
        if (ruta === "/api/v2/auth/yo") return json((yo(rolActual) as { cuerpo: unknown }).cuerpo);
        if (ruta === FASE_REAL)
          return json({
            escritura_nativa: true,
            solo_lectura: false,
            ultimo_refresco: "2026-12-16T10:00:00-06:00",
            atrasado: false,
          });
        if (ruta === LOTES_REAL) {
          return json(respuesta([lote({ id: 77, cliente_id: 77 })], { no_leidas: 1 }));
        }
        if (ruta.endsWith("/marcar-todas")) {
          return new Promise<Response>((resolve) => {
            resolverTodas = resolve;
          });
        }
        return json({}, 404);
      }),
    );

    const { queryClient } = montar("/inicio");
    const usuario = userEvent.setup();
    await usuario.click(
      await screen.findByRole("button", {
        name: "Planificaciones registradas por clientes: 1 sin leer",
      }),
    );
    const panel = await screen.findByRole("dialog", { name: /Planificaciones/i });
    await usuario.click(within(panel).getByRole("button", { name: "Marcar todas" }));
    await waitFor(() => {
      expect(resolverTodas).not.toBeNull();
    });

    rolActual = "cliente_editor";
    falso.poner({ sessionId: "sess_prueba_3", isSignedIn: true });
    await waitFor(() => {
      expect(
        screen.queryByRole("button", { name: /Planificaciones registradas por clientes/ }),
      ).toBeNull();
    });
    resolverTodas!(
      json(respuesta([lote({ id: 77, viajes_nuevos: 0, leida: true })], { no_leidas: 0 })),
    );
    await act(async () => {
      await new Promise((r) => setTimeout(r, 150));
    });
    expect(document.body.textContent).not.toContain("Planificaciones marcadas como leídas.");
    expect(queryClient.getQueryCache().findAll({ queryKey: ["notificaciones"] })).toHaveLength(0);
  });
});

describe("R12 (mensajes-viaje): sección «Mensajes» de monitoreo", () => {
  const conversacion = (parcial: Partial<ConversacionMensaje> = {}): ConversacionMensaje => ({
    viaje_id: 42,
    folio: "TN-48340",
    cliente: "Transportes del Norte",
    ultimo_mensaje: {
      id: 10,
      autor_nombre: "Ana Ruiz",
      origen: "cliente",
      cuerpo: "Ya cargamos en Planta Silao.",
      created_at: "2026-12-16T10:00:00-06:00",
    },
    no_leidos: 3,
    ...parcial,
  });
  const mensajesDe = (conversaciones: ConversacionMensaje[]): RespuestaMensajes => ({
    conversaciones,
    no_leidos: conversaciones.reduce((acc, c) => acc + c.no_leidos, 0),
    solo_lectura: false,
  });

  it("R12: el panel muestra Planificaciones y Mensajes, y abrir un aviso solo navega al detalle (la marca espera a ver la conversación)", async () => {
    const posts: Array<{ ruta: string; cuerpo: unknown }> = [];
    const { router } = await montarCampana(
      async () => respuesta([lote()]),
      async (ruta, init) => {
        if (init?.method === "POST") {
          posts.push({ ruta, cuerpo: JSON.parse(String(init.body ?? "{}")) });
          return mensajesDe([conversacion({ no_leidos: 0 })]);
        }
        return mensajesDe([conversacion()]);
      },
    );
    const usuario = userEvent.setup();
    await usuario.click(
      await screen.findByRole("button", {
        name: "Planificaciones registradas por clientes: 1 sin leer. Mensajes: 3 sin leer",
      }),
    );
    const panel = await screen.findByRole("dialog", { name: /Planificaciones/i });
    expect(within(panel).getByRole("heading", { name: "Planificaciones" })).toBeTruthy();
    expect(within(panel).getByRole("heading", { name: "Mensajes" })).toBeTruthy();
    // El cliente se ve en las dos secciones (lote y conversación).
    expect(within(panel).getAllByText(/Transportes del Norte/)).toHaveLength(2);

    await usuario.click(await within(panel).findByRole("button", { name: /TN-48340/ }));
    await waitFor(() => expect(router.state.location.pathname).toBe("/viajes/42"));
    // Sin marca al abrir (R12): `ConversacionViaje` marca cuando la
    // conversación se ve en el detalle, hasta el último mensaje mostrado.
    await new Promise((resolve) => setTimeout(resolve, 30));
    expect(posts).toEqual([]);
  });

  it("R12/R13: sin mensajes la sección lo dice y las planificaciones no se vacían si la de mensajes falla", async () => {
    await montarCampana(
      async () => respuesta([lote()]),
      async () => mensajesDe([]),
    );
    const usuario = userEvent.setup();
    await usuario.click(
      await screen.findByRole("button", {
        name: "Planificaciones registradas por clientes: 1 sin leer",
      }),
    );
    let panel = await screen.findByRole("dialog", { name: /Planificaciones/i });
    expect(await within(panel).findByText("Sin mensajes sin leer.")).toBeTruthy();
    expect(within(panel).getByText(/Transportes del Norte/)).toBeTruthy();
    cleanup();

    await montarCampana(
      async () => respuesta([lote()]),
      async () => {
        throw new Error("mensajes rotos");
      },
    );
    await usuario.click(
      await screen.findByRole("button", {
        name: "Planificaciones registradas por clientes: 1 sin leer",
      }),
    );
    panel = await screen.findByRole("dialog", { name: /Planificaciones/i });
    expect(await within(panel).findByText(/No se pudieron cargar los mensajes/)).toBeTruthy();
    // Las planificaciones siguen visibles con su error-con-reintentar aparte.
    expect(within(panel).getByText(/Transportes del Norte/)).toBeTruthy();
  });

  it("R12/M8: «Marcar mensajes» va deshabilitado sin mensajes sin leer y habilitado con ellos", async () => {
    await montarCampana(
      async () => respuesta([lote()]),
      async () => mensajesDe([conversacion({ no_leidos: 0 })]),
    );
    const usuario = userEvent.setup();
    await usuario.click(
      await screen.findByRole("button", {
        name: "Planificaciones registradas por clientes: 1 sin leer",
      }),
    );
    let panel = await screen.findByRole("dialog", { name: /Planificaciones/i });
    expect(within(panel).getByRole("button", { name: "Marcar mensajes" })).toHaveProperty(
      "disabled",
      true,
    );
    cleanup();

    await montarCampana(
      async () => respuesta([lote()]),
      async () => mensajesDe([conversacion({ no_leidos: 2 })]),
    );
    await usuario.click(
      await screen.findByRole("button", {
        name: /Planificaciones registradas por clientes: 1 sin leer. Mensajes: 2 sin leer/,
      }),
    );
    panel = await screen.findByRole("dialog", { name: /Planificaciones/i });
    expect(within(panel).getByRole("button", { name: "Marcar mensajes" })).toHaveProperty(
      "disabled",
      false,
    );
  });

  it("R12/H4: sin sesión ninguna de las dos secciones consulta", async () => {
    let peticionesPlanificaciones = 0;
    let peticionesMensajes = 0;
    await montarCampana(
      async () => {
        peticionesPlanificaciones += 1;
        return respuesta([lote()]);
      },
      async () => {
        peticionesMensajes += 1;
        return mensajesDe([conversacion()]);
      },
      null,
    );
    expect(
      await screen.findByRole("button", { name: "Planificaciones registradas por clientes" }),
    ).toBeTruthy();
    await new Promise((resolve) => setTimeout(resolve, 30));
    expect(peticionesPlanificaciones).toBe(0);
    expect(peticionesMensajes).toBe(0);
  });
});
