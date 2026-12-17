// @vitest-environment happy-dom
// migracion-importar-informes (16), R34 (encargo-trazar, hallazgo de la
// revisión visual): con un error de consulta no se muestra el vacío
// «No hay tramos para estos filtros.» como si no hubiera datos; si ya
// había datos de antes, siguen visibles. Prueba roja hasta que
// InformesPeriodo corrija la condición del vacío.
import { act, cleanup, fireEvent, render, screen } from "@testing-library/react";
import type { ReactNode } from "react";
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

const PERIODO_OK = {
  informe: {
    referencia_temporal: "2026-12-16T18:00:00-06:00",
    hora_calculo: "2026-12-16T18:00:00-06:00",
    version_consulta: "v-consulta-1",
    indicadores: {
      total_tramos: 5,
      a_tiempo: 2,
      con_retraso: 1,
      en_ruta: 1,
      programados: 1,
      cancelados: 0,
      total_incidencias: 3,
    },
    tipos_incidencia: [{ tipo: "Accidente vehicular", cantidad: 3 }],
    detalle: {
      pagina: 1,
      limite: 25,
      total: 2,
      filas: [
        {
          viaje_id: 101,
          folio: "TN-48340",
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
        },
        {
          viaje_id: 102,
          folio: "TN-48341",
          economico: "102",
          cliente: "Logística Bajío",
          tramo_numero: 1,
          ruta: "Silao → Celaya",
          origen: "Patio Silao",
          destino: "Celaya",
          estado: "pendiente",
          categoria: "programados",
          salida_patio: "2026-12-17T08:00:00-06:00",
          cita_carga: null,
          salida_carga: null,
          descarga_programada: "2026-12-17T18:00:00-06:00",
          salida_patio_real: null,
          cita_carga_real: null,
          salida_carga_real: null,
          descarga_real: null,
          validacion_gps: { estado: "pendiente", fecha: null, antiguedad_minutos: null },
        },
      ],
    },
  },
  solo_lectura: false,
};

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
      totales: {
        total_tramos: 5,
        a_tiempo: 2,
        con_retraso: 1,
        en_ruta: 1,
        programados: 1,
        cancelados: 0,
        total_incidencias: 0,
      },
      puede_reemplazar: true,
      puede_retirar: true,
      version: "v9",
    },
  ],
  total: 1,
  pagina: 1,
  limite: 25,
};

interface Escenario {
  periodo?: unknown;
  errorPeriodo?: Error | null;
  guardados?: unknown;
  detalle?: unknown;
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
  escenario: Escenario = {},
  rol = "monitorista",
  modo: ModoInformes = "informes",
  soloLectura = false,
) {
  const llamadas: Array<{ metodo: string; ruta: string }> = [];
  const api = {
    GET: vi.fn(async (ruta: string) => {
      llamadas.push({ metodo: "GET", ruta });
      if (ruta === "/api/v2/viajes") {
        if (escenario.errorPeriodo) throw escenario.errorPeriodo;
        return { data: escenario.periodo ?? PERIODO_OK };
      }
      if (ruta === "/api/v2/informes") return { data: escenario.guardados ?? GUARDADOS };
      if (ruta.startsWith("/api/v2/informes/"))
        return {
          data: escenario.detalle ?? {
            id: 9,
            titulo: "Informe de diciembre",
            cliente: "Logística Bajío",
            desde: "2026-12-01",
            hasta: "2026-12-16",
            creado_en: "2026-12-16T10:00:00-06:00",
            detalle_disponible: true,
            puede_reemplazar: true,
            puede_retirar: true,
            version: "v9",
            totales: PERIODO_OK.informe.indicadores,
            tipos_incidencia: [],
            detalle: {
              pagina: 1,
              limite: 25,
              total: PERIODO_OK.informe.detalle.filas.length,
              filas: PERIODO_OK.informe.detalle.filas,
            },
          },
        };
      throw new Error(`Ruta no simulada: ${ruta}`);
    }),
    POST: vi.fn(async (ruta: string, opciones?: { body?: unknown }) => {
      llamadas.push({ metodo: "POST", ruta });
      if (ruta === "/api/v2/informes")
        return {
          data: {
            id: 9,
            titulo: (opciones?.body as { titulo?: string })?.titulo ?? "Informe",
            version: "v9",
          },
        };
      throw new Error(`Ruta no simulada: ${ruta}`);
    }),
    PUT: vi.fn(async () => ({ data: {} })),
    DELETE: vi.fn(async (ruta: string) => {
      llamadas.push({ metodo: "DELETE", ruta });
      return { data: {} };
    }),
  };
  await montarConRouter(
    <Confirmaciones>
      <InformesPeriodo
        api={api as unknown as ClienteApi}
        rol={rol}
        clientes={CLIENTES}
        soloLectura={soloLectura}
        modo={modo}
      />
    </Confirmaciones>,
  );
  return { api, llamadas };
}

async function consultarPeriodo() {
  fireEvent.change(screen.getByLabelText(/Desde/), { target: { value: "2026-12-01" } });
  fireEvent.change(screen.getByLabelText(/Hasta/), { target: { value: "2026-12-16" } });
  fireEvent.click(screen.getByRole("button", { name: "Consultar" }));
}

describe("InformesPeriodo con error de consulta", () => {
  it("r34_sin_consultar_muestra_elegir_periodo_y_no_el_vacio_de_filtros", async () => {
    await montar({});
    expect(await screen.findByText("Elige un periodo y consulta.")).toBeTruthy();
    expect(screen.queryByText("No hay tramos para estos filtros.")).toBeNull();
  });

  it("r34_error_sin_datos_no_muestra_el_vacio", async () => {
    await montar({
      errorPeriodo: new ErrorDeApi(503, "base_no_disponible", "La base no está disponible."),
    });
    await consultarPeriodo();
    expect(await screen.findByText(/La base no está disponible/)).toBeTruthy();
    expect(screen.queryByText("No hay tramos para estos filtros.")).toBeNull();
  });

  it("r34_error_con_datos_previos_conserva_los_datos_y_no_muestra_el_vacio", async () => {
    const escenario: Escenario = {};
    await montar(escenario);
    await consultarPeriodo();
    expect(await screen.findByRole("button", { name: /Total \(5\)/ })).toBeTruthy();

    escenario.errorPeriodo = new ErrorDeApi(
      503,
      "base_no_disponible",
      "La base no está disponible.",
    );
    fireEvent.change(screen.getByLabelText(/Hasta/), { target: { value: "2026-12-17" } });
    fireEvent.click(screen.getByRole("button", { name: "Consultar" }));
    expect(await screen.findByText(/La base no está disponible/)).toBeTruthy();
    // Los datos de antes siguen visibles y el vacío no aparece.
    expect(screen.getByRole("button", { name: /Total \(5\)/ })).toBeTruthy();
    expect(screen.queryByText("No hay tramos para estos filtros.")).toBeNull();
  });
});
