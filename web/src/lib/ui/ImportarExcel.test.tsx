// @vitest-environment happy-dom
// R29, R31–R35 y R6 (parte web): flujo de importación con la API simulada del
// contrato (tipos locales hasta que la parte 1 publique el contrato).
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
import { hoyEnCdmx } from "../dominio/fechas";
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

interface Escenario {
  plantillas?: unknown[];
  previa?: unknown;
  errorPrevia?: Error | null;
  confirmacion?: unknown;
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

async function montar(escenario: Escenario = {}, rol = "admin", soloLectura = false) {
  const llamadas: Array<{ metodo: string; ruta: string; cuerpo?: unknown }> = [];
  const api = {
    GET: vi.fn(async (ruta: string) => {
      llamadas.push({ metodo: "GET", ruta });
      if (ruta.includes("/plantillas")) return { data: { plantillas: escenario.plantillas ?? [] } };
      throw new Error(`Ruta no simulada: ${ruta}`);
    }),
    POST: vi.fn(async (ruta: string) => {
      llamadas.push({ metodo: "POST", ruta });
      if (ruta.endsWith("/hojas")) return { data: HOJAS };
      if (ruta.endsWith("/vistas-previas")) {
        if (escenario.errorPrevia) throw escenario.errorPrevia;
        return { data: escenario.previa ?? PREVIA_OK };
      }
      if (ruta.includes("/confirmaciones"))
        return {
          data: escenario.confirmacion ?? {
            viajes_creados: 1,
            viajes_afectados: 2,
            tramos_creados: 3,
            desde: "2026-12-16",
            hasta: "2026-12-17",
          },
        };
      throw new Error(`Ruta no simulada: ${ruta}`);
    }),
    PUT: vi.fn(async (ruta: string, opciones?: { body?: unknown }) => {
      llamadas.push({ metodo: "PUT", ruta, cuerpo: opciones?.body });
      return {
        data: {
          id: 9,
          nombre: "Plantilla nueva",
          cliente_id: 2,
          encabezados: [],
          mapeo: {},
          version: "v1",
        },
      };
    }),
    DELETE: vi.fn(async () => ({ data: {} })),
  };
  await montarConRouter(
    <Confirmaciones>
      <ImportarExcel
        api={api as unknown as ClienteApi}
        rol={rol}
        clientes={CLIENTES}
        soloLectura={soloLectura}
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
  // El nombre se ve una sola vez: en el control de archivo, sin repetirlo debajo (3b/4, H6).
  await waitFor(() => expect(entrada.files?.[0]?.name).toBe(nombre));
  expect(screen.queryAllByText(nombre)).toHaveLength(1);
}

describe("ImportarExcel", () => {
  it("r29_flujo_importar_y_cancelar_confirmación", async () => {
    const { api } = await montar();
    await elegirArchivo();
    fireEvent.click(screen.getByRole("button", { name: "Validar archivo" }));
    expect(await screen.findByText("Tramos nuevos")).toBeTruthy();
    fireEvent.click(screen.getByRole("button", { name: "Confirmar importación" }));
    const dialogo = await screen.findByRole("dialog");
    expect(within(dialogo).getByText(/Cliente: Logística Bajío/)).toBeTruthy();
    expect(within(dialogo).getByText(/Hoja: Hoja1/)).toBeTruthy();
    expect(within(dialogo).getByText(/Tramos nuevos: 2/)).toBeTruthy();
    expect(document.activeElement?.textContent).toContain("Cancelar");
    fireEvent.click(within(dialogo).getByRole("button", { name: "Cancelar" }));
    await waitFor(() => expect(screen.queryByRole("dialog")).toBeNull());
    // Al cancelar el diálogo, la vista previa se conserva sin aplicar.
    expect(screen.getByText("Tramos nuevos")).toBeTruthy();
    expect(api.POST).not.toHaveBeenCalledWith(
      expect.stringContaining("/confirmaciones"),
      expect.anything(),
    );
    // Cambiar el archivo invalida la confirmación: la vista previa desaparece.
    fireEvent.change(screen.getByLabelText(/Archivo de Excel/), {
      target: {
        files: [
          new File(["y"], "otro.xlsx", {
            type: "application/vnd.openxmlformats-officedocument.spreadsheetml.sheet",
          }),
        ],
      },
    });
    await waitFor(() => expect(screen.queryByText("Tramos nuevos")).toBeNull());
  });

  it("r31_solo_lectura_bloquea_envíos", async () => {
    await montar({}, "admin", true);
    expect(screen.getByText(/modo de solo lectura/)).toBeTruthy();
    expect(
      (screen.getByRole("button", { name: "Validar archivo" }) as HTMLButtonElement).disabled,
    ).toBe(true);
  });

  it("r32_vacíos_con_siguiente_paso", async () => {
    await montar();
    expect(await screen.findByText("Selecciona un archivo de Excel.")).toBeTruthy();
    expect(await screen.findByText("No hay plantillas para este cliente.")).toBeTruthy();
    expect(screen.getByRole("button", { name: "Mapeo manual" })).toBeTruthy();
    const entrada = screen.getByLabelText(/Archivo de Excel/);
    expect(entrada).toBeTruthy();
  });

  it("r32_vacíos_con_siguiente_paso: solo duplicados ofrece ver viajes", async () => {
    await montar({
      previa: {
        ...PREVIA_OK,
        totales: { seleccionadas: 2, nuevas: 0, omitidas: 2, con_errores: 0, avisos: 0 },
      },
    });
    await elegirArchivo();
    fireEvent.click(screen.getByRole("button", { name: "Validar archivo" }));
    expect(await screen.findByText("No hay tramos nuevos por importar.")).toBeTruthy();
    expect(screen.getByRole("link", { name: "Ver viajes" })).toBeTruthy();
  });

  it("r34_errores_junto_al_campo_y_reintento", async () => {
    let intento = 0;
    const previaError = {
      ...PREVIA_OK,
      totales: { seleccionadas: 3, nuevas: 1, omitidas: 0, con_errores: 1, avisos: 0 },
      filas: [
        {
          numero: 12,
          diagnosticos: [
            {
              fila: 12,
              campo: "cita_carga",
              gravedad: "error",
              codigo: "orden_horarios",
              mensaje: "La cita de carga debe ser posterior a la salida de patio.",
              correccion: "Corrige el archivo y vuelve a validarlo.",
            },
          ],
        },
      ],
    };
    const { api } = await montar({ previa: previaError });
    (api.POST as ReturnType<typeof vi.fn>).mockImplementation(async (ruta: string) => {
      if (ruta.endsWith("/hojas")) return { data: HOJAS };
      if (ruta.endsWith("/vistas-previas")) return { data: previaError };
      throw new Error(`Ruta no simulada: ${ruta}`);
    });
    void intento;
    await elegirArchivo();
    fireEvent.click(screen.getByRole("button", { name: "Validar archivo" }));
    expect(
      await screen.findByText(
        "Fila 12. La cita de carga debe ser posterior a la salida de patio. Corrige el archivo y vuelve a validarlo.",
      ),
    ).toBeTruthy();
  });

  it("r34_errores_junto_al_campo_y_reintento: red caída deja reintentar con bloqueos y seguir editando", async () => {
    let fallar = true;
    const { api } = await montar();
    (api.POST as ReturnType<typeof vi.fn>).mockImplementation(async (ruta: string) => {
      if (ruta.endsWith("/hojas")) return { data: HOJAS };
      if (ruta.endsWith("/vistas-previas")) {
        if (fallar) {
          fallar = false;
          throw new TypeError("red caída");
        }
        return { data: PREVIA_OK };
      }
      throw new Error(`Ruta no simulada: ${ruta}`);
    });
    await elegirArchivo();
    fireEvent.click(screen.getByRole("button", { name: "Validar archivo" }));
    expect(await screen.findByText(/No se pudo validar el archivo|red caída/)).toBeTruthy();
    expect(screen.getByRole("button", { name: "Reintentar" })).toBeTruthy();
    expect(screen.getByRole("button", { name: "Seguir editando" })).toBeTruthy();
    fireEvent.click(screen.getByRole("button", { name: "Seguir editando" }));
    await waitFor(() =>
      expect(screen.queryByRole("button", { name: "Seguir editando" })).toBeNull(),
    );
  });

  it("r35_éxito_anuncia_conteos_y_refresca", async () => {
    const { llamadas } = await montar();
    await elegirArchivo();
    fireEvent.click(screen.getByRole("button", { name: "Validar archivo" }));
    expect(await screen.findByText("Tramos nuevos")).toBeTruthy();
    fireEvent.click(screen.getByRole("button", { name: "Confirmar importación" }));
    const dialogo = await screen.findByRole("dialog");
    fireEvent.click(within(dialogo).getByRole("button", { name: "Confirmar importación" }));
    // El aviso de la validación llega antes que el de la confirmación:
    // se espera al texto de esta última, no a la primera aparición.
    await screen.findByText(/Importación aplicada:/);
    const avisos = await screen.findAllByRole("status");
    expect(avisos.some((a) => a.textContent?.includes("Importación aplicada:"))).toBe(true);
    expect(avisos.some((a) => a.textContent?.includes("1 viaje creado"))).toBe(true);
    expect(avisos.some((a) => a.textContent?.includes("3 tramos nuevos"))).toBe(true);
    expect(
      (await screen.findAllByText(/1 viaje creado y 3 tramos nuevos/)).length,
    ).toBeGreaterThanOrEqual(1);
    expect(screen.getByRole("link", { name: "Ver viajes" })).toBeTruthy();
    // Tras confirmar se vuelve a consultar el catálogo (refresco sin repetir la escritura).
    await waitFor(() =>
      expect(
        llamadas.filter((l) => l.ruta.includes("/plantillas") && l.metodo === "GET").length,
      ).toBeGreaterThan(1),
    );
  });

  it("r6_errores_de_contrato_junto_al_campo", async () => {
    const { api } = await montar({
      errorPrevia: new ErrorDeApi(
        409,
        "conflicto",
        "Alguien cambió estos datos mientras los editabas. Vuelve a cargarlos y revisas tus cambios.",
      ),
    });
    await elegirArchivo();
    const enviar = screen.getByRole("button", { name: "Validar archivo" });
    expect(enviar.getAttribute("type")).toBe("submit");
    expect(enviar.closest("form")).toBeTruthy();
    fireEvent.click(enviar);
    expect(
      await screen.findByText(/Alguien cambió estos datos mientras los editabas/),
    ).toBeTruthy();
    // Lo capturado se conserva: el archivo elegido sigue ahí.
    expect((screen.getByLabelText(/Archivo de Excel/) as HTMLInputElement).files?.[0]?.name).toBe(
      "programacion.xlsx",
    );
    expect(api.POST).toHaveBeenCalled();
  });

  it("r29/r10_correspondencias_como_tabla_obligatorios_primero_y_opcionales_plegados", async () => {
    await montar();
    await elegirArchivo();
    // La tabla de correspondencias existe con sus tres columnas (3b/1).
    const tabla = await screen.findByRole("table", { name: "Correspondencias de columnas" });
    expect(within(tabla).getByRole("columnheader", { name: "Dato de Tracker" })).toBeTruthy();
    expect(within(tabla).getByRole("columnheader", { name: "Columna del archivo" })).toBeTruthy();
    // Los obligatorios van primero y visibles; los opcionales, plegados con su cuenta.
    expect(within(tabla).getByLabelText(/Folio/)).toBeTruthy();
    const plegador = screen.getByRole("button", { name: /opcionales, \d+ asignados/ });
    expect(plegador.textContent).toContain("opcionales");
    // Un obligatorio sin asignar se señala en su fila. Primero se espera a que
    // la inspección asigne el mapeo automático (Folio ← «Folio»).
    const selectorFolio = within(tabla).getByLabelText(/Folio/) as HTMLSelectElement;
    await waitFor(() => expect(selectorFolio.value).toBe("Folio"));
    fireEvent.change(selectorFolio, { target: { value: "" } });
    expect(await within(tabla).findByText("Falta asignar la columna.")).toBeTruthy();
    // Al desplegar aparecen los opcionales.
    fireEvent.click(plegador);
    expect((await screen.findAllByLabelText(/Placas/)).length).toBeGreaterThanOrEqual(1);
  });

  it("r10_filtro_solo_esta_fecha_con_hoy_de_cdmx_y_opcion_toda_la_hoja", async () => {
    await montar();
    const fecha = screen.getByLabelText(/^Fecha$/i) as HTMLInputElement;
    expect(fecha.value).toBe(hoyEnCdmx());
    const modo = screen.getByRole("combobox", { name: /Filtro de fecha/ }) as HTMLSelectElement;
    expect(modo.value).toBe("solo_fecha");
    fireEvent.change(modo, { target: { value: "toda_la_hoja" } });
    await waitFor(() => expect(screen.queryByLabelText(/^Fecha$/i)).toBeNull());
  });

  it("r29_vista_previa_con_indicadores_y_confirmar_explica_el_bloqueo_con_errores", async () => {
    await montar({
      previa: {
        ...PREVIA_OK,
        totales: { seleccionadas: 3, nuevas: 1, omitidas: 0, con_errores: 1, avisos: 0 },
        filas: [
          {
            numero: 12,
            diagnosticos: [
              {
                fila: 12,
                campo: "cita_carga",
                gravedad: "error",
                codigo: "orden_horarios",
                mensaje: "La cita de carga debe ser posterior a la salida de patio.",
                correccion: "Corrige el archivo y vuelve a validarlo.",
              },
            ],
          },
        ],
      },
    });
    await elegirArchivo();
    fireEvent.click(screen.getByRole("button", { name: "Validar archivo" }));
    expect(await screen.findByText("Tramos nuevos")).toBeTruthy();
    expect(screen.getByText("Con errores")).toBeTruthy();
    expect(screen.getByText(/No se puede confirmar: hay 1 fila con errores/)).toBeTruthy();
    expect(
      (screen.getByRole("button", { name: "Confirmar importación" }) as HTMLButtonElement).disabled,
    ).toBe(true);
  });

  it("r29_cambiar_de_hoja_anula_la_vista_previa_y_repropone_el_mapeo", async () => {
    const { api } = await montar();
    (api.POST as ReturnType<typeof vi.fn>).mockImplementation(async (ruta: string) => {
      if (ruta.endsWith("/hojas"))
        return {
          data: {
            hojas: [
              HOJAS.hojas[0],
              {
                nombre: "Hoja2",
                fila_encabezado: 1,
                encabezados: [
                  "Folio",
                  "Unidad2",
                  "Operador",
                  "Fecha2",
                  "Origen",
                  "Destino",
                  "Salida",
                  "Cita",
                  "SalidaC",
                  "Descarga",
                ],
              },
            ],
          },
        };
      if (ruta.endsWith("/vistas-previas")) return { data: PREVIA_OK };
      throw new Error(`Ruta no simulada: ${ruta}`);
    });
    await elegirArchivo();
    fireEvent.click(screen.getByRole("button", { name: "Validar archivo" }));
    expect(await screen.findByText("Tramos nuevos")).toBeTruthy();
    const selectorHoja = screen.getByLabelText(/^Hoja/) as HTMLSelectElement;
    fireEvent.change(selectorHoja, { target: { value: "Hoja2" } });
    await waitFor(() => expect(screen.queryByText("Tramos nuevos")).toBeNull());
    const folio = (await screen.findAllByLabelText(/Folio/))[0] as HTMLSelectElement;
    await waitFor(() => expect(folio.value).toBe("Folio"));
    const salida = (await screen.findAllByLabelText(/Salida de patio/))[0] as HTMLSelectElement;
    await waitFor(() => expect(salida.value).toBe(""));
  });

  it("r29_una_respuesta_vieja_no_revive_la_vista_previa_tras_cambiar_de_cliente", async () => {
    let resolver: ((valor: unknown) => void) | null = null;
    const { api } = await montar();
    (api.POST as ReturnType<typeof vi.fn>).mockImplementation(async (ruta: string) => {
      if (ruta.endsWith("/hojas")) return { data: HOJAS };
      if (ruta.endsWith("/vistas-previas"))
        return new Promise((resolve) => {
          resolver = resolve;
        });
      throw new Error(`Ruta no simulada: ${ruta}`);
    });
    await elegirArchivo();
    fireEvent.click(screen.getByRole("button", { name: "Validar archivo" }));
    fireEvent.change(screen.getByLabelText(/^Cliente/), { target: { value: "3" } });
    const { act } = await import("@testing-library/react");
    await act(async () => {
      resolver?.({ data: PREVIA_OK });
    });
    expect(screen.queryByText("Tramos nuevos")).toBeNull();
  });

  it("r35_confirmar_doble_clic_y_reintento_usan_la_misma_clave_y_el_error_sale_en_el_diálogo", async () => {
    const claves: string[] = [];
    let resolverConfirmacion: ((valor: unknown) => void) | null = null;
    let intento = 0;
    const { api } = await montar();
    (api.POST as ReturnType<typeof vi.fn>).mockImplementation(
      async (ruta: string, opciones?: { params?: { header?: Record<string, string> } }) => {
        if (ruta.endsWith("/hojas")) return { data: HOJAS };
        if (ruta.endsWith("/vistas-previas")) return { data: PREVIA_OK };
        if (ruta.includes("/confirmaciones")) {
          claves.push(opciones?.params?.header?.["Idempotency-Key"] ?? "");
          intento++;
          if (intento === 1) throw new TypeError("red caída");
          return new Promise((resolve) => {
            resolverConfirmacion = resolve;
          });
        }
        throw new Error(`Ruta no simulada: ${ruta}`);
      },
    );
    await elegirArchivo();
    fireEvent.click(screen.getByRole("button", { name: "Validar archivo" }));
    expect(await screen.findByText("Tramos nuevos")).toBeTruthy();
    fireEvent.click(screen.getByRole("button", { name: "Confirmar importación" }));
    const dialogo = await screen.findByRole("dialog");
    const botonConfirmar = within(dialogo).getByRole("button", { name: "Confirmar importación" });
    fireEvent.click(botonConfirmar);
    // El error del intento sale dentro del diálogo, con su «Reintentar».
    expect(await within(dialogo).findByText(/No se pudo confirmar|red caída/)).toBeTruthy();
    const botonReintentar = within(dialogo).getByRole("button", { name: "Reintentar" });
    fireEvent.click(botonReintentar);
    fireEvent.click(botonReintentar);
    expect(claves).toHaveLength(2);
    expect(claves[0]).toBe(claves[1]);
    expect(claves[0]).not.toBe("");
    const { act } = await import("@testing-library/react");
    await act(async () => {
      resolverConfirmacion?.({
        data: { viajes_creados: 1, tramos_creados: 3, desde: "2026-12-16", hasta: "2026-12-17" },
      });
    });
    expect(
      (await screen.findAllByText(/1 viaje creado y 3 tramos nuevos/)).length,
    ).toBeGreaterThanOrEqual(1);
  });

  it("r31_confirmar_queda_bloqueado_en_solo_lectura_aun_con_vista_previa", async () => {
    const { api } = await montar();
    cleanup();
    const vista = render(
      <Confirmaciones>
        <ImportarExcel api={api as unknown as ClienteApi} rol="admin" clientes={CLIENTES} />
      </Confirmaciones>,
    );
    await elegirArchivo();
    fireEvent.click(screen.getByRole("button", { name: "Validar archivo" }));
    expect(await screen.findByText("Tramos nuevos")).toBeTruthy();
    expect(
      (screen.getByRole("button", { name: "Confirmar importación" }) as HTMLButtonElement).disabled,
    ).toBe(false);
    // La fase se apaga con la vista previa a la vista: confirmar se bloquea (W2).
    vista.rerender(
      <Confirmaciones>
        <ImportarExcel
          api={api as unknown as ClienteApi}
          rol="admin"
          clientes={CLIENTES}
          soloLectura
        />
      </Confirmaciones>,
    );
    await waitFor(() =>
      expect(
        (screen.getByRole("button", { name: "Confirmar importación" }) as HTMLButtonElement)
          .disabled,
      ).toBe(true),
    );
  });

  it("r34_los_diagnósticos_se_muestran_por_partes_con_el_total", async () => {
    await montar({
      previa: {
        ...PREVIA_OK,
        totales: {
          seleccionadas: 15,
          nuevas: 0,
          omitidas: 0,
          con_errores: 15,
          avisos: 0,
          fuera_de_fecha: 0,
          viajes: 0,
        },
        filas: Array.from({ length: 15 }, (_, i) => ({
          numero: i + 2,
          diagnosticos: [
            {
              fila: i + 2,
              campo: "cita_carga",
              gravedad: "error",
              codigo: "orden_horarios",
              mensaje: `Diagnóstico número ${i + 1}.`,
              correccion: "Corrige el archivo.",
            },
          ],
        })),
      },
    });
    await elegirArchivo();
    fireEvent.click(screen.getByRole("button", { name: "Validar archivo" }));
    expect(await screen.findByText(/Mostrando 10 de 15 diagnósticos/)).toBeTruthy();
    expect(screen.getByText(/Diagnóstico número 1\./)).toBeTruthy();
    expect(screen.queryByText(/Diagnóstico número 15\./)).toBeNull();
    fireEvent.click(screen.getByRole("button", { name: "Mostrar más diagnósticos" }));
    expect(await screen.findByText(/Diagnóstico número 15\./)).toBeTruthy();
    expect(screen.getByText(/Mostrando 15 de 15 diagnósticos/)).toBeTruthy();
  });

  it("r29_cambiar_el_filtro_de_fecha_anula_la_vista_previa", async () => {
    await montar();
    await elegirArchivo();
    fireEvent.click(screen.getByRole("button", { name: "Validar archivo" }));
    expect(await screen.findByText("Tramos nuevos")).toBeTruthy();
    fireEvent.change(screen.getByRole("combobox", { name: /Filtro de fecha/ }), {
      target: { value: "toda_la_hoja" },
    });
    await waitFor(() => expect(screen.queryByText("Tramos nuevos")).toBeNull());
  });

  it("r29_otro_archivo_no_hereda_el_mapeo_del_anterior", async () => {
    const { api } = await montar();
    const encabezados1 = [...HOJAS.hojas[0]!.encabezados, "UnidadX"];
    const encabezados2 = HOJAS.hojas[0]!.encabezados;
    let inspecciones = 0;
    (api.POST as ReturnType<typeof vi.fn>).mockImplementation(async (ruta: string) => {
      if (ruta.endsWith("/hojas")) {
        inspecciones++;
        const encabezados = inspecciones === 1 ? encabezados1 : encabezados2;
        return {
          data: {
            hojas: [
              {
                nombre: "Hoja1",
                fila_encabezado: 1,
                columnas: [],
                ejemplo: [],
                filas: 3,
                oculta: false,
                encabezados,
              },
            ],
            solo_lectura: false,
          },
        };
      }
      if (ruta.endsWith("/vistas-previas")) return { data: PREVIA_OK };
      throw new Error(`Ruta no simulada: ${ruta}`);
    });
    await elegirArchivo("uno.xlsx");
    const unidad = (
      await screen.findAllByLabelText(/Unidad \(económico\)/)
    )[0] as HTMLSelectElement;
    fireEvent.change(unidad, { target: { value: "UnidadX" } });
    expect(unidad.value).toBe("UnidadX");
    await elegirArchivo("dos.xlsx");
    const unidad2 = (
      await screen.findAllByLabelText(/Unidad \(económico\)/)
    )[0] as HTMLSelectElement;
    await waitFor(() => expect(unidad2.value).toBe("Unidad"));
  });

  it("r29_encabezado_repetido_se_elige_por_columna_y_se_manda_elegida", async () => {
    const { api } = await montar();
    const encabezados = [
      "Folio",
      "Unidad",
      "Operador",
      "Fecha",
      "Origen",
      "Destino",
      "Salida de patio",
      "Cita de carga",
      "Cita de carga",
      "Descarga",
    ];
    const captura: { opciones: { columnas?: Record<string, number> } | null } = { opciones: null };
    (api.POST as ReturnType<typeof vi.fn>).mockImplementation(
      async (ruta: string, opciones?: { body?: FormData }) => {
        if (ruta.endsWith("/hojas"))
          return {
            data: {
              hojas: [
                {
                  nombre: "Hoja1",
                  fila_encabezado: 1,
                  columnas: [],
                  ejemplo: [],
                  filas: 3,
                  oculta: false,
                  encabezados,
                },
              ],
              solo_lectura: false,
            },
          };
        if (ruta.endsWith("/vistas-previas")) {
          captura.opciones = JSON.parse(String(opciones?.body?.get("opciones") ?? "{}")) as {
            columnas?: Record<string, number>;
          };
          return { data: PREVIA_OK };
        }
        throw new Error(`Ruta no simulada: ${ruta}`);
      },
    );
    await elegirArchivo();
    const cita = (await screen.findAllByLabelText(/Cita de carga/))[0] as HTMLSelectElement;
    const opcion = Array.from(cita.options).find(
      (o) => o.textContent === "Cita de carga (columna I)",
    );
    expect(opcion).toBeTruthy();
    fireEvent.change(cita, { target: { value: opcion!.value } });
    fireEvent.click(screen.getByRole("button", { name: "Validar archivo" }));
    expect(await screen.findByText("Tramos nuevos")).toBeTruthy();
    expect(captura.opciones?.columnas?.cita_carga).toBe(9);
  });

  it("r34_descargar_diagnosticos_muestra_el_error_y_permite_repetir", async () => {
    const { api } = await montar({
      previa: {
        ...PREVIA_OK,
        totales: { ...PREVIA_OK.totales, con_errores: 1 },
        filas: [
          {
            numero: 2,
            diagnosticos: [
              {
                fila: 2,
                campo: "cita_carga",
                gravedad: "error",
                codigo: "orden_horarios",
                mensaje: "Diagnóstico de prueba.",
                correccion: "Corrige el archivo.",
              },
            ],
          },
        ],
      },
    });
    let intentos = 0;
    (api.GET as ReturnType<typeof vi.fn>).mockImplementation(async (ruta: string) => {
      if (ruta.includes("/plantillas")) return { data: { plantillas: [], solo_lectura: false } };
      if (ruta.includes("errores.csv")) {
        intentos++;
        if (intentos === 1) throw new TypeError("red caída");
        return { data: new Blob(["a,b"], { type: "text/csv" }) };
      }
      throw new Error(`Ruta no simulada: ${ruta}`);
    });
    const urls = vi.fn(() => "blob:prueba");
    Object.assign(URL, { createObjectURL: urls, revokeObjectURL: vi.fn() });
    await elegirArchivo();
    fireEvent.click(screen.getByRole("button", { name: "Validar archivo" }));
    expect(await screen.findByText("Tramos nuevos")).toBeTruthy();
    fireEvent.click(screen.getByRole("button", { name: "Descargar diagnósticos" }));
    expect(await screen.findByText(/No se pudo descargar/)).toBeTruthy();
    fireEvent.click(screen.getByRole("button", { name: "Descargar diagnósticos" }));
    await waitFor(() => expect(urls).toHaveBeenCalled());
    expect(intentos).toBe(2);
  });

  it("r29_sin_permiso_para_no_admin", async () => {
    await montar({}, "monitorista");
    expect(await screen.findByText(/No tienes permiso para esta acción/)).toBeTruthy();
    expect(screen.queryByRole("button", { name: "Validar archivo" })).toBeNull();
  });

  it("r34_inspeccionar_el_archivo_sin_respuesta_muestra_el_error", async () => {
    const { api } = await montar();
    (api.POST as ReturnType<typeof vi.fn>).mockImplementation(async (ruta: string) => {
      if (ruta.endsWith("/hojas")) throw new TypeError("red caída");
      throw new Error(`Ruta no simulada: ${ruta}`);
    });
    await elegirArchivo();
    expect(await screen.findByText(/No se pudo inspeccionar/)).toBeTruthy();
  });

  it("r33_validar_dos_veces_seguido_no_duplica_la_peticion", async () => {
    const { api } = await montar();
    await elegirArchivo();
    let llamadasPrevia = 0;
    let resolver!: (valor: { data: unknown }) => void;
    (api.POST as ReturnType<typeof vi.fn>).mockImplementation(async (ruta: string) => {
      if (ruta.endsWith("/vistas-previas")) {
        llamadasPrevia += 1;
        return await new Promise<{ data: unknown }>((resolve) => {
          resolver = resolve;
        });
      }
      if (ruta.endsWith("/hojas")) return { data: HOJAS };
      throw new Error(`Ruta no simulada: ${ruta}`);
    });
    const formulario = document.querySelector("form")!;
    fireEvent.submit(formulario);
    fireEvent.submit(formulario);
    expect(llamadasPrevia).toBe(1);
    resolver({ data: PREVIA_OK });
    expect(await screen.findByText("Tramos nuevos")).toBeTruthy();
  });

  it("r29_confirmar_sin_tramos_nuevos_ni_omitidos_no_se_ofrece", async () => {
    await montar({
      previa: {
        ...PREVIA_OK,
        totales: { seleccionadas: 0, nuevas: 0, omitidas: 0, con_errores: 0, avisos: 0 },
      },
    });
    await elegirArchivo();
    fireEvent.click(screen.getByRole("button", { name: "Validar archivo" }));
    expect(await screen.findByText("Tramos nuevos")).toBeTruthy();
    expect(
      (screen.getByRole("button", { name: "Confirmar importación" }) as HTMLButtonElement).disabled,
    ).toBe(true);
  });

  it("r29_cambiar_de_archivo_deja_de_usar_la_plantilla_anterior", async () => {
    const { api } = await montar({
      plantillas: [
        {
          id: 5,
          nombre: "Semanal",
          cliente_id: 2,
          encabezados: [],
          mapeo: { folio: "Folio" },
          version: "v1",
        },
      ],
    });
    await elegirArchivo();
    fireEvent.change(screen.getByLabelText(/^Plantilla/), {
      target: { value: "5" },
    });
    await elegirArchivo("otro.xlsx");
    expect(screen.getByLabelText(/^Plantilla/)).toHaveProperty("value", "");
    void api;
  });

  it("r7_una_plantilla_incompleta_se_guarda_y_muestra_los_destinos_que_faltan", async () => {
    const { llamadas } = await montar({
      plantillas: [
        {
          id: 5,
          nombre: "Incompleta",
          cliente_id: 2,
          encabezados: ["Folio", "Unidad"],
          mapeo: { folio: "Folio", unidad: "Unidad" },
          version: "v1",
        },
      ],
    });
    await elegirArchivo();
    // Al aplicar la plantilla incompleta, los obligatorios sin asignar se
    // señalan campo por campo antes de validar.
    fireEvent.change(screen.getByLabelText(/^Plantilla/), {
      target: { value: "5" },
    });
    expect((await screen.findAllByText("Falta asignar la columna.")).length).toBeGreaterThan(0);
    // Y se puede guardar tal cual, con solo esas dos correspondencias.
    fireEvent.change(screen.getByLabelText(/Nombre de la plantilla/), {
      target: { value: "Incompleta" },
    });
    fireEvent.click(screen.getByRole("button", { name: "Guardar plantilla" }));
    await waitFor(() => expect(llamadas.some((l) => l.metodo === "PUT")).toBe(true));
    const puesta = llamadas.find((l) => l.metodo === "PUT");
    expect(puesta?.cuerpo).toMatchObject({
      nombre: "Incompleta",
      mapeo: { folio: "Folio", unidad: "Unidad" },
    });
    expect(await screen.findByText("Plantilla guardada.")).toBeTruthy();
  });

  it("r33_validar_exitoso_anuncia_el_resultado", async () => {
    await montar();
    await elegirArchivo();
    fireEvent.click(screen.getByRole("button", { name: "Validar archivo" }));
    expect(await screen.findByText("Tramos nuevos")).toBeTruthy();
    const avisos = await screen.findAllByRole("status");
    expect(avisos.some((a) => a.textContent?.includes("Vista previa lista: 2 tramos nuevos"))).toBe(
      true,
    );
  });
});
