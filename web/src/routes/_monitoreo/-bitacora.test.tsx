// @vitest-environment happy-dom
// pantalla-bitacora, R5–R13: navegación, validación de búsqueda, tabla de
// eventos, filtros, paginación, estados, debounce de folio y escape de texto.
import { QueryClient, QueryClientProvider } from "@tanstack/react-query";
import {
  RouterProvider,
  createMemoryHistory,
  createRootRouteWithContext,
  createRoute,
  createRouter,
} from "@tanstack/react-router";
import { act, cleanup, render, screen, waitFor, within } from "@testing-library/react";
import userEvent from "@testing-library/user-event";
import { useState } from "react";
import { afterEach, describe, expect, it, vi } from "vitest";

import type { components } from "../../lib/api/tipos";
import type { ClienteApi } from "../../lib/auth/api";
import { DESTINOS_DE_CLIENTE, destinosDeMonitoreo } from "../../lib/navegacion";
import { BitacoraGeneral, type FiltrosBitacora } from "../../lib/ui/BitacoraGeneral";
import { montarConRouter } from "../../lib/ui/prueba/router";
import { Route as RouteBitacora, validarBusquedaBitacora } from "./bitacora";

type PaginaBitacora = components["schemas"]["PaginaBitacora"];
type FacetasBitacora = components["schemas"]["FacetasBitacora"];

afterEach(() => {
  vi.useRealTimers();
  cleanup();
});

const FACETAS: FacetasBitacora = {
  clientes: [
    { id: 1, nombre: "Transportes del Norte" },
    { id: 2, nombre: "Logística Bajío" },
  ],
  usuarios: [
    { id: 7, nombre: "Ana Pérez" },
    { id: 8, nombre: "Carlos Ruiz" },
  ],
  tipos: ["seguimiento", "cliente_creado", "nota_agregada"],
};

const RESPUESTA_BASE: PaginaBitacora = {
  total: 2,
  pagina: 1,
  limite: 50,
  facetas: FACETAS,
  eventos: [
    {
      id: 101,
      instante: "2026-12-16T12:30:00-06:00",
      actor_id: 7,
      actor_nombre: "Ana Pérez",
      accion: "seguimiento",
      entidad: "tramo",
      entidad_id: 501,
      cliente_id: 1,
      cliente_nombre: "Transportes del Norte",
      viaje_id: 42,
      folio: "TN-48291",
      tramo_numero: 2,
      antes: { descarga_real: null },
      despues: { descarga_real: "2026-12-16T12:30:00-06:00" },
      motivo: null,
      regla_proponente: "cita-en-riesgo",
    },
    {
      id: 100,
      instante: "2026-12-16T10:15:00-06:00",
      actor_id: 8,
      actor_nombre: "Carlos Ruiz",
      accion: "cliente_creado",
      entidad: "cliente",
      entidad_id: 9,
      cliente_id: 9,
      cliente_nombre: "Carga Express",
      viaje_id: null,
      folio: null,
      tramo_numero: null,
      antes: null,
      despues: { nombre: "Carga Express" },
      motivo: "Alta de nuevo cliente",
      regla_proponente: null,
    },
  ],
};

async function montar(
  parcial: Partial<{
    datos: PaginaBitacora | undefined;
    cargando: boolean;
    consultando: boolean;
    error: Error | null;
    filtros: FiltrosBitacora;
    alCambiarFiltros: (s: FiltrosBitacora, reemplazar?: boolean) => void;
    alLimpiarFiltros: () => void;
    alReintentar: () => void;
  }> = {},
) {
  const alCambiarFiltros = parcial.alCambiarFiltros ?? vi.fn();
  const alLimpiarFiltros = parcial.alLimpiarFiltros ?? vi.fn();
  const alReintentar = parcial.alReintentar ?? vi.fn();
  const resultado = await montarConRouter(
    () => (
      <BitacoraGeneral
        datos={"datos" in parcial ? parcial.datos : RESPUESTA_BASE}
        cargando={parcial.cargando ?? false}
        consultando={parcial.consultando ?? false}
        error={parcial.error ?? null}
        filtros={parcial.filtros ?? {}}
        alCambiarFiltros={alCambiarFiltros}
        alLimpiarFiltros={alLimpiarFiltros}
        alReintentar={alReintentar}
      />
    ),
    "/bitacora",
  );
  return { resultado, alCambiarFiltros, alLimpiarFiltros, alReintentar };
}

