// @vitest-environment happy-dom
// R30–R33 y R38 (huecos de cobertura web, encargo-huecos-web): paginación,
// desglose por tipo de incidencia y equivalente textual, descargar y retirar
// copias, 503 solo_lectura, vacíos con siguiente paso, foco y espacio durante
// la carga, y «Sin validación GPS» con gps nulo. Archivo nuevo: no toca las
// pruebas existentes ni el componente.
import { act, cleanup, fireEvent, render, screen, waitFor, within } from "@testing-library/react";
import { useState, type ReactNode } from "react";
import {
  RouterProvider,
  createMemoryHistory,
  createRootRoute,
  createRoute,
  createRouter,
} from "@tanstack/react-router";
import { afterEach, describe, expect, it, vi } from "vitest";

import { ErrorDeApi, type ClienteApi } from "../auth/api";
import { InformesPeriodo, type ModoInformes } from "./InformesPeriodo";
import { Confirmaciones } from "./Toast";

afterEach(cleanup);

const CLIENTES = [
  { id: 2, nombre: "Logística Bajío" },
  { id: 3, nombre: "Transportes del Norte" },
];

const INDICADORES = {
  total_tramos: 5,
  a_tiempo: 2,
  con_retraso: 1,
  en_ruta: 1,
  programados: 1,
  cancelados: 0,
  total_incidencias: 3,
};

function fila(folio: string, extra: Record<string, unknown> = {}) {
  return {
    viaje_id: 101,
    folio,
    economico: "101",
    cliente: "Logística Bajío",
    tramo_numero: 1,
    ruta: "León → Querétaro",
    origen: "Patio León",
    destino: "Patio Querétaro",
    estado: "en_curso",
    categoria: "en_ruta",
    salida_patio: "2026-12-16T08:40:00-06:00",
    cita_carga: "2026-12-16T09:00:00-06:00",
    salida_carga: "2026-12-16T10:00:00-06:00",
    descarga_programada: "2026-12-16T18:00:00-06:00",
    salida_patio_real: "2026-12-16T08:52:00-06:00",
    cita_carga_real: null,
    salida_carga_real: null,
    descarga_real: null,
    validacion_gps: {
      estado: "validado",
      fecha: "2026-12-16T17:48:00-06:00",
      antiguedad_minutos: 12,
    },
    ...extra,
  };
}

function periodo(pagina: number, total = 30, filas = [fila(`TN-PAG${pagina}`)]) {
  return {
    informe: {
      hora_calculo: "2026-12-16T18:00:00-06:00",
      version_consulta: "v-consulta-1",
      indicadores: INDICADORES,
      tipos_incidencia: [{ tipo: "Accidente vehicular", cantidad: 3 }],
      detalle: { pagina, limite: 25, total, filas },
    },
    solo_lectura: false,
  };
}

const GUARDADOS = {
  informes: [
    {
      id: 9,
      titulo: "Informe de diciembre",
      cliente: "Logística Bajío",
      desde: "2026-12-01",
      hasta: "2026-12-16",
      detalle_disponible: true,
      creado_en: "2026-12-16T10:00:00-06:00",
      totales: INDICADORES,
      puede_reemplazar: true,
      puede_retirar: true,
      version: "v9",
    },
  ],
  total: 1,
  pagina: 1,
  limite: 25,
};

interface Opciones {
  periodo?: (pagina: number) => unknown;
  guardados?: () => unknown;
  errorGuardar?: Error | null;
  errorRetirar?: Error | null;
  /**
   * Como el cliente real (`con-clerk.tsx`): un 503 solo_lectura bloquea la
   * escritura común y la pantalla lo recibe por la prop `soloLectura`.
   */
  alResponderSoloLectura?: boolean;
}

