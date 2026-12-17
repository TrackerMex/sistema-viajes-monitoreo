// @vitest-environment happy-dom
// Cierre de huecos de prueba para ImportarExcel (R29, R31, R33, R34, R35, R36).
import { QueryClient, QueryClientProvider } from "@tanstack/react-query";
import { act, cleanup, fireEvent, render, screen, waitFor, within } from "@testing-library/react";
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
import { ImportarExcel } from "./ImportarExcel";
import { Confirmaciones } from "./Toast";

afterEach(cleanup);

const CLIENTES = [
  { id: 2, nombre: "Logística Bajío" },
  { id: 3, nombre: "Transportes del Norte" },
];

const HOJAS = {
  hojas: [
    {
      nombre: "Hoja1",
      fila_encabezado: 1,
      columnas: [],
      ejemplo: [],
      filas: 3,
      oculta: false,
      encabezados: [
        "Folio",
        "Unidad",
        "Operador",
        "Fecha",
        "Origen",
        "Destino",
        "Salida de patio",
        "Cita de carga",
        "Salida de carga",
        "Descarga",
      ],
    },
  ],
};

const PREVIA_OK = {
  lote_id: 7,
  version: "v7",
  hoja: "Hoja1",
  filas: [{ numero: 2, diagnosticos: [] }],
  diagnosticos: [],
  totales: {
    seleccionadas: 3,
    nuevas: 2,
    omitidas: 1,
    con_errores: 0,
    avisos: 0,
    fuera_de_fecha: 0,
    viajes: 1,
  },
};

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
  overrides: {
    rol?: string;
    soloLectura?: boolean;
    GET?: (ruta: string) => Promise<unknown>;
    POST?: (ruta: string) => Promise<unknown>;
  } = {},
) {
  const llamadas: Array<{ metodo: string; ruta: string }> = [];
  const api = {
    GET: vi.fn(async (ruta: string) => {
      llamadas.push({ metodo: "GET", ruta });
      if (overrides.GET) return overrides.GET(ruta);
      if (ruta.includes("/plantillas")) return { data: { plantillas: [] } };
      throw new Error(`Ruta no simulada: ${ruta}`);
    }),
    POST: vi.fn(async (ruta: string) => {
      llamadas.push({ metodo: "POST", ruta });
      if (overrides.POST) return overrides.POST(ruta);
      if (ruta.endsWith("/hojas")) return { data: HOJAS };
      if (ruta.endsWith("/vistas-previas")) return { data: PREVIA_OK };
      if (ruta.includes("/confirmaciones")) {
        return {
          data: {
            viajes_creados: 1,
            viajes_afectados: 2,
            tramos_creados: 3,
            desde: "2026-12-16",
            hasta: "2026-12-17",
          },
        };
      }
      throw new Error(`Ruta no simulada: ${ruta}`);
    }),
    PUT: vi.fn(async () => ({ data: {} })),
    DELETE: vi.fn(async () => ({ data: {} })),
  };

  await montarConRouter(
    <Confirmaciones>
      <ImportarExcel
        api={api as unknown as ClienteApi}
        rol={overrides.rol ?? "admin"}
        clientes={CLIENTES}
        soloLectura={overrides.soloLectura ?? false}
      />
    </Confirmaciones>,
  );

  return { api, llamadas };
}

async function elegirArchivo(nombre = "programacion.xlsx") {
  const entrada = screen.getByLabelText(/Archivo de Excel/) as HTMLInputElement;
  fireEvent.change(entrada, {
    target: {
      files: [
        new File(["x"], nombre, {
          type: "application/vnd.openxmlformats-officedocument.spreadsheetml.sheet",
        }),
      ],
    },
  });
  await waitFor(() => expect(entrada.files?.[0]?.name).toBe(nombre));
}

function sigueDespues(antes: Element, despues: Element) {
  expect(Boolean(antes.compareDocumentPosition(despues) & Node.DOCUMENT_POSITION_FOLLOWING)).toBe(
    true,
  );
}