describe("R5: navegación y validación de parámetros", () => {
  it("R5: incluye Bitácora en destinos de monitoreo y nunca en clientes", () => {
    const monitoreo = destinosDeMonitoreo(false, undefined).flat();
    const admin = destinosDeMonitoreo(true, 3).flat();
    const cliente = DESTINOS_DE_CLIENTE.flat();

    expect(monitoreo.some((d) => d.a === "/bitacora" && d.nombre === "Bitácora")).toBe(true);
    expect(admin.some((d) => d.a === "/bitacora" && d.nombre === "Bitácora")).toBe(true);
    expect(cliente.some((d) => d.a === "/bitacora")).toBe(false);
  });

  it("R7: validarBusquedaBitacora conserva folios numéricos y ceros a la izquierda, y rechaza fechas imposibles", () => {
    expect(
      validarBusquedaBitacora({
        desde: "2026-12-01",
        hasta: "2026-12-16",
        folio: "  TN-48291  ",
        cliente: "12",
        usuario: 7,
        tipo: "seguimiento",
        pagina: "2",
      }),
    ).toEqual({
      desde: "2026-12-01",
      hasta: "2026-12-16",
      folio: "TN-48291",
      cliente: 12,
      usuario: 7,
      tipo: "seguimiento",
      pagina: 2,
    });

    // Folios numéricos (como los convierte TanStack Router) y con ceros a la izquierda
    expect(validarBusquedaBitacora({ folio: 48291, tipo: 123 })).toEqual(
      expect.objectContaining({ folio: 48291, tipo: 123 }),
    );
    expect(validarBusquedaBitacora({ folio: "00123" })).toEqual(
      expect.objectContaining({ folio: "00123" }),
    );

    // Fechas imposibles como 2026-02-30 o 2026-04-31 se descartan, y página > 10000
    expect(
      validarBusquedaBitacora({
        desde: "2026-02-30",
        hasta: "2026-04-31",
        folio: "   ",
        cliente: "-5",
        usuario: "abc",
        pagina: 10001,
      }),
    ).toEqual({
      desde: undefined,
      hasta: undefined,
      folio: undefined,
      cliente: undefined,
      usuario: undefined,
      tipo: undefined,
      pagina: undefined,
    });
  });
});

describe("R6–R9: tabla de BitácoraGeneral, filtros y paginación", () => {
  it("R6 y R8: dibuja columnas de tabla, enlace a viaje y «—» en evento administrativo", async () => {
    await montar();
    const tabla = screen.getByRole("table", { name: "Tabla de eventos de bitácora" });
    const encabezados = within(tabla)
      .getAllByRole("columnheader")
      .map((el) => el.textContent);
    expect(encabezados).toEqual(["Hora", "Folio", "Cliente", "Evento", "Usuario", "Cambios"]);

    const enlaceViaje = within(tabla).getByRole("link", { name: "TN-48291" });
    expect(enlaceViaje.getAttribute("href")).toBe("/viajes/42");
    expect(within(tabla).getByText("Transportes del Norte")).toBeTruthy();
    expect(within(tabla).getByText(/Tramo 2/)).toBeTruthy();
    expect(within(tabla).getByText("Regla: cita-en-riesgo")).toBeTruthy();
    expect(within(tabla).getByText("Descarga real: — → 16/12/2026 12:30")).toBeTruthy();

    expect(within(tabla).getByText("Cliente creado")).toBeTruthy();
    expect(within(tabla).getByText("Carga Express")).toBeTruthy();
    expect(within(tabla).getByText("Motivo: Alta de nuevo cliente")).toBeTruthy();
    expect(within(tabla).getByText("—")).toBeTruthy();

    expect(screen.queryByRole("button", { name: /Añadir nota/i })).toBeNull();
    expect(screen.queryByText(/Nuevo viaje/i)).toBeNull();
  });

  it("R8 y R13: escapa HTML literalmente sin interpretarlo y parte textos largos", async () => {
    await montar({
      datos: {
        ...RESPUESTA_BASE,
        total: 1,
        eventos: [
          {
            ...RESPUESTA_BASE.eventos[0]!,
            actor_nombre: "OperadorConNombreMuyLargoSinEspaciosParaProbarDesborde",
            motivo: '<script>alert("xss")</script> texto largo',
            despues: { texto: "<b>no html</b>" },
            accion: "nota_agregada",
          },
        ],
      },
    });
    expect(screen.getByText("1 evento")).toBeTruthy();
    expect(
      screen.getByText('<script>alert("xss")</script> texto largo', { exact: false }),
    ).toBeTruthy();
    expect(screen.getByText("<b>no html</b>")).toBeTruthy();
    expect(document.querySelector("script")).toBeNull();
  });

  it("R7: filtros sincronizados y botón Limpiar filtros cuando hay filtro activo", async () => {
    const { alCambiarFiltros, alLimpiarFiltros } = await montar({
      filtros: { tipo: "seguimiento" },
    });
    const usuario = userEvent.setup();

    await usuario.selectOptions(screen.getByLabelText("Cliente"), "2");
    expect(alCambiarFiltros).toHaveBeenCalledWith(
      expect.objectContaining({ cliente: 2, tipo: "seguimiento", pagina: undefined }),
    );

    await usuario.click(screen.getByRole("button", { name: "Limpiar filtros" }));
    expect(alLimpiarFiltros).toHaveBeenCalledTimes(1);
  });

  it("R9: muestra conteo de eventos y paginación sincronizada", async () => {
    const { alCambiarFiltros } = await montar({
      datos: { ...RESPUESTA_BASE, total: 120, pagina: 2, limite: 50 },
      filtros: { pagina: 2 },
    });
    expect(screen.getByText("120 eventos")).toBeTruthy();
    expect(screen.getByText("Página 2 de 3")).toBeTruthy();

    const usuario = userEvent.setup();
    await usuario.click(screen.getByRole("button", { name: "Página anterior" }));
    expect(alCambiarFiltros).toHaveBeenCalledWith(expect.objectContaining({ pagina: undefined }));

    await usuario.click(screen.getByRole("button", { name: "Página siguiente" }));
    expect(alCambiarFiltros).toHaveBeenCalledWith(expect.objectContaining({ pagina: 3 }));
  });
});