async function montarConRouter(ui: ReactNode) {
  const raiz = createRootRoute();
  const inicio = createRoute({ getParentRoute: () => raiz, path: "/", component: () => <>{ui}</> });
  const extras = ["/viajes", "/inicio", "/mis-viajes"].map((path) =>
    createRoute({ getParentRoute: () => raiz, path, component: () => null }),
  );
  const router = createRouter({
    routeTree: raiz.addChildren([inicio, ...extras]),
    history: createMemoryHistory({ initialEntries: ["/"] }),
  });
  await act(async () => {
    render(<RouterProvider router={router} />);
    await router.load();
  });
}

async function montar(
  opciones: Opciones = {},
  rol = "monitorista",
  modo: ModoInformes = "informes",
) {
  const control: {
    trasBorrar: boolean;
    errorGuardar: Error | null;
    errorRetirar: Error | null;
    aplicarSoloLectura?: (() => void) | undefined;
    restaurarEscritura?: (() => void) | undefined;
  } = {
    trasBorrar: false,
    errorGuardar: opciones.errorGuardar ?? null,
    errorRetirar: opciones.errorRetirar ?? null,
  };
  const alExplotar = (error: Error | null) => {
    if (
      opciones.alResponderSoloLectura &&
      error instanceof ErrorDeApi &&
      error.codigo === "solo_lectura"
    ) {
      control.aplicarSoloLectura?.();
    }
    if (error) throw error;
  };
  const api = {
    GET: vi.fn(async (ruta: string, init?: { params?: { query?: Record<string, unknown> } }) => {
      if (ruta === "/api/v2/viajes") {
        const pagina = Number(init?.params?.query?.pagina_detalle ?? 1);
        return { data: opciones.periodo ? opciones.periodo(pagina) : periodo(pagina) };
      }
      if (ruta === "/api/v2/informes") {
        if (control.trasBorrar)
          return { data: { informes: [], total: 0, pagina: 1, limite: 25, solo_lectura: false } };
        return { data: opciones.guardados ? opciones.guardados() : GUARDADOS };
      }
      if (ruta === "/api/v2/informes/{id}/pdf")
        return { data: new Blob(["pdf"], { type: "application/pdf" }) };
      if (ruta === "/api/v2/informes/{id}/csv")
        return { data: new Blob(["csv"], { type: "text/csv" }) };
      throw new Error(`Ruta no simulada: ${ruta}`);
    }),
    POST: vi.fn(async (ruta: string) => {
      if (ruta === "/api/v2/informes") {
        alExplotar(control.errorGuardar);
        return { data: { ...GUARDADOS.informes[0] } };
      }
      throw new Error(`Ruta no simulada: ${ruta}`);
    }),
    PUT: vi.fn(async () => ({ data: {} })),
    DELETE: vi.fn(async (ruta: string) => {
      if (ruta === "/api/v2/informes/{id}") {
        alExplotar(control.errorRetirar);
        control.trasBorrar = true;
        return { data: { id: 9, retirado_en: "2026-12-16T18:00:00-06:00" } };
      }
      throw new Error(`Ruta no simulada: ${ruta}`);
    }),
  };
  function ConFase() {
    const [soloLectura, setSoloLectura] = useState(false);
    control.aplicarSoloLectura = () => setSoloLectura(true);
    control.restaurarEscritura = () => setSoloLectura(false);
    return (
      <InformesPeriodo
        api={api as unknown as ClienteApi}
        rol={rol}
        clientes={CLIENTES}
        modo={modo}
        soloLectura={soloLectura}
      />
    );
  }
  await montarConRouter(
    <Confirmaciones>
      <ConFase />
    </Confirmaciones>,
  );
  return { api: api as unknown as ClienteApi & typeof api, control };
}

async function consultarPeriodo() {
  fireEvent.change(screen.getByLabelText(/Desde/), { target: { value: "2026-12-01" } });
  fireEvent.change(screen.getByLabelText(/Hasta/), { target: { value: "2026-12-16" } });
  fireEvent.click(screen.getByRole("button", { name: "Consultar" }));
}

function paginasPedidas(api: { GET: unknown }) {
  return (api.GET as ReturnType<typeof vi.fn>).mock.calls
    .filter(([ruta]) => ruta === "/api/v2/viajes")
    .map(([, init]) =>
      Number(
        (init as { params?: { query?: Record<string, unknown> } })?.params?.query?.pagina_detalle ??
          1,
      ),
    );
}

