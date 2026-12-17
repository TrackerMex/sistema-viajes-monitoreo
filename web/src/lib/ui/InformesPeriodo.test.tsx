// @vitest-environment happy-dom
// R30, R33, R36–R38 y textos de la spec (R28/R30/R35/R38 web): consulta por
// periodo, indicadores, guardados y salvavidas de rol/sesión, con API simulada.
import { act, cleanup, fireEvent, render, screen, waitFor, within } from "@testing-library/react";
import type { ReactNode } from "react";
import {
  RouterProvider,
  createMemoryHistory,
  createRootRoute,
  createRoute,
  createRouter,
} from "@tanstack/react-router";
import userEvent from "@testing-library/user-event";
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

describe("InformesPeriodo", () => {
  it("r30_vistas_por_rol_y_guardar_desde_total", async () => {
    await montar();
    await consultarPeriodo();
    expect(await screen.findByRole("button", { name: /Total \(5\)/ })).toBeTruthy();
    const guardar = screen.getByRole("button", { name: "Guardar informe" });
    // Con «Total» se puede guardar (con título); al elegir un indicador, no.
    fireEvent.change(screen.getByLabelText(/Título del informe/), {
      target: { value: "Informe de diciembre" },
    });
    expect((guardar as HTMLButtonElement).disabled).toBe(false);
    fireEvent.click(screen.getByRole("button", { name: /Con retraso \(1\)/ }));
    await waitFor(() =>
      expect(
        (screen.getByRole("button", { name: "Guardar informe" }) as HTMLButtonElement).disabled,
      ).toBe(true),
    );
    expect(screen.getByText(/vuelve a «Total» para guardar o descargar/)).toBeTruthy();
    expect(
      (screen.getByRole("button", { name: "Descargar PDF" }) as HTMLButtonElement).disabled,
    ).toBe(true);
    fireEvent.click(screen.getByRole("button", { name: /Total \(5\)/ }));
    await waitFor(() =>
      expect(
        (screen.getByRole("button", { name: "Guardar informe" }) as HTMLButtonElement).disabled,
      ).toBe(false),
    );
  });

  it("r30_vistas_por_rol_y_guardar_desde_total: el cliente solo ve sus guardados, sin guardar ni identificadores", async () => {
    await montar({}, "cliente_lector", "guardados");
    expect((await screen.findAllByText("Informe de diciembre")).length).toBeGreaterThanOrEqual(1);
    expect(screen.queryByRole("button", { name: "Guardar informe" })).toBeNull();
    expect(screen.queryByLabelText(/Desde/)).toBeNull();
    expect(document.body.textContent).not.toContain("v9");
  });

  it("r33_carga_reserva_espacio_y_no_repite_envíos", async () => {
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
    fireEvent.click(boton);
    expect(screen.getByText("Cargando el informe del periodo")).toBeTruthy();
    const llamadasViajes = () =>
      (api.GET as ReturnType<typeof vi.fn>).mock.calls.filter(([ruta]) => ruta === "/api/v2/viajes")
        .length;
    expect(llamadasViajes()).toBe(1);
    const { act } = await import("@testing-library/react");
    await act(async () => {
      resolver?.({ data: PERIODO_OK });
    });
    expect(await screen.findByRole("button", { name: /Total \(5\)/ })).toBeTruthy();
    expect(llamadasViajes()).toBe(1);
  });

  it("r36_sin_permiso_y_pérdida_de_asignación", async () => {
    await montar({}, "cliente_editor", "kpis");
    expect(await screen.findByText(/No tienes permiso para esta acción/)).toBeTruthy();
    expect(screen.getByRole("link", { name: "Volver a Mis viajes" })).toBeTruthy();
  });

  it("r36_sin_permiso_y_pérdida_de_asignación: un 403 al reconsultar borra los resultados", async () => {
    const { api } = await montar();
    await consultarPeriodo();
    expect(await screen.findByRole("button", { name: /Total \(5\)/ })).toBeTruthy();
    (api.GET as ReturnType<typeof vi.fn>).mockImplementation(async (ruta: string) => {
      if (ruta === "/api/v2/informes") return { data: GUARDADOS };
      throw new ErrorDeApi(403, "sin_permiso", "Sin permiso para cambiar el enlace.");
    });
    fireEvent.click(screen.getByRole("button", { name: /Con retraso \(1\)/ }));
    expect(await screen.findByText(/No tienes permiso para esta acción/)).toBeTruthy();
    expect(screen.queryByRole("button", { name: /Total \(5\)/ })).toBeNull();
  });

  it("r37_textos_largos_y_móvil", async () => {
    const largo = "x".repeat(400);
    await montar({
      guardados: {
        informes: [
          {
            id: 9,
            titulo: `Informe ${largo}`,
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
      },
    });
    const titulos = await screen.findAllByText(new RegExp(largo));
    expect(titulos.length).toBeGreaterThanOrEqual(1);
    // El texto largo sí se parte dentro de su celda (3j), pero con
    // `wrap-break-word`: un dato corto nunca se parte por dentro.
    expect(titulos[0]?.className).toContain("wrap-break-word");
  });

  it("r38_antigüedad_del_gps", async () => {
    await montar();
    await consultarPeriodo();
    // El texto va en la tabla y en la tarjeta de celular (mismo contenido).
    expect((await screen.findAllByText(/Validado · .*hace 12 min/)).length).toBeGreaterThanOrEqual(
      1,
    );
    expect(screen.getByText("Sin fecha de validación")).toBeTruthy();
    expect(document.body.textContent).not.toContain("Sin GPS");
  });

  it("r30_cambiar_filtros_marca_desactualizado_y_bloquea_guardar_con_los_filtros_consultados", async () => {
    const { api } = await montar();
    await consultarPeriodo();
    expect(await screen.findByRole("button", { name: /Total \(5\)/ })).toBeTruthy();
    fireEvent.change(screen.getByLabelText(/Desde/), { target: { value: "2026-12-08" } });
    expect(
      await screen.findByText(
        "Cambiaste los filtros. Consulta de nuevo para actualizar los resultados.",
      ),
    ).toBeTruthy();
    fireEvent.change(screen.getByLabelText(/Título del informe/), {
      target: { value: "Informe cambiado" },
    });
    expect(
      (screen.getByRole("button", { name: "Guardar informe" }) as HTMLButtonElement).disabled,
    ).toBe(true);
    expect(
      (screen.getByRole("button", { name: "Descargar PDF" }) as HTMLButtonElement).disabled,
    ).toBe(true);
    // Al reconsultar, guardar usa los filtros consultados, no estados a medias:
    // se cambia «Desde» otra vez y se consulta; el guardado lleva el periodo vigente.
    fireEvent.click(screen.getByRole("button", { name: "Consultar" }));
    await waitFor(() =>
      expect(
        (screen.getByRole("button", { name: "Guardar informe" }) as HTMLButtonElement).disabled,
      ).toBe(false),
    );
    const usuario = userEvent.setup();
    await usuario.click(screen.getByRole("button", { name: "Guardar informe" }));
    const llamada = (api.POST as ReturnType<typeof vi.fn>).mock.calls.at(-1) as [
      string,
      { body: { desde: string } },
    ];
    expect(llamada[1].body.desde).toBe("2026-12-08");
  });

  it("r33_respuestas_fuera_de_orden_no_pisan_la_última_consulta", async () => {
    let resolverSegunda: ((valor: unknown) => void) | null = null;
    const { api } = await montar();
    let llamadas = 0;
    (api.GET as ReturnType<typeof vi.fn>).mockImplementation(async (ruta: string) => {
      if (ruta === "/api/v2/informes") return { data: GUARDADOS };
      if (ruta === "/api/v2/viajes") {
        llamadas++;
        if (llamadas === 2)
          return new Promise((resolve) => {
            resolverSegunda = resolve;
          });
        return { data: PERIODO_OK };
      }
      throw new Error(`Ruta no simulada: ${ruta}`);
    });
    await consultarPeriodo();
    expect(await screen.findByRole("button", { name: /Total \(5\)/ })).toBeTruthy();
    // Segunda consulta (por categoría) queda en curso…
    fireEvent.click(screen.getByRole("button", { name: /Con retraso \(1\)/ }));
    // …y cambiar de indicador lanza la tercera, que gana por ser la última.
    fireEvent.click(screen.getByRole("button", { name: /Total \(5\)/ }));
    await waitFor(() => expect(screen.getByRole("button", { name: /Total \(5\)/ })).toBeTruthy());
    const { act } = await import("@testing-library/react");
    await act(async () => {
      resolverSegunda?.({
        data: {
          informe: {
            ...PERIODO_OK.informe,
            indicadores: { ...PERIODO_OK.informe.indicadores, total_tramos: 99 },
          },
        },
      });
    });
    expect(screen.queryByRole("button", { name: /Total \(99\)/ })).toBeNull();
    expect(screen.getByRole("button", { name: /Total \(5\)/ })).toBeTruthy();
  });

  it("r30_estado_de_fila_en_singular_y_folio_sin_partir", async () => {
    const filas = [
      { ...PERIODO_OK.informe.detalle.filas[0], categoria: "programados", estado: "programados" },
      { ...PERIODO_OK.informe.detalle.filas[1], categoria: "cancelados", estado: "cancelados" },
    ];
    await montar(
      {
        periodo: {
          ...PERIODO_OK,
          informe: {
            ...PERIODO_OK.informe,
            detalle: { ...PERIODO_OK.informe.detalle, filas },
          },
        },
      },
      "monitorista",
      "kpis",
    );
    await consultarPeriodo();
    const tabla = await screen.findByRole("table", { name: "Viajes del periodo" });
    expect(within(tabla).getByText("Programado")).toBeTruthy();
    expect(within(tabla).getByText("Cancelado")).toBeTruthy();
    // Los indicadores siguen en plural.
    expect(screen.getByRole("button", { name: /Programados \(/ })).toBeTruthy();
    expect(screen.getByRole("button", { name: /Cancelados \(/ })).toBeTruthy();
    // El folio no se parte: la tabla se desplaza en su contenedor.
    const folio = within(tabla).getByText("TN-48340");
    expect(folio.className).toContain("ancho-minimo-dato");
  });

  it("r34_descargar_el_periodo_muestra_el_error", async () => {
    const { api } = await montar();
    await consultarPeriodo();
    expect(await screen.findByRole("button", { name: /Total \(5\)/ })).toBeTruthy();
    let llamadasViajes = 0;
    (api.GET as ReturnType<typeof vi.fn>).mockImplementation(async (ruta: string) => {
      if (ruta === "/api/v2/viajes") {
        llamadasViajes++;
        if (llamadasViajes === 1) throw new TypeError("red caída");
        return { data: new Blob(["x"], { type: "application/pdf" }) };
      }
      if (ruta === "/api/v2/informes") return { data: GUARDADOS };
      throw new Error(`Ruta no simulada: ${ruta}`);
    });
    fireEvent.click(screen.getByRole("button", { name: "Descargar PDF" }));
    expect(await screen.findByText(/No se pudo descargar/)).toBeTruthy();
  });

  it("r33_descargar_con_version_vieja_muestra_el_cambio_y_permite_volver_a_consultar", async () => {
    const { api } = await montar();
    await consultarPeriodo();
    expect(await screen.findByRole("button", { name: /Total \(5\)/ })).toBeTruthy();

    let cabeceraVista: string | undefined;
    (api.GET as ReturnType<typeof vi.fn>).mockImplementation(
      async (
        ruta: string,
        opts?: { params?: { query?: { formato?: string }; header?: Record<string, string> } },
      ) => {
        if (ruta === "/api/v2/viajes" && opts?.params?.query?.formato) {
          cabeceraVista = opts?.params?.header?.["If-Match"];
          throw new ErrorDeApi(
            409,
            "conflicto",
            "Alguien cambió estos datos mientras los editabas.",
          );
        }
        if (ruta === "/api/v2/viajes") return { data: PERIODO_OK };
        if (ruta === "/api/v2/informes") return { data: GUARDADOS };
        throw new Error(`Ruta no simulada: ${ruta}`);
      },
    );
    fireEvent.click(screen.getByRole("button", { name: "Descargar PDF" }));
    expect(await screen.findByText(/Los datos cambiaron desde que consultaste/)).toBeTruthy();
    // La descarga mandó la versión consultada, entrecomillada.
    expect(cabeceraVista).toBe('"v-consulta-1"');

    fireEvent.click(screen.getByRole("button", { name: "Volver a consultar" }));
    expect(await screen.findByRole("button", { name: /Total \(5\)/ })).toBeTruthy();
  });

  it("r38_textos_de_la_spec", async () => {
    const usuario = userEvent.setup();
    await montar({
      guardados: {
        informes: [
          {
            id: 9,
            titulo: "<script>alert(1)</script>",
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
      },
    });
    expect((await screen.findAllByText("<script>alert(1)</script>")).length).toBeGreaterThanOrEqual(
      1,
    );
    expect(document.querySelector("script")).toBeNull();
    // La gráfica exhibe los mismos valores en texto, sin depender del color.
    await consultarPeriodo();
    const total = await screen.findByRole("button", { name: /Total \(5\)/ });
    expect(total.textContent).toContain("5");
    fireEvent.change(screen.getByLabelText(/Título del informe/), {
      target: { value: "Informe de diciembre" },
    });
    await usuario.click(screen.getByRole("button", { name: "Guardar informe" }));
    const avisos = await screen.findAllByRole("status");
    expect(avisos.some((a) => a.textContent?.includes("Informe guardado en Informes."))).toBe(true);
    expect(
      within(document.body).getAllByRole("button", { name: "Ver copia" }).length,
    ).toBeGreaterThanOrEqual(1);
  });

  it("r22_guardar_con_copia_repetida_ofrece_reemplazarla_sin_reescribir_el_titulo", async () => {
    const usuario = userEvent.setup();
    const { api } = await montar();
    await consultarPeriodo();
    expect(await screen.findByRole("button", { name: /Total \(5\)/ })).toBeTruthy();

    let ifMatch: string | undefined;
    let cuerpoPut: { titulo?: string; version_consulta?: string } | undefined;
    (api.POST as ReturnType<typeof vi.fn>).mockImplementation(async () => {
      throw new ErrorDeApi(
        409,
        "conflicto",
        "Ya guardaste una copia de este informe. Reemplázala para actualizarla.",
        77,
        "v9",
      );
    });
    (api.PUT as unknown as ReturnType<typeof vi.fn>).mockImplementation(
      async (
        _ruta: string,
        opts?: {
          params?: { header?: Record<string, string> };
          body?: { titulo?: string; version_consulta?: string };
        },
      ) => {
        ifMatch = opts?.params?.header?.["If-Match"];
        cuerpoPut = opts?.body;
        return {
          data: {
            id: 77,
            titulo: "Titulo conservado",
            cliente: "Logística Bajío",
            desde: "2026-12-01",
            hasta: "2026-12-16",
            creado_en: "2026-12-16T10:00:00-06:00",
            detalle_disponible: true,
            puede_reemplazar: true,
            puede_retirar: true,
            version: "v-consulta-1",
            totales: {
              total_tramos: 5,
              a_tiempo: 2,
              con_retraso: 1,
              en_ruta: 1,
              programados: 1,
              cancelados: 0,
              total_incidencias: 0,
            },
          },
        };
      },
    );

    fireEvent.change(screen.getByLabelText(/Título del informe/), {
      target: { value: "Titulo conservado" },
    });
    await usuario.click(screen.getByRole("button", { name: "Guardar informe" }));
    const reemplazar = await screen.findByRole("button", {
      name: "Reemplazar la copia guardada",
    });
    expect(reemplazar).toBeTruthy();

    await usuario.click(reemplazar);
    expect(ifMatch).toBe('"v9"');
    expect(cuerpoPut?.titulo).toBe("Titulo conservado");
    expect(cuerpoPut?.version_consulta).toBe("v-consulta-1");
    const avisos = await screen.findAllByRole("status");
    expect(avisos.some((a) => a.textContent?.includes("Informe guardado en Informes."))).toBe(true);
  });

  it("r30_color_en_curso_usa_texto_no_el_verde_de_a_tiempo", async () => {
    await montar();
    await consultarPeriodo();
    await screen.findByRole("button", { name: /Total \(5\)/ });
    // La fila «En curso» de los indicadores no comparte el verde de «A tiempo».
    const filaDe = (etiqueta: string) =>
      screen
        .getAllByText(etiqueta, { exact: true })
        .map((el) => el.closest("li"))
        .find((li) => li?.innerHTML.includes("bg-"));
    const filaEnCurso = filaDe("En curso");
    expect(filaEnCurso?.innerHTML).toContain("bg-texto");
    expect(filaEnCurso?.innerHTML).not.toContain("bg-ok");
    expect(filaDe("A tiempo")?.innerHTML).toContain("bg-ok");
  });

  it("r30_guardar_sin_titulo_dice_que_falta_junto_al_campo", async () => {
    await montar();
    await consultarPeriodo();
    await screen.findByRole("button", { name: /Total \(5\)/ });
    const titulo = screen.getByLabelText(/Título del informe/);
    const guardar = screen.getByRole("button", { name: "Guardar informe" });
    expect(guardar).toHaveProperty("disabled", true);
    const descritoPor = titulo.getAttribute("aria-describedby") ?? "";
    expect(descritoPor).not.toBe("");
    const ayuda = descritoPor
      .split(/\s+/)
      .map((id) => document.getElementById(id)?.textContent ?? "")
      .join(" ");
    expect(ayuda).toContain("Escribe un título para guardar");

    fireEvent.change(titulo, { target: { value: "Informe de diciembre" } });
    expect(screen.getByRole("button", { name: "Guardar informe" })).not.toHaveProperty(
      "disabled",
      true,
    );
  });
});