describe("R10–R12: estados cargando, vacío, error y rango invertido", () => {
  it("R10: muestra Esqueleto solo en la carga inicial sin datos", async () => {
    await montar({ datos: undefined, cargando: true });
    expect(screen.getByText("Cargando filtros de la bitácora")).toBeTruthy();
    expect(screen.getByText("Cargando eventos de la bitácora")).toBeTruthy();
  });

  it("R11: muestra mensajes de vacío con y sin filtros activos", async () => {
    await montar({
      datos: { eventos: [], total: 0, pagina: 1, limite: 50, facetas: FACETAS },
      filtros: {},
    });
    expect(screen.getByText("0 eventos")).toBeTruthy();
    expect(screen.getByText("Aún no hay eventos registrados en la bitácora.")).toBeTruthy();

    cleanup();
    await montar({
      datos: { eventos: [], total: 0, pagina: 1, limite: 50, facetas: FACETAS },
      filtros: { folio: "NO-EXISTE" },
    });
    expect(screen.getByText("No hay eventos que coincidan con estos filtros.")).toBeTruthy();
    expect(screen.getAllByRole("button", { name: "Limpiar filtros" }).length).toBeGreaterThan(0);
  });

  it("R12: ante error conserva la barra de filtros visible y muestra Aviso en lugar de la tabla", async () => {
    const { alReintentar } = await montar({
      datos: undefined,
      error: new Error("Fallo de red"),
      filtros: { folio: "TN-48291" },
    });
    expect(screen.getByLabelText("Folio")).toBeTruthy();
    expect(screen.getByLabelText("Desde")).toBeTruthy();

    const alerta = screen.getByRole("alert");
    expect(alerta.textContent).toContain(
      "No pudimos cargar la bitácora. Revisa tu conexión o vuelve a intentarlo.",
    );
    const usuario = userEvent.setup();
    await usuario.click(screen.getByRole("button", { name: "Reintentar" }));
    expect(alReintentar).toHaveBeenCalledTimes(1);
  });

  it("R7: con rango de fechas invertido muestra error del campo y conserva la tabla anterior sin mostrar 0 eventos", async () => {
    await montar({
      datos: RESPUESTA_BASE,
      filtros: { desde: "2026-12-20", hasta: "2026-12-10" },
    });
    expect(screen.getByText("La fecha hasta debe ser igual o posterior a desde.")).toBeTruthy();
    expect(screen.getByRole("table", { name: "Tabla de eventos de bitácora" })).toBeTruthy();
    expect(screen.queryByText("0 eventos")).toBeNull();
  });
});