describe("InformesPeriodo huecos R30", () => {
  it("R30: la tabla pagina con límites y al cambiar de filtro vuelve a la página 1", async () => {
    const { api } = await montar();
    await consultarPeriodo();
    expect(await screen.findByText("Página 1 de 2")).toBeTruthy();
    expect(screen.getAllByText(/TN-PAG1/).length).toBeGreaterThanOrEqual(1);
    expect(
      (screen.getAllByRole("button", { name: "Anterior" })[0] as HTMLButtonElement).disabled,
    ).toBe(true);

    fireEvent.click(screen.getAllByRole("button", { name: "Siguiente" })[0]!);
    expect(await screen.findByText("Página 2 de 2")).toBeTruthy();
    expect(screen.getAllByText(/TN-PAG2/).length).toBeGreaterThanOrEqual(1);
    expect(
      (screen.getAllByRole("button", { name: "Siguiente" })[0] as HTMLButtonElement).disabled,
    ).toBe(true);
    expect(
      (screen.getAllByRole("button", { name: "Anterior" })[0] as HTMLButtonElement).disabled,
    ).toBe(false);
    expect(paginasPedidas(api)).toEqual([1, 2]);

    fireEvent.change(screen.getByLabelText(/Desde/), { target: { value: "2026-12-08" } });
    fireEvent.click(screen.getByRole("button", { name: "Consultar" }));
    await waitFor(() => expect(screen.getByText("Página 1 de 2")).toBeTruthy());
    expect(paginasPedidas(api).at(-1)).toBe(1);

    fireEvent.click(screen.getAllByRole("button", { name: "Anterior" })[0]!);
    expect(paginasPedidas(api).at(-1)).toBe(1);
  });

  it("R30: desglose por tipo de incidencia y equivalente textual de la gráfica en KPIs", async () => {
    await montar({}, "monitorista", "kpis");
    await consultarPeriodo();
    const indicadores = within(await screen.findByRole("region", { name: "Indicadores" }));
    expect(indicadores.getByText(/Incidencias: 3/)).toBeTruthy();
    expect(indicadores.getByText(/Accidente vehicular: 3/)).toBeTruthy();
    // Equivalente textual: cada barra lleva número y porcentaje en texto.
    expect(indicadores.getByText(/2 \(40 %\)/)).toBeTruthy();
    expect(indicadores.getAllByText(/1 \(20 %\)/).length).toBeGreaterThanOrEqual(2);
    expect(indicadores.getByText(/0 \(0 %\)/)).toBeTruthy();
  });

  it("R30: descargar una copia guardada la baja sin error", async () => {
    const crearUrl = vi.fn(() => "blob:copia");
    Object.assign(URL, { createObjectURL: crearUrl, revokeObjectURL: vi.fn() });
    const { api } = await montar({}, "monitorista", "guardados");
    const pdf = (await screen.findAllByRole("button", { name: "PDF" }))[0]!;
    fireEvent.click(pdf);
    await waitFor(() => expect(crearUrl).toHaveBeenCalled());
    expect(
      (api.GET as ReturnType<typeof vi.fn>).mock.calls.some(
        ([ruta]) => ruta === "/api/v2/informes/{id}/pdf",
      ),
    ).toBe(true);
    expect(screen.queryByText(/No se pudo descargar/)).toBeNull();
  });

  it("R30: retirar una copia pide confirmación; cancelar no borra y confirmar sí", async () => {
    const { api } = await montar({}, "monitorista", "guardados");
    fireEvent.click((await screen.findAllByRole("button", { name: "Retirar" }))[0]!);
    const dialogo = await screen.findByRole("dialog");
    expect(within(dialogo).getByText(/Se retirará «Informe de diciembre»/)).toBeTruthy();
    fireEvent.click(within(dialogo).getByRole("button", { name: "Cancelar" }));
    await waitFor(() => expect(screen.queryByRole("dialog")).toBeNull());
    expect((api.DELETE as ReturnType<typeof vi.fn>).mock.calls).toHaveLength(0);
    expect(screen.getAllByText("Informe de diciembre").length).toBeGreaterThanOrEqual(1);

    fireEvent.click(screen.getAllByRole("button", { name: "Retirar" })[0]!);
    const dialogo2 = await screen.findByRole("dialog");
    fireEvent.click(within(dialogo2).getByRole("button", { name: "Retirar informe" }));
    await waitFor(() =>
      expect((api.DELETE as ReturnType<typeof vi.fn>).mock.calls).toHaveLength(1),
    );
    await waitFor(() => expect(screen.queryByText("Informe de diciembre")).toBeNull());
  });
});