describe("ImportarExcelHuecos (R29–R36)", () => {
  it("R29: los controles y secciones siguen el orden exacto en el DOM", async () => {
    await montar();
    await elegirArchivo();
    fireEvent.click(screen.getByRole("button", { name: "Validar archivo" }));
    expect(await screen.findByText("Tramos nuevos")).toBeTruthy();

    const cliente = screen.getByLabelText(/^Cliente/);
    const archivo = screen.getByLabelText(/Archivo de Excel/);
    const hoja = screen.getByLabelText(/^Hoja/);
    const plantilla = screen.getByLabelText(/^Plantilla/);
    const correspondencias = screen.getByRole("table", { name: "Correspondencias de columnas" });
    const filtroFecha = screen.getByRole("combobox", { name: /Filtro de fecha/ });
    const validar = screen.getByRole("button", { name: "Validar archivo" });
    const vistaPrevia = screen.getByText("Tramos nuevos");
    const confirmar = screen.getByRole("button", { name: "Confirmar importación" });

    sigueDespues(cliente, archivo);
    sigueDespues(archivo, hoja);
    sigueDespues(hoja, plantilla);
    sigueDespues(plantilla, correspondencias);
    sigueDespues(correspondencias, filtroFecha);
    sigueDespues(filtroFecha, validar);
    sigueDespues(validar, vistaPrevia);
    sigueDespues(vistaPrevia, confirmar);
  });

  it("R29: cambiar una correspondencia tras validar anula la vista previa", async () => {
    await montar();
    await elegirArchivo();
    const tabla = await screen.findByRole("table", { name: "Correspondencias de columnas" });
    const selectorFolio = within(tabla).getByLabelText(/Folio/) as HTMLSelectElement;
    await waitFor(() => expect(selectorFolio.value).toBe("Folio"));

    fireEvent.click(screen.getByRole("button", { name: "Validar archivo" }));
    expect(await screen.findByText("Tramos nuevos")).toBeTruthy();

    fireEvent.change(selectorFolio, { target: { value: "Unidad" } });
    await waitFor(() => expect(screen.queryByText("Tramos nuevos")).toBeNull());
  });

  it("R29: el diálogo de confirmación identifica Tramos omitidos además de cliente, hoja y nuevos", async () => {
    await montar();
    await elegirArchivo();
    fireEvent.click(screen.getByRole("button", { name: "Validar archivo" }));
    expect(await screen.findByText("Tramos nuevos")).toBeTruthy();

    fireEvent.click(screen.getByRole("button", { name: "Confirmar importación" }));
    const dialogo = await screen.findByRole("dialog");
    expect(within(dialogo).getByText(/Cliente: Logística Bajío/)).toBeTruthy();
    expect(within(dialogo).getByText(/Hoja: Hoja1/)).toBeTruthy();
    expect(within(dialogo).getByText(/Tramos nuevos: 2/)).toBeTruthy();
    expect(within(dialogo).getByText(/Omitidos: 1/)).toBeTruthy();
  });

  it("R29: indica límites de XLSX local de valores (25 MiB, 2 000 filas) y qué hacer con otras fuentes", async () => {
    await montar();
    const texto = document.body.textContent ?? "";
    expect(texto).toMatch(/XLSX/i);
    expect(texto).toMatch(/25\s*MiB/i);
    expect(texto).toMatch(/2[\s\u00a0,]?000\s*filas/i);
    expect(texto).toMatch(/exporta|exportar/i);
  });

  it("R31: un 503 solo_lectura al validar o confirmar no reintenta automáticamente y bloquea envíos", async () => {
    let llamadasValidar = 0;
    let llamadasConfirmar = 0;
    let simularEnConfirmar = false;

    await montar({
      POST: async (ruta: string) => {
        if (ruta.endsWith("/hojas")) return { data: HOJAS };
        if (ruta.endsWith("/vistas-previas")) {
          if (!simularEnConfirmar) {
            llamadasValidar += 1;
            throw new ErrorDeApi(
              503,
              "solo_lectura",
              "La aplicación está en modo de solo lectura.",
            );
          }
          return { data: PREVIA_OK };
        }
        if (ruta.includes("/confirmaciones")) {
          llamadasConfirmar += 1;
          throw new ErrorDeApi(503, "solo_lectura", "La aplicación está en modo de solo lectura.");
        }
        throw new Error(`Ruta no simulada: ${ruta}`);
      },
    });

    await elegirArchivo();
    fireEvent.click(screen.getByRole("button", { name: "Validar archivo" }));
    expect(await screen.findByText(/solo lectura/i)).toBeTruthy();
    expect(llamadasValidar).toBe(1);

    // Probar también en confirmar: primero dejamos validar OK, luego 503 solo_lectura al confirmar.
    simularEnConfirmar = true;
    cleanup();
    await montar({
      POST: async (ruta: string) => {
        if (ruta.endsWith("/hojas")) return { data: HOJAS };
        if (ruta.endsWith("/vistas-previas")) return { data: PREVIA_OK };
        if (ruta.includes("/confirmaciones")) {
          llamadasConfirmar += 1;
          throw new ErrorDeApi(503, "solo_lectura", "La aplicación está en modo de solo lectura.");
        }
        throw new Error(`Ruta no simulada: ${ruta}`);
      },
    });
    await elegirArchivo();
    fireEvent.click(screen.getByRole("button", { name: "Validar archivo" }));
    expect(await screen.findByText("Tramos nuevos")).toBeTruthy();
    fireEvent.click(screen.getByRole("button", { name: "Confirmar importación" }));
    const dialogo = await screen.findByRole("dialog");
    fireEvent.click(within(dialogo).getByRole("button", { name: "Confirmar importación" }));
    expect(await within(dialogo).findByText(/solo lectura/i)).toBeTruthy();
    expect(llamadasConfirmar).toBe(1);
    expect(within(dialogo).queryByRole("button", { name: "Reintentar" })).toBeNull();
  });

  it("R34: un 409 al confirmar muestra el texto exacto de programación cambiada", async () => {
    await montar({
      POST: async (ruta: string) => {
        if (ruta.endsWith("/hojas")) return { data: HOJAS };
        if (ruta.endsWith("/vistas-previas")) return { data: PREVIA_OK };
        if (ruta.includes("/confirmaciones")) {
          throw new ErrorDeApi(
            409,
            "conflicto",
            "La programación cambió. Vuelve a validar el archivo",
          );
        }
        throw new Error(`Ruta no simulada: ${ruta}`);
      },
    });

    await elegirArchivo();
    fireEvent.click(screen.getByRole("button", { name: "Validar archivo" }));
    expect(await screen.findByText("Tramos nuevos")).toBeTruthy();
    fireEvent.click(screen.getByRole("button", { name: "Confirmar importación" }));
    const dialogo = await screen.findByRole("dialog");
    fireEvent.click(within(dialogo).getByRole("button", { name: "Confirmar importación" }));

    expect(
      await within(dialogo).findByText(/La programación cambió\. Vuelve a validar el archivo/),
    ).toBeTruthy();
  });

  it("R36: sin permiso muestra «Volver a Inicio»", async () => {
    await montar({ rol: "monitorista" });
    expect(await screen.findByText(/No tienes permiso para esta acción/)).toBeTruthy();
    const volver = screen.getByRole("link", { name: "Volver a Inicio" });
    expect(volver.getAttribute("href")).toBe("/inicio");
  });
  it("R33: durante la carga el foco sigue en el botón Validar archivo y el espacio de resultados está reservado", async () => {
    let resolverPrevia!: (valor: { data: unknown }) => void;
    await montar({
      POST: async (ruta: string) => {
        if (ruta.endsWith("/hojas")) return { data: HOJAS };
        if (ruta.endsWith("/vistas-previas")) {
          return new Promise((resolve) => {
            resolverPrevia = resolve;
          });
        }
        throw new Error(`Ruta no simulada: ${ruta}`);
      },
    });

    await elegirArchivo();
    const validar = screen.getByRole("button", { name: "Validar archivo" });
    validar.focus();
    fireEvent.click(validar);

    expect(document.activeElement).toBe(validar);
    const region = screen.getByLabelText("Vista previa de importación");
    expect(region.getAttribute("aria-busy")).toBe("true");
    expect(region.className).toMatch(/min-h-/);

    await act(async () => {
      resolverPrevia({ data: PREVIA_OK });
    });
    expect(await screen.findByText("Tramos nuevos")).toBeTruthy();
  });

  it("R35: «Ver viajes» lleva el periodo afectado en su enlace", async () => {
    await montar();
    await elegirArchivo();
    fireEvent.click(screen.getByRole("button", { name: "Validar archivo" }));
    expect(await screen.findByText("Tramos nuevos")).toBeTruthy();
    fireEvent.click(screen.getByRole("button", { name: "Confirmar importación" }));
    const dialogo = await screen.findByRole("dialog");
    fireEvent.click(within(dialogo).getByRole("button", { name: "Confirmar importación" }));

    const enlace = await screen.findByRole("link", { name: "Ver viajes" });
    const href = enlace.getAttribute("href") ?? "";
    expect(href).toContain("/viajes");
    expect(href).toContain("2026-12-16");
    expect(href).toContain("2026-12-17");
  });

  it("R35: si falla el refresco tras confirmar, permite repetir la consulta sin repetir la escritura", async () => {
    let llamadasConfirmar = 0;
    let llamadasPlantillas = 0;
    await montar({
      GET: async (ruta: string) => {
        if (ruta.includes("/plantillas")) {
          llamadasPlantillas += 1;
          if (llamadasPlantillas === 2) {
            throw new TypeError("red caída en refresco");
          }
          return { data: { plantillas: [] } };
        }
        throw new Error(`Ruta no simulada: ${ruta}`);
      },
      POST: async (ruta: string) => {
        if (ruta.endsWith("/hojas")) return { data: HOJAS };
        if (ruta.endsWith("/vistas-previas")) return { data: PREVIA_OK };
        if (ruta.includes("/confirmaciones")) {
          llamadasConfirmar += 1;
          return {
            data: {
              viajes_creados: 1,
              viajes_afectados: 2,
              tramos_creados: 3,
              desde: "2026-12-16",
              hasta: "2026-12-17",
            },
          };
        }
        throw new Error(`Ruta no simulada: ${ruta}`);
      },
    });

    await elegirArchivo();
    fireEvent.click(screen.getByRole("button", { name: "Validar archivo" }));
    expect(await screen.findByText("Tramos nuevos")).toBeTruthy();
    fireEvent.click(screen.getByRole("button", { name: "Confirmar importación" }));
    const dialogo = await screen.findByRole("dialog");
    fireEvent.click(within(dialogo).getByRole("button", { name: "Confirmar importación" }));

    expect(
      (await screen.findAllByText(/1 viaje creado y 3 tramos nuevos/)).length,
    ).toBeGreaterThanOrEqual(1);
    const reintentarRefresco = await screen.findByRole("button", { name: /Reintentar/i });
    fireEvent.click(reintentarRefresco);
    await waitFor(() => expect(llamadasPlantillas).toBe(3));
    expect(llamadasConfirmar).toBe(1);
  });

  it("R36: un 403 al validar o confirmar borra el archivo elegido, plantillas, confirmada y vista previa", async () => {
    let forzar403 = false;
    const qc = new QueryClient();
    qc.setQueryData(["viajes", { cliente_id: 2 }], { viajes: [] });
    await montarConRouter(
      <QueryClientProvider client={qc}>
        <Confirmaciones>
          <ImportarExcel
            api={
              {
                GET: vi.fn(async (ruta: string) => {
                  if (ruta.includes("/plantillas"))
                    return {
                      data: {
                        plantillas: [
                          {
                            id: 1,
                            nombre: "Base",
                            cliente_id: 2,
                            encabezados: [],
                            mapeo: {},
                            version: "v1",
                          },
                        ],
                      },
                    };
                  throw new Error(`Ruta no simulada: ${ruta}`);
                }),
                POST: vi.fn(async (ruta: string) => {
                  if (ruta.endsWith("/hojas")) return { data: HOJAS };
                  if (ruta.endsWith("/vistas-previas")) {
                    if (forzar403) throw new ErrorDeApi(403, "sin_permiso", "Sin permiso.");
                    return { data: PREVIA_OK };
                  }
                  if (ruta.includes("/confirmaciones")) {
                    return {
                      data: {
                        viajes_creados: 1,
                        viajes_afectados: 2,
                        tramos_creados: 3,
                        desde: "2026-12-16",
                        hasta: "2026-12-17",
                      },
                    };
                  }
                  throw new Error(`Ruta no simulada: ${ruta}`);
                }),
                PUT: vi.fn(async () => ({ data: {} })),
                DELETE: vi.fn(async () => ({ data: {} })),
              } as unknown as ClienteApi
            }
            rol="admin"
            clientes={CLIENTES}
          />
        </Confirmaciones>
      </QueryClientProvider>,
    );

    await elegirArchivo();
    fireEvent.click(screen.getByRole("button", { name: "Validar archivo" }));
    expect(await screen.findByText("Tramos nuevos")).toBeTruthy();

    forzar403 = true;
    fireEvent.click(screen.getByRole("button", { name: "Validar archivo" }));
    expect(await screen.findByText(/No tienes permiso para esta acción/)).toBeTruthy();
    expect(screen.queryByText("Tramos nuevos")).toBeNull();
    expect(qc.getQueryData(["viajes", { cliente_id: 2 }])).toBeUndefined();
    const entrada = document.querySelector('input[type="file"]') as HTMLInputElement | null;
    expect(entrada?.files?.length ?? 0).toBe(0);
  });

  it("R35: al confirmar invalida las consultas afectadas en caché sin volver a pedir las inactivas", async () => {
    const qc = new QueryClient();
    const clavesAfectadas = [
      ["viajes", { pagina: 1 }],
      ["inicio-destacado"],
      ["inicio-cronograma"],
      ["despachos"],
      ["kpis"],
      ["unidades"],
    ] as const;
    for (const clave of clavesAfectadas) qc.setQueryData(clave, { ok: true });
    qc.setQueryData(["fase"], { solo_lectura: false });
    qc.setQueryData(["sesion"], { rol: "admin" });

    const peticionesGet: string[] = [];
    await montarConRouter(
      <QueryClientProvider client={qc}>
        <Confirmaciones>
          <ImportarExcel
            api={
              {
                GET: vi.fn(async (ruta: string) => {
                  peticionesGet.push(ruta);
                  if (ruta.includes("/plantillas")) return { data: { plantillas: [] } };
                  throw new Error(`Ruta no simulada: ${ruta}`);
                }),
                POST: vi.fn(async (ruta: string) => {
                  if (ruta.endsWith("/hojas")) return { data: HOJAS };
                  if (ruta.endsWith("/vistas-previas")) return { data: PREVIA_OK };
                  if (ruta.includes("/confirmaciones")) {
                    return {
                      data: {
                        viajes_creados: 1,
                        viajes_afectados: 2,
                        tramos_creados: 3,
                        desde: "2026-12-16",
                        hasta: "2026-12-17",
                      },
                    };
                  }
                  throw new Error(`Ruta no simulada: ${ruta}`);
                }),
                PUT: vi.fn(async () => ({ data: {} })),
                DELETE: vi.fn(async () => ({ data: {} })),
              } as unknown as ClienteApi
            }
            rol="admin"
            clientes={CLIENTES}
          />
        </Confirmaciones>
      </QueryClientProvider>,
    );

    expect(screen.queryByLabelText("Vista previa de importación")).toBeNull();
    await elegirArchivo();
    fireEvent.click(screen.getByRole("button", { name: "Validar archivo" }));
    expect(await screen.findByText("Tramos nuevos")).toBeTruthy();
    fireEvent.click(screen.getByRole("button", { name: "Confirmar importación" }));
    const dialogo = await screen.findByRole("dialog");
    fireEvent.click(within(dialogo).getByRole("button", { name: "Confirmar importación" }));

    expect(
      (await screen.findAllByText(/1 viaje creado y 3 tramos nuevos/)).length,
    ).toBeGreaterThanOrEqual(1);
    for (const clave of clavesAfectadas) {
      expect(qc.getQueryState(clave)?.isInvalidated).toBe(true);
    }
    expect(qc.getQueryState(["fase"])?.isInvalidated).toBe(false);
    expect(qc.getQueryState(["sesion"])?.isInvalidated).toBe(false);
    expect(peticionesGet.every((r) => r.includes("/plantillas"))).toBe(true);
  });
});