describe("R7 y R10: ruta real /_monitoreo/bitacora conserva foco en Folio y espera 300 ms", () => {
  it("mantiene el foco en Folio al escribir letra por letra y hace una sola consulta final", async () => {
    const llamadas: Array<{ folio?: string | undefined }> = [];
    const api = {
      GET: vi.fn(
        async (
          _ruta: string,
          opciones?: { params?: { query?: { folio?: string } } },
        ): Promise<{ data: PaginaBitacora }> => {
          const folio = opciones?.params?.query?.folio;
          llamadas.push({ folio });
          await new Promise((resolver) => setTimeout(resolver, 40));
          return { data: RESPUESTA_BASE };
        },
      ),
    } as unknown as ClienteApi;

    const rootRoute = createRootRouteWithContext<{
      auth: { api: ClienteApi };
    }>()();
    const monitoreoRoute = createRoute({
      getParentRoute: () => rootRoute,
      id: "_monitoreo",
    });
    const bitacoraRoute = createRoute({
      getParentRoute: () => monitoreoRoute,
      path: "/bitacora",
      validateSearch: validarBusquedaBitacora,
      component: RouteBitacora.options.component!,
    });
    const routeTree = rootRoute.addChildren([monitoreoRoute.addChildren([bitacoraRoute])]);
    const router = createRouter({
      routeTree,
      history: createMemoryHistory({ initialEntries: ["/bitacora"] }),
      context: { auth: { api } },
    });
    const queryClient = new QueryClient({
      defaultOptions: { queries: { retry: false } },
    });

    await router.load();
    render(
      <QueryClientProvider client={queryClient}>
        <RouterProvider router={router} />
      </QueryClientProvider>,
    );

    const campoFolio = await screen.findByLabelText("Folio");
    await screen.findByRole("table", { name: "Tabla de eventos de bitácora" });
    llamadas.length = 0;

    const usuario = userEvent.setup();
    await usuario.click(campoFolio);
    await usuario.type(campoFolio, "TN48");

    expect(document.activeElement).toBe(campoFolio);
    expect((campoFolio as HTMLInputElement).value).toBe("TN48");

    await act(async () => {
      await new Promise((resolver) => setTimeout(resolver, 380));
    });

    await waitFor(() => {
      expect(llamadas.some((c) => c.folio === "TN48")).toBe(true);
    });
    expect(llamadas).toHaveLength(1);
    expect(document.activeElement).toBe(campoFolio);
  });

  it("no pierde cambios de Cliente hechos antes de vencer los 300 ms del Folio", async () => {
    vi.useFakeTimers({ shouldAdvanceTime: true });
    const cambios: FiltrosBitacora[] = [];
    function Contenedor() {
      const [filtrosActuales, setFiltrosActuales] = useState<FiltrosBitacora>({});
      return (
        <BitacoraGeneral
          datos={RESPUESTA_BASE}
          cargando={false}
          error={null}
          filtros={filtrosActuales}
          alCambiarFiltros={(siguiente) => {
            setFiltrosActuales(siguiente);
            cambios.push(siguiente);
          }}
          alLimpiarFiltros={vi.fn()}
          alReintentar={vi.fn()}
        />
      );
    }
    await montarConRouter(() => <Contenedor />, "/bitacora");

    const usuario = userEvent.setup({ advanceTimers: vi.advanceTimersByTime });
    await usuario.type(screen.getByLabelText("Folio"), "TN48");
    await usuario.selectOptions(screen.getByLabelText("Cliente"), "2");

    await act(async () => {
      vi.advanceTimersByTime(350);
    });

    expect(cambios.at(-1)).toEqual(
      expect.objectContaining({ folio: "TN48", cliente: 2, pagina: undefined }),
    );
  });

  it("pide facetas aparte con limite=1; si fallan las facetas la tabla funciona, y si falla la tabla las facetas sobreviven", async () => {
    const llamadas: Array<Record<string, unknown>> = [];
    let fallarEventos = false;
    let fallarFacetas = true;

    const api = {
      GET: vi.fn(
        async (
          _ruta: string,
          opciones?: { params?: { query?: Record<string, unknown> } },
        ): Promise<{ data: PaginaBitacora }> => {
          const q = opciones?.params?.query ?? {};
          llamadas.push(q);
          if (q.incluir_facetas) {
            if (fallarFacetas) throw new Error("Error en facetas");
            return { data: { eventos: [], total: 2, pagina: 1, limite: 1, facetas: FACETAS } };
          }
          if (fallarEventos) throw new Error("Error en eventos");
          const { facetas: _f, ...sinFacetas } = RESPUESTA_BASE;
          return { data: sinFacetas };
        },
      ),
    } as unknown as ClienteApi;

    const rootRoute = createRootRouteWithContext<{ auth: { api: ClienteApi } }>()();
    const monitoreoRoute = createRoute({ getParentRoute: () => rootRoute, id: "_monitoreo" });
    const bitacoraRoute = createRoute({
      getParentRoute: () => monitoreoRoute,
      path: "/bitacora",
      validateSearch: validarBusquedaBitacora,
      component: RouteBitacora.options.component!,
    });
    const router = createRouter({
      routeTree: rootRoute.addChildren([monitoreoRoute.addChildren([bitacoraRoute])]),
      history: createMemoryHistory({ initialEntries: ["/bitacora"] }),
      context: { auth: { api } },
    });
    const queryClient = new QueryClient({ defaultOptions: { queries: { retry: false } } });

    await router.load();
    render(
      <QueryClientProvider client={queryClient}>
        <RouterProvider router={router} />
      </QueryClientProvider>,
    );

    // Aunque fallen las facetas, la tabla carga y no envía incluir_facetas
    await screen.findByRole("table", { name: "Tabla de eventos de bitácora" });
    const consultaFacetas = llamadas.find((q) => q.incluir_facetas === true);
    const consultaEventos = llamadas.find((q) => q.incluir_facetas === undefined);
    expect(consultaFacetas).toEqual(expect.objectContaining({ limite: 1, incluir_facetas: true }));
    expect(consultaEventos).toBeTruthy();

    // Ahora cargan facetas y falla la tabla: las opciones de Cliente siguen disponibles
    fallarFacetas = false;
    fallarEventos = true;
    await queryClient.invalidateQueries({ queryKey: ["bitacora"] });

    await screen.findByRole("alert");
    expect(screen.getByRole("option", { name: "Logística Bajío" })).toBeTruthy();
  });

  it("R9: si total > 0 y la página queda vacía, ofrece volver a la última página en vez de decir que no hay coincidencias", async () => {
    const alCambiarFiltros = vi.fn();
    await montar({
      datos: { eventos: [], total: 120, pagina: 5, limite: 50 },
      filtros: { pagina: 5 },
      alCambiarFiltros,
    });
    expect(screen.queryByText("No hay eventos que coincidan con estos filtros.")).toBeNull();
    const boton = screen.getByRole("button", { name: /última página/i });
    const usuario = userEvent.setup();
    await usuario.click(boton);
    expect(alCambiarFiltros).toHaveBeenCalledWith(expect.objectContaining({ pagina: 3 }));
  });
});