describe("InformesPeriodo huecos R38", () => {
  it("R38: con gps nulo la celda dice «Sin validación GPS» y nunca «Sin GPS» suelto", async () => {
    await montar({
      periodo: (pagina) => periodo(pagina, 1, [fila("TN-200", { validacion_gps: null })]),
    });
    await consultarPeriodo();
    expect((await screen.findAllByText("Sin validación GPS")).length).toBeGreaterThanOrEqual(1);
    expect(screen.queryByText("Sin GPS", { exact: true })).toBeNull();
  });
});

describe("InformesPeriodo huecos R33", () => {
  it("R33: durante la carga el foco sigue en el botón y el espacio está reservado", async () => {
    let resolver: ((valor: unknown) => void) | null = null;
    const { api } = await montar();
    (api.GET as ReturnType<typeof vi.fn>).mockImplementation(async (ruta: string) => {
      if (ruta === "/api/v2/informes") return { data: GUARDADOS };
      if (ruta === "/api/v2/viajes")
        return new Promise((resolve) => {
          resolver = resolve;
        });
      throw new Error(`Ruta no simulada: ${ruta}`);
    });
    fireEvent.change(screen.getByLabelText(/Desde/), { target: { value: "2026-12-01" } });
    fireEvent.change(screen.getByLabelText(/Hasta/), { target: { value: "2026-12-16" } });
    const boton = screen.getByRole("button", { name: "Consultar" });
    boton.focus();
    fireEvent.click(boton);

    expect(await screen.findByText("Cargando el informe del periodo")).toBeTruthy();
    expect(document.activeElement).toBe(boton);
    const reservado = screen.getByText("Cargando el informe del periodo").closest("[aria-busy]");
    expect(reservado?.getAttribute("class") ?? "").toContain("min-h-48");

    await act(async () => {
      resolver?.({ data: periodo(1, 1) });
    });
    expect(await screen.findByRole("button", { name: /Total \(5\)/ })).toBeTruthy();
  });
});

