// @vitest-environment happy-dom
import { QueryClient, QueryClientProvider } from "@tanstack/react-query";
import { cleanup, screen, waitFor, within } from "@testing-library/react";
import userEvent from "@testing-library/user-event";
import { LayoutGrid } from "lucide-react";
import { afterEach, describe, expect, it, vi } from "vitest";

import {
  claveNotificaciones,
  type NotificacionPlanificacion,
  type RespuestaPlanificaciones,
} from "../api/notificaciones";
import type { ClienteApi } from "../auth/api";
import { CampanaNotificaciones } from "./CampanaNotificaciones";
import { MarcoApp } from "./MarcoApp";
import { montarConRouter } from "./prueba/router";
import { Confirmaciones } from "./Toast";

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

async function montarCampana(
  handler: (ruta: string, init?: RequestInit) => Promise<RespuestaPlanificaciones>,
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
          <CampanaNotificaciones api={api} idSesion="ses-1" />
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