describe("B3/N3/N4: error inicial, espacio en Folio e historial", () => {
  it("B3/R10 R12: tras un error inicial, cambiar un filtro conserva la barra, el foco y lo escrito", async () => {
    function Contenedor() {
      const [fase, setFase] = useState<"error" | "cargando">("error");
      const [filtrosActuales, setFiltrosActuales] = useState<FiltrosBitacora>({ tipo: "gps" });
      return (
        <BitacoraGeneral
          datos={undefined}
          cargando={fase === "cargando"}
          error={fase === "error" ? new Error("500") : null}
          filtros={filtrosActuales}
          alCambiarFiltros={(siguiente) => {
            setFiltrosActuales(siguiente);
            setFase("cargando");
          }}
          alLimpiarFiltros={() => setFiltrosActuales({})}
          alReintentar={() => setFase("cargando")}
        />
      );
    }
    await montarConRouter(() => <Contenedor />, "/bitacora?tipo=gps");
    const usuario = userEvent.setup();
    const campoFolio = await screen.findByLabelText("Folio");
    await usuario.click(campoFolio);
    await usuario.type(campoFolio, "TN");
    await act(async () => {
      await new Promise((resolver) => setTimeout(resolver, 380));
    });
    expect((screen.getByLabelText("Folio") as HTMLInputElement).value).toBe("TN");
    expect(document.activeElement).toBe(screen.getByLabelText("Folio"));
    expect(screen.getByLabelText("Tipo")).toBeTruthy();
  });

  it("N3/R7: una pausa después de un espacio en Folio no borra el espacio", async () => {
    vi.useFakeTimers({ shouldAdvanceTime: true });
    const cambios: FiltrosBitacora[] = [];
    function Contenedor() {
      const [filtrosActuales, setFiltrosActuales] = useState<FiltrosBitacora>({});
      return (
        <BitacoraGeneral
          datos={RESPUESTA_BASE}
          cargando={false}
          error={null}
          filtros={filtrosActuales}
          alCambiarFiltros={(siguiente) => {
            setFiltrosActuales(siguiente);
            cambios.push(siguiente);
          }}
          alLimpiarFiltros={vi.fn()}
          alReintentar={vi.fn()}
        />
      );
    }
    await montarConRouter(() => <Contenedor />, "/bitacora");
    const usuario = userEvent.setup({ advanceTimers: vi.advanceTimersByTime });
    const campo = screen.getByLabelText("Folio") as HTMLInputElement;
    await usuario.type(campo, "TN ");
    await act(async () => {
      vi.advanceTimersByTime(350);
    });
    expect(campo.value).toBe("TN ");
    await usuario.type(campo, "48");
    await act(async () => {
      vi.advanceTimersByTime(350);
    });
    expect(cambios.at(-1)?.folio).toBe("TN 48");
  });

  it("N4/R13: el número de páginas no pasa de 10000 y en la última pide acotar los filtros", async () => {
    await montar({
      datos: { ...RESPUESTA_BASE, total: 600_000, pagina: 10_000, limite: 50 },
      filtros: { pagina: 10_000 },
    });
    expect(screen.getByText("Página 10000 de 10000")).toBeTruthy();
    expect(
      (screen.getByRole("button", { name: "Página siguiente" }) as HTMLButtonElement).disabled,
    ).toBe(true);
    expect(
      screen.getByText(
        "Hay más de 10 000 páginas. Acota los filtros para ver eventos más antiguos.",
      ),
    ).toBeTruthy();
  });

  it("N2/R9: la paginación deja entrada en el historial y «Atrás» regresa a la página 1", async () => {
    const api = {
      GET: vi.fn(
        async (
          _ruta: string,
          opciones?: { params?: { query?: { pagina?: number } } },
        ): Promise<{ data: PaginaBitacora }> => ({
          data: {
            ...RESPUESTA_BASE,
            total: 200,
            pagina: opciones?.params?.query?.pagina ?? 1,
          },
        }),
      ),
    } as unknown as ClienteApi;
    const rootRoute = createRootRouteWithContext<{ auth: { api: ClienteApi } }>()();
    const monitoreoRoute = createRoute({ getParentRoute: () => rootRoute, id: "_monitoreo" });
    const bitacoraRoute = createRoute({
      getParentRoute: () => monitoreoRoute,
      path: "/bitacora",
      validateSearch: validarBusquedaBitacora,
      component: RouteBitacora.options.component!,
    });
    const router = createRouter({
      routeTree: rootRoute.addChildren([monitoreoRoute.addChildren([bitacoraRoute])]),
      history: createMemoryHistory({ initialEntries: ["/bitacora"] }),
      context: { auth: { api } },
    });
    const queryClient = new QueryClient({ defaultOptions: { queries: { retry: false } } });
    await router.load();
    render(
      <QueryClientProvider client={queryClient}>
        <RouterProvider router={router} />
      </QueryClientProvider>,
    );
    const usuario = userEvent.setup();
    await usuario.click(await screen.findByRole("button", { name: "Página siguiente" }));
    expect(await screen.findByText("Página 2 de 4")).toBeTruthy();
    await act(async () => {
      router.history.back();
    });
    expect(await screen.findByText("Página 1 de 4")).toBeTruthy();
  });
});