describe("InformesPeriodo huecos R31–R32 (arreglos 4i)", () => {
  it("R31: un 503 solo_lectura al guardar actualiza el estado común sin reintentar solo", async () => {
    const error503 = new ErrorDeApi(
      503,
      "solo_lectura",
      "La aplicación está en modo de solo lectura.",
    );
    const { api } = await montar({ errorGuardar: error503, alResponderSoloLectura: true });
    await consultarPeriodo();
    expect(await screen.findByRole("button", { name: /Total \(5\)/ })).toBeTruthy();
    fireEvent.change(screen.getByLabelText(/Título del informe/), {
      target: { value: "Informe de diciembre" },
    });
    fireEvent.click(screen.getByRole("button", { name: "Guardar informe" }));
    expect(
      await screen.findByText(
        /No se pueden guardar cambios: la aplicación está en modo de solo lectura/,
      ),
    ).toBeTruthy();
    await waitFor(() =>
      expect(
        (api.POST as ReturnType<typeof vi.fn>).mock.calls.filter(
          ([ruta]) => ruta === "/api/v2/informes",
        ),
      ).toHaveLength(1),
    );
  });

  it("R31: un 503 solo_lectura al retirar actualiza el estado común sin reintentar solo", async () => {
    const error503 = new ErrorDeApi(
      503,
      "solo_lectura",
      "La aplicación está en modo de solo lectura.",
    );
    const { api } = await montar(
      { errorRetirar: error503, alResponderSoloLectura: true },
      "monitorista",
      "guardados",
    );
    fireEvent.click((await screen.findAllByRole("button", { name: "Retirar" }))[0]!);
    const dialogo = await screen.findByRole("dialog");
    fireEvent.click(within(dialogo).getByRole("button", { name: "Retirar informe" }));
    expect(
      await screen.findByText(
        /No se pueden guardar cambios: la aplicación está en modo de solo lectura/,
      ),
    ).toBeTruthy();
    expect((api.DELETE as ReturnType<typeof vi.fn>).mock.calls).toHaveLength(1);
  });

  it("R32: «No hay tramos para estos filtros.» ofrece «Cambiar filtros» y ningún vacío lleva ícono de éxito", async () => {
    await montar({
      periodo: (pagina) => periodo(pagina, 0, []),
    });
    await consultarPeriodo();
    expect(await screen.findByText("No hay tramos para estos filtros.")).toBeTruthy();
    expect(screen.getByRole("button", { name: "Cambiar filtros" })).toBeTruthy();
    const vacio = screen.getByText("No hay tramos para estos filtros.").closest("div");
    expect(
      vacio?.querySelector("svg.lucide-circle-check") ?? vacio?.querySelector(".text-ok"),
    ).toBeNull();
  });

  it("R32: un cliente en «No hay informes guardados.» vuelve a Mis viajes, no a monitoreo", async () => {
    await montar(
      { guardados: () => ({ informes: [], total: 0, pagina: 1, limite: 25, solo_lectura: false }) },
      "cliente_lector",
      "guardados",
    );
    expect(await screen.findByText("No hay informes guardados.")).toBeTruthy();
    expect(screen.getByRole("link", { name: "Volver" }).getAttribute("href")).toBe("/mis-viajes");
  });

  it("R31: la vuelta de solo lectura habilita los botones sin recargar", async () => {
    const error503 = new ErrorDeApi(
      503,
      "solo_lectura",
      "La aplicación está en modo de solo lectura.",
    );
    const { control } = await montar({ errorGuardar: error503, alResponderSoloLectura: true });
    await consultarPeriodo();
    expect(await screen.findByRole("button", { name: /Total \(5\)/ })).toBeTruthy();
    fireEvent.change(screen.getByLabelText(/Título del informe/), {
      target: { value: "Informe de diciembre" },
    });
    fireEvent.click(screen.getByRole("button", { name: "Guardar informe" }));
    expect(
      await screen.findByText(
        /No se pueden guardar cambios: la aplicación está en modo de solo lectura/,
      ),
    ).toBeTruthy();
    expect(screen.getByRole("button", { name: "Guardar informe" })).toHaveProperty(
      "disabled",
      true,
    );

    await act(async () => {
      control.restaurarEscritura?.();
    });
    expect(
      screen.queryByText(
        /No se pueden guardar cambios: la aplicación está en modo de solo lectura/,
      ),
    ).toBeNull();
    expect(screen.getByRole("button", { name: "Guardar informe" })).not.toHaveProperty(
      "disabled",
      true,
    );
  });

  it("R32: «No hay informes guardados.» ofrece «Volver» y ningún vacío lleva ícono de éxito", async () => {
    await montar(
      { guardados: () => ({ informes: [], total: 0, pagina: 1, limite: 25, solo_lectura: false }) },
      "monitorista",
      "guardados",
    );
    expect(await screen.findByText("No hay informes guardados.")).toBeTruthy();
    expect(screen.getByRole("link", { name: "Volver" }).getAttribute("href")).toBe("/inicio");
    const vacio = screen.getByText("No hay informes guardados.").closest("div");
    expect(
      vacio?.querySelector("svg.lucide-circle-check") ?? vacio?.querySelector(".text-ok"),
    ).toBeNull();
  });
});