describe("N3-web2: el espacio en Folio sobrevive a la navegación real", () => {
  it("N3/R10: durante toda la espera el campo nunca pierde lo escrito; limpiar sí lo vacía", async () => {
    vi.useFakeTimers({ shouldAdvanceTime: true });
    const foliosPedidos: Array<string | undefined> = [];
    const api = {
      GET: vi.fn(
        async (
          _ruta: string,
          opciones?: { params?: { query?: { folio?: string } } },
        ): Promise<{ data: PaginaBitacora }> => {
          foliosPedidos.push(opciones?.params?.query?.folio);
          return { data: RESPUESTA_BASE };
        },
      ),
    } as unknown as ClienteApi;
    const rootRoute = createRootRouteWithContext<{ auth: { api: ClienteApi } }>()();
    const monitoreoRoute = createRoute({ getParentRoute: () => rootRoute, id: "_monitoreo" });
    const bitacoraRoute = createRoute({
      getParentRoute: () => monitoreoRoute,
      path: "/bitacora",
      validateSearch: validarBusquedaBitacora,
      component: RouteBitacora.options.component!,
    });
    const router = createRouter({
      routeTree: rootRoute.addChildren([monitoreoRoute.addChildren([bitacoraRoute])]),
      history: createMemoryHistory({ initialEntries: ["/bitacora"] }),
      context: { auth: { api } },
    });
    const queryClient = new QueryClient({ defaultOptions: { queries: { retry: false } } });
    await router.load();
    render(
      <QueryClientProvider client={queryClient}>
        <RouterProvider router={router} />
      </QueryClientProvider>,
    );
    const usuario = userEvent.setup({ advanceTimers: vi.advanceTimersByTime });
    const campo = (await screen.findByLabelText("Folio")) as HTMLInputElement;
    await usuario.click(campo);
    await usuario.type(campo, "TN ");
    expect(campo.value).toBe("TN ");
    await act(async () => {
      vi.advanceTimersByTime(350);
    });
    expect(campo.value).toBe("TN ");
    await waitFor(() => {
      expect(router.state.location.search).toEqual(expect.objectContaining({ folio: "TN" }));
    });
    expect(campo.value).toBe("TN ");
    await usuario.type(campo, "48");
    await act(async () => {
      vi.advanceTimersByTime(350);
    });
    expect(campo.value).toBe("TN 48");
    await waitFor(() => {
      expect(foliosPedidos).toContain("TN 48");
    });
    await usuario.click(await screen.findByRole("button", { name: "Limpiar filtros" }));
    await waitFor(() => {
      expect(campo.value).toBe("");
    });
  });

  it("M1/R7: cambiar URL por otra vía antes de 300 ms cancela el temporizador de Folio y limpia el campo", async () => {
    vi.useFakeTimers({ shouldAdvanceTime: true });
    const cambios: Array<FiltrosBitacora> = [];
    let actualizarExterno: ((f: FiltrosBitacora) => void) | null = null;
    function Contenedor() {
      const [filtros, setFiltros] = useState<FiltrosBitacora>({ folio: "ABC" });
      actualizarExterno = setFiltros;
      return (
        <BitacoraGeneral
          datos={RESPUESTA_BASE}
          cargando={false}
          error={null}
          filtros={filtros}
          alCambiarFiltros={(siguiente) => {
            setFiltros(siguiente);
            cambios.push(siguiente);
          }}
          alLimpiarFiltros={vi.fn()}
          alReintentar={vi.fn()}
        />
      );
    }
    await montarConRouter(() => <Contenedor />, "/bitacora?folio=ABC");
    const usuario = userEvent.setup({ advanceTimers: vi.advanceTimersByTime });
    const campo = screen.getByLabelText("Folio") as HTMLInputElement;
    await usuario.clear(campo);
    await usuario.type(campo, "XYZ");
    await act(async () => {
      actualizarExterno?.({});
    });
    expect(campo.value).toBe("");
    await act(async () => {
      vi.advanceTimersByTime(350);
    });
    expect(cambios).toEqual([]);
  });

  it("M1/R7: limpiar filtros durante una navegación lenta limpia folioPendienteRef", async () => {
    vi.useFakeTimers({ shouldAdvanceTime: true });
    let navegarA: ((f: FiltrosBitacora) => void) | null = null;
    function Contenedor() {
      const [filtros, setFiltros] = useState<FiltrosBitacora>({ cliente: 1 });
      navegarA = setFiltros;
      return (
        <BitacoraGeneral
          datos={RESPUESTA_BASE}
          cargando={false}
          error={null}
          filtros={filtros}
          alCambiarFiltros={vi.fn()}
          alLimpiarFiltros={() => setFiltros({})}
          alReintentar={vi.fn()}
        />
      );
    }
    await montarConRouter(() => <Contenedor />, "/bitacora");
    const usuario = userEvent.setup({ advanceTimers: vi.advanceTimersByTime });
    const campo = screen.getByLabelText("Folio") as HTMLInputElement;
    await usuario.type(campo, "TN ");
    await act(async () => {
      vi.advanceTimersByTime(350);
    });
    await usuario.click(screen.getByRole("button", { name: "Limpiar filtros" }));
    expect(campo.value).toBe("");
    // Si después llega ?folio=TN desde la URL, la URL debe mandar y actualizar el campo.
    await act(async () => {
      navegarA?.({ folio: "TN" });
    });
    expect(campo.value).toBe("TN");
  });

  it("M2/R8: muestra entidad_nombre junto al evento solo cuando llega", async () => {
    await montar({
      datos: {
        ...RESPUESTA_BASE,
        total: 2,
        eventos: [
          {
            ...RESPUESTA_BASE.eventos[0]!,
            id: 10,
            accion: "usuario_desactivado",
            entidad: "usuario",
            entidad_id: 88,
            entidad_nombre: "Juan Pérez",
            tramo_numero: null,
            viaje_id: null,
            folio: null,
            cliente_id: null,
            cliente_nombre: null,
          },
          {
            ...RESPUESTA_BASE.eventos[0]!,
            id: 11,
            accion: "usuario_desactivado",
            entidad: "usuario",
            entidad_id: 999,
            tramo_numero: null,
            viaje_id: null,
            folio: null,
            cliente_id: null,
            cliente_nombre: null,
          },
        ],
      },
    });
    expect(screen.getByText(/· Juan Pérez/)).toBeTruthy();
  });

  it("unión 15: una baja de operador del portal se lee con el nombre del operador, aunque el cambio no lo diga", async () => {
    await montar({
      datos: {
        ...RESPUESTA_BASE,
        total: 1,
        eventos: [
          {
            ...RESPUESTA_BASE.eventos[0]!,
            id: 20,
            accion: "operador_baja",
            entidad: "operador",
            entidad_id: 21,
            entidad_nombre: "Juan Pérez",
            antes: { activo: true },
            despues: { activo: false },
            tramo_numero: null,
            viaje_id: null,
            folio: null,
          },
        ],
      },
    });
    expect(screen.getByText(/Operador dado de baja/)).toBeTruthy();
    expect(screen.getByText(/· Juan Pérez/)).toBeTruthy();
  });

  it("M4/N5/R7/R13: limpiar cancela temporizador, escribir usa replace=true, y el salto de línea aplica en folio, cambios y usuario", async () => {
    vi.useFakeTimers({ shouldAdvanceTime: true });
    const llamadas: Array<{ filtros: FiltrosBitacora; reemplazar?: boolean | undefined }> = [];
    await montar({
      filtros: { cliente: 1 },
      alCambiarFiltros: (filtros, reemplazar) => {
        llamadas.push({ filtros, reemplazar });
      },
      datos: {
        ...RESPUESTA_BASE,
        total: 1,
        eventos: [
          {
            ...RESPUESTA_BASE.eventos[0]!,
            folio: "TN-" + "9".repeat(70),
            actor_nombre: "Administrador",
            antes: { nota: "a".repeat(60) },
            despues: { nota: "b".repeat(60) },
          },
        ],
      },
    });
    const usuario = userEvent.setup({ advanceTimers: vi.advanceTimersByTime });
    const campo = screen.getByLabelText("Folio") as HTMLInputElement;
    await usuario.type(campo, "ABC");
    await usuario.click(screen.getByRole("button", { name: "Limpiar filtros" }));
    expect(campo.value).toBe("");
    await act(async () => {
      vi.advanceTimersByTime(350);
    });
    expect(llamadas).toEqual([]);

    await usuario.type(campo, "DEF");
    await act(async () => {
      vi.advanceTimersByTime(350);
    });
    expect(llamadas.at(-1)).toEqual({
      filtros: { cliente: 1, folio: "DEF", pagina: undefined },
      reemplazar: true,
    });

    const enlaceFolio = screen.getByRole("link", { name: "TN-" + "9".repeat(70) });
    expect(enlaceFolio.className).toContain("wrap-anywhere");
    const lineaCambio = screen.getByText(new RegExp("b".repeat(40)));
    expect(lineaCambio.className).toContain("wrap-anywhere");
    const actor = screen.getByText("Administrador");
    expect(actor.className).not.toContain("wrap-anywhere");
    expect(actor.className).toContain("break-words");
  });

  it("M5/R10: al reintentar tras un error inicial muestra el esqueleto de carga", async () => {
    let reintentarContenedor: (() => void) | null = null;
    function Contenedor() {
      const [estado, setEstado] = useState<{ cargando: boolean; error: Error | null }>({
        cargando: false,
        error: new Error("fallo"),
      });
      reintentarContenedor = () => setEstado({ cargando: true, error: null });
      return (
        <BitacoraGeneral
          datos={undefined}
          cargando={estado.cargando}
          error={estado.error}
          filtros={{}}
          alCambiarFiltros={vi.fn()}
          alLimpiarFiltros={vi.fn()}
          alReintentar={() => reintentarContenedor?.()}
        />
      );
    }
    await montarConRouter(() => <Contenedor />, "/bitacora");
    expect(screen.getByRole("button", { name: "Reintentar" })).toBeTruthy();
    await act(async () => {
      reintentarContenedor?.();
    });
    expect(screen.getByText("Cargando eventos de la bitácora")).toBeTruthy();
  });

  it("B5/R8: en BitácoraGeneral notas, nombres, instrucciones, GPS heredado con «[» y origen libre se muestran literales", async () => {
    await montar({
      datos: {
        ...RESPUESTA_BASE,
        total: 3,
        eventos: [
          {
            ...RESPUESTA_BASE.eventos[0]!,
            id: 21,
            accion: "registrar_incidencia",
            antes: null,
            despues: {
              notas: "[URGENTE] Llanta trasera, se avisó al cliente",
              instrucciones: "{ver correo}",
            },
          },
          {
            ...RESPUESTA_BASE.eventos[0]!,
            id: 22,
            accion: "cliente_renombrado",
            antes: { nombre: "[Norte] SA" },
            despues: { nombre: "[Norte] SA de CV" },
          },
          {
            ...RESPUESTA_BASE.eventos[0]!,
            id: 23,
            accion: "gps",
            antes: { id: 12, gps_estado: "[Patio] Carr. 57" },
            despues: { id: 12, gps_estado: "Carr. 57 km 180, Qro." },
          },
          {
            ...RESPUESTA_BASE.eventos[0]!,
            id: 24,
            accion: "solicitud_creada",
            antes: { origen: "PATIO_NORTE", notas: "[1,2]" },
            despues: { origen: "PATIO_SUR", notas: "[1,2]" },
          },
        ],
      },
    });
    expect(screen.getByText(/\[URGENTE\] Llanta trasera, se avisó al cliente/)).toBeTruthy();
    expect(screen.getByText(/\{ver correo\}/)).toBeTruthy();
    expect(screen.getByText(/\[Norte\] SA → \[Norte\] SA de CV/)).toBeTruthy();
    expect(screen.getByText(/\[Patio\] Carr\. 57/)).toBeTruthy();
    expect(screen.getByText(/PATIO_NORTE → PATIO_SUR/)).toBeTruthy();
  });

  it("M11/R7: escribir en Folio y cambiar Tipo antes de 300 ms conserva lo escrito y aplica ambos filtros", async () => {
    vi.useFakeTimers({ shouldAdvanceTime: true });
    const cambios: FiltrosBitacora[] = [];
    function Contenedor() {
      const [filtros, setFiltros] = useState<FiltrosBitacora>({});
      return (
        <BitacoraGeneral
          datos={RESPUESTA_BASE}
          facetas={{ clientes: [], usuarios: [], tipos: ["gps", "seguimiento"] }}
          cargando={false}
          error={null}
          filtros={filtros}
          alCambiarFiltros={(siguiente) => {
            setFiltros(siguiente);
            cambios.push(siguiente);
          }}
          alLimpiarFiltros={vi.fn()}
          alReintentar={vi.fn()}
          claveNavegacion={JSON.stringify(filtros)}
        />
      );
    }
    await montarConRouter(() => <Contenedor />, "/bitacora");
    const usuario = userEvent.setup({ advanceTimers: vi.advanceTimersByTime });
    const campo = screen.getByLabelText("Folio") as HTMLInputElement;
    await usuario.type(campo, "TN");
    await usuario.selectOptions(screen.getByLabelText("Tipo"), "gps");
    expect(campo.value).toBe("TN");
    await act(async () => {
      vi.advanceTimersByTime(350);
    });
    expect(campo.value).toBe("TN");
    expect(cambios.at(-1)).toEqual(expect.objectContaining({ folio: "TN", tipo: "gps" }));
  });

  it("R9: BitacoraGeneral etiqueta mensajes/avisos, usa regla como autor sin persona y oculta datos privados", async () => {
    await montarConRouter(
      () => (
        <BitacoraGeneral
          datos={{
            ...RESPUESTA_BASE,
            total: 3,
            eventos: [
              {
                ...RESPUESTA_BASE.eventos[0]!,
                id: 901,
                accion: "mensaje_enviado",
                entidad: "mensaje",
                actor_nombre: "",
                regla_proponente: "Regla de retraso",
                despues: { origen: "regla", cuerpo: "Texto confidencial" },
              },
              {
                ...RESPUESTA_BASE.eventos[0]!,
                id: 902,
                accion: "aviso_operador_whatsapp",
                entidad: "aviso_operador",
                actor_nombre: "Monitor 1",
                despues: {
                  telefono: "5599887766",
                  wa_me_url: "https://wa.me/525599887766",
                  mensaje: "Aviso confidencial",
                },
              },
              {
                ...RESPUESTA_BASE.eventos[0]!,
                id: 903,
                accion: "codigo_nuevo",
                entidad: "entidad_nueva",
                actor_nombre: "Monitor 1",
                despues: { origen: "otro_origen" },
              },
            ],
          }}
          facetas={{
            clientes: [],
            usuarios: [],
            tipos: ["mensaje_enviado", "aviso_operador_whatsapp", "codigo_nuevo"],
          }}
          cargando={false}
          error={null}
          filtros={{}}
          alCambiarFiltros={vi.fn()}
          alLimpiarFiltros={vi.fn()}
          alReintentar={vi.fn()}
        />
      ),
      "/bitacora",
    );

    const tabla = within(screen.getByRole("table"));
    expect(screen.getByRole("option", { name: "Mensaje enviado" })).toBeTruthy();
    expect(screen.getByRole("option", { name: "Aviso al operador por WhatsApp" })).toBeTruthy();
    expect(screen.getByRole("option", { name: "Codigo nuevo" })).toBeTruthy();
    expect(tabla.getByText("Mensaje enviado")).toBeTruthy();
    expect(tabla.getByText("Aviso al operador por WhatsApp")).toBeTruthy();
    expect(tabla.getByText("Codigo nuevo")).toBeTruthy();
    expect(tabla.getByText(/Aviso de monitoreo/)).toBeTruthy();
    expect(tabla.getByText("Regla de retraso")).toBeTruthy();
    expect(screen.queryByText(/Texto confidencial/)).toBeNull();
    expect(screen.queryByText(/Aviso confidencial/)).toBeNull();
    expect(screen.queryByText(/5599887766/)).toBeNull();
    expect(screen.queryByText(/wa\.me/)).toBeNull();
  });
});
