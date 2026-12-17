// @vitest-environment happy-dom
// R51–R62: el formulario de Planificar (crear, duplicar, agregar y corregir)
// con la API simulada por el cliente tipado (GET/POST/PATCH del contrato).
import { QueryClient, QueryClientProvider } from "@tanstack/react-query";
import { act, cleanup, fireEvent, render, screen, waitFor } from "@testing-library/react";
import {
  RouterContextProvider,
  RouterProvider,
  createMemoryHistory,
  createRootRoute,
  createRoute,
  createRouter,
} from "@tanstack/react-router";
import userEvent from "@testing-library/user-event";
import { afterEach, describe, expect, it, vi } from "vitest";

import { ErrorDeApi, type ClienteApi } from "../../../lib/auth/api";
import { DatosGenerales } from "./DatosGenerales";
import { FormularioViajeInterno } from "./FormularioViaje";
import type { ViajeDetalle } from "./envio";

const HOY = "2026-12-16";

afterEach(cleanup);

interface Llamada {
  ruta: string;
  init?: RequestInit | undefined;
}

/** Arma la URL y el init normalizados que registran las llamadas de la prueba. */
function normalizar(
  ruta: string,
  opciones:
    | {
        params?: {
          header?: Record<string, string>;
          path?: Record<string, unknown>;
          query?: Record<string, unknown>;
        };
        body?: unknown;
        signal?: AbortSignal;
      }
    | undefined,
  metodo: string,
): Llamada {
  let url = ruta;
  for (const [clave, valor] of Object.entries(opciones?.params?.path ?? {}))
    url = url.replace(`{${clave}}`, String(valor));
  const consulta = new URLSearchParams(
    Object.entries(opciones?.params?.query ?? {}).map(([clave, valor]) => [clave, String(valor)]),
  ).toString();
  if (consulta) url = `${url}?${consulta}`;
  return {
    ruta: url,
    init: {
      method: metodo,
      ...(opciones?.params?.header ? { headers: opciones.params.header } : {}),
      ...(opciones?.signal ? { signal: opciones.signal } : {}),
      ...(opciones?.body !== undefined ? { body: JSON.stringify(opciones.body) } : {}),
    },
  };
}

function apiFalsa(alPedir?: (llamada: Llamada) => unknown) {
  const llamadas: Llamada[] = [];
  const responder = (llamada: Llamada) => {
    llamadas.push(llamada);
    if (alPedir) {
      const respuesta = alPedir(llamada);
      if (respuesta !== undefined) return respuesta;
    }
    const ruta = llamada.ruta;
    if (ruta.startsWith("/api/v2/unidades"))
      return {
        unidades: [
          { id: 11, economico: "101", placas: "ABC-1", operador_id: 5, version: "u11" },
          { id: 12, economico: "102", placas: null, operador_id: 6, version: "u12" },
        ],
      };
    if (ruta.startsWith("/api/v2/operadores"))
      return {
        operadores: [
          { id: 5, nombre: "Juan Pérez", version: "o5", created_at: HOY, updated_at: HOY },
          { id: 6, nombre: "Ana Torres", version: "o6", created_at: HOY, updated_at: HOY },
        ],
        total: 2,
      };
    if (ruta.startsWith("/api/v2/rutas-frecuentes"))
      return {
        rutas: [
          {
            id: 7,
            ruta: "León → Querétaro",
            origen: "Patio León",
            lugar_carga: "Planta Silao",
            destino: "Patio Querétaro",
            instrucciones: "Caseta 2",
            etiqueta: "León → Querétaro",
            veces_usada: 3,
            es_favorito: false,
            es_ruta_frecuente: false,
          },
        ],
        total: 1,
      };
    if (ruta.startsWith("/api/v2/empalmes")) return { empalmes: [] };
    if (ruta.startsWith("/api/v2/viajes")) return { viaje: { id: 301, folio: "TN-1" } };
    return {};
  };
  const cliente = {
    GET: vi.fn(async (ruta: string, opciones?: never) => ({
      data: responder(normalizar(ruta, opciones, "GET")),
    })),
    POST: vi.fn(async (ruta: string, opciones?: never) => ({
      data: responder(normalizar(ruta, opciones, "POST")),
    })),
    PATCH: vi.fn(async (ruta: string, opciones?: never) => ({
      data: responder(normalizar(ruta, opciones, "PATCH")),
    })),
  };
  return { api: cliente as unknown as ClienteApi, llamadas };
}

function montar(
  api: ClienteApi,
  extra: Partial<Parameters<typeof FormularioViajeInterno>[0]> = {},
) {
  const alTerminar = vi.fn();
  const queryClient = new QueryClient({
    defaultOptions: { queries: { retry: false } },
  });
  render(
    <QueryClientProvider client={queryClient}>
      <FormularioViajeInterno
        api={api}
        clientes={[{ id: 2, nombre: "Logística Bajío" }]}
        hoy={HOY}
        modo="crear"
        escrituraHabilitada
        alTerminar={alTerminar}
        {...extra}
      />
    </QueryClientProvider>,
  );
  return { alTerminar, queryClient };
}

function cambiar(etiqueta: string | RegExp, valor: string) {
  const buscador =
    typeof etiqueta === "string"
      ? new RegExp(etiqueta.replace(/[.*+?^${}()|[\]\\]/g, "\\$&"))
      : etiqueta;
  fireEvent.change(screen.getByLabelText(buscador), { target: { value: valor } });
}

function cambiarUltimo(etiqueta: string, valor: string) {
  const buscador = new RegExp(etiqueta.replace(/[.*+?^${}()|[\]\\]/g, "\\$&"));
  const campos = screen.getAllByLabelText(buscador) as HTMLInputElement[];
  fireEvent.change(campos.at(-1)!, { target: { value: valor } });
}

async function llenarValido() {
  cambiar(/Folio/, "TN-1");
  await screen.findByRole("option", { name: "101 · ABC-1" });
  cambiar("Unidad", "11");
  cambiar("Origen", "Patio León");
  cambiarUltimo("Destino", "Patio Querétaro");
  cambiarUltimo("Salida de patio (fecha)", HOY);
  cambiar("Salida de patio (hora)", "08:40");
  cambiar("Cita de carga (fecha)", HOY);
  cambiar("Cita de carga (hora)", "09:00");
  cambiar("Salida de carga (fecha)", HOY);
  cambiar("Salida de carga (hora)", "10:00");
  cambiar("Descarga (fecha)", HOY);
  cambiar("Descarga (hora)", "18:00");
}

function viajePrecargado(): ViajeDetalle {
  const tramoBase = {
    con_retraso: false,
    created_at: `${HOY}T05:00:00-06:00`,
    updated_at: `${HOY}T05:00:00-06:00`,
    es_favorito: false,
    es_ruta_frecuente: false,
    incidencias: [],
    veces_usada: 0,
    viaje_id: 201,
  };
  return {
    id: 201,
    folio: "TN-48340",
    cliente_id: 2,
    cliente_nombre: "Logística Bajío",
    con_incidencias: false,
    con_retraso: false,
    created_at: `${HOY}T05:00:00-06:00`,
    economico: "101",
    es_multi_dia: false,
    operador: "Juan Pérez",
    version: "v7",
    estado: "en_curso",
    fecha_inicio: HOY,
    fecha_fin: HOY,
    total_tramos: 2,
    tramos_completados: 1,
    unidad_id: 11,
    updated_at: `${HOY}T05:00:00-06:00`,
    tramos: [
      {
        ...tramoBase,
        id: 1001,
        tramo_numero: 1,
        estado: "completado",
        dia_captura: HOY,
        ruta: "Ruta uno",
        origen: "Patio León",
        lugar_carga: "",
        destino: "Celaya",
        instrucciones: "",
        salida_patio: `${HOY}T06:00:00-06:00`,
        cita_carga: `${HOY}T07:00:00-06:00`,
        salida_carga: `${HOY}T08:00:00-06:00`,
        descarga_programada: `${HOY}T12:00:00-06:00`,
        requiere_regreso_origen: false,
        regreso_origen_programado: null,
      },
      {
        ...tramoBase,
        id: 1002,
        tramo_numero: 2,
        estado: "pendiente",
        dia_captura: HOY,
        ruta: "Ruta dos",
        origen: "Celaya",
        lugar_carga: "",
        destino: "Querétaro",
        instrucciones: "",
        salida_patio: `${HOY}T13:00:00-06:00`,
        cita_carga: `${HOY}T14:00:00-06:00`,
        salida_carga: `${HOY}T15:00:00-06:00`,
        descarga_programada: `${HOY}T19:00:00-06:00`,
        requiere_regreso_origen: false,
        regreso_origen_programado: null,
      },
    ],
  };
}

describe("R51–R53: estructura del formulario de creación", () => {
  it("R51/R52/R53: muestra datos generales, tramo con horarios, agregar tramo y resumen", async () => {
    const { api } = apiFalsa();
    montar(api);
    await screen.findByRole("option", { name: "101 · ABC-1" });
    expect(screen.getByText("Horarios en hora de Ciudad de México")).toBeTruthy();
    expect(screen.getByRole("heading", { name: "Tramo 1" })).toBeTruthy();
    expect(screen.getByText("Horarios programados")).toBeTruthy();
    expect(screen.getByLabelText("Instrucciones para el operador").tagName).toBe("TEXTAREA");
    expect(screen.getByRole("button", { name: "Agregar tramo" })).toBeTruthy();
    expect(screen.queryByRole("button", { name: "Quitar tramo 1" })).toBeNull();
    expect(screen.getByRole("heading", { name: "Resumen del viaje" })).toBeTruthy();
    expect(screen.getByText("Validaciones")).toBeTruthy();
  });

  it("R52: al elegir la unidad se toma su operador asignado", async () => {
    const { api } = apiFalsa();
    montar(api);
    await screen.findByRole("option", { name: "101 · ABC-1" });
    cambiar("Unidad", "11");
    await waitFor(() =>
      expect((screen.getByLabelText(/Operador/) as HTMLSelectElement).value).toBe("5"),
    );
  });

  it("R53: Agregar tramo suma una tarjeta y Quitar tramo la quita, sin enviar nada", async () => {
    const { api, llamadas } = apiFalsa();
    montar(api);
    const usuario = userEvent.setup();
    await screen.findByRole("option", { name: "101 · ABC-1" });
    await usuario.click(screen.getByRole("button", { name: "Agregar tramo" }));
    expect(screen.getByRole("heading", { name: "Tramo 2" })).toBeTruthy();
    await usuario.click(screen.getByRole("button", { name: "Quitar tramo 2" }));
    expect(screen.queryByRole("heading", { name: "Tramo 2" })).toBeNull();
    expect(llamadas.some((llamada) => llamada.init?.method === "POST")).toBe(false);
  });
});

describe("R55: validación en vivo y R57: envío", () => {
  it("R55: la cita igual a la salida muestra el error con la hora anterior al salir del campo", async () => {
    const { api } = apiFalsa();
    montar(api);
    await screen.findByRole("option", { name: "101 · ABC-1" });
    cambiarUltimo("Salida de patio (fecha)", HOY);
    cambiar("Salida de patio (hora)", "08:40");
    cambiar("Cita de carga (fecha)", HOY);
    cambiar("Salida de carga (fecha)", HOY);
    cambiar("Salida de carga (hora)", "10:00");
    cambiar("Descarga (fecha)", HOY);
    cambiar("Descarga (hora)", "18:00");
    const usuario = userEvent.setup();
    await usuario.click(screen.getByLabelText(/Cita de carga \(hora\)/));
    cambiar("Cita de carga (hora)", "08:40");
    await usuario.tab();
    expect((screen.getByLabelText(/Cita de carga \(hora\)/) as HTMLInputElement).value).toBe(
      "08:40",
    );
    expect(
      await screen.findByText(
        "La cita de carga tiene que ser después de la salida de patio (08:40).",
      ),
    ).toBeTruthy();
  });

  it("R57: con errores no envía, avisa cuántos hay y no llama a la API de viajes", async () => {
    const { api, llamadas } = apiFalsa();
    const { alTerminar } = montar(api);
    const usuario = userEvent.setup();
    await screen.findByRole("option", { name: "101 · ABC-1" });
    await usuario.click(screen.getByRole("button", { name: "Enviar a monitoreo" }));
    expect(
      (await screen.findAllByText(/Revisa el formulario: hay \d+ errores?\./)).length,
    ).toBeGreaterThanOrEqual(1);
    expect(llamadas.some((llamada) => llamada.init?.method === "POST")).toBe(false);
    expect(alTerminar).not.toHaveBeenCalled();
  });

  it("R57: un formulario válido manda POST /viajes con RFC 3339 de CDMX y termina", async () => {
    const { api, llamadas } = apiFalsa();
    const { alTerminar } = montar(api);
    await llenarValido();
    const usuario = userEvent.setup();
    await usuario.click(screen.getByRole("button", { name: "Enviar a monitoreo" }));
    await waitFor(() => expect(alTerminar).toHaveBeenCalled());
    const envio = llamadas.find((llamada) => llamada.init?.method === "POST")!;
    expect(envio.ruta).toBe("/api/v2/viajes");
    const cuerpo = JSON.parse(String(envio.init?.body)) as Record<string, unknown>;
    const tramos = cuerpo.tramos as Array<Record<string, unknown>>;
    expect(cuerpo).toMatchObject({ folio: "TN-1", unidad_id: 11, operador_id: 5 });
    expect(tramos[0]).toMatchObject({
      salida_patio: "2026-12-16T08:40:00-06:00",
      descarga_programada: "2026-12-16T18:00:00-06:00",
    });
    expect(alTerminar).toHaveBeenCalledWith({
      viajeId: 301,
      folio: "TN-1",
      accion: "creado",
    });
  });

  it("R57/R58: al reintentar tras un error de red se reusa la Idempotency-Key; al corregir un dato cambia", async () => {
    let intentos = 0;
    const { api, llamadas } = apiFalsa((llamada) => {
      if (llamada.init?.method === "POST" && ++intentos === 1)
        throw new ErrorDeApi(0, "sin_conexion", "No hubo respuesta de la API.");
      return undefined;
    });
    montar(api);
    await llenarValido();
    const usuario = userEvent.setup();
    await usuario.click(screen.getByRole("button", { name: "Enviar a monitoreo" }));
    const reintentar = await screen.findByRole("button", { name: "Reintentar" });
    await usuario.click(reintentar);
    await waitFor(() =>
      expect(llamadas.filter((llamada) => llamada.init?.method === "POST")).toHaveLength(2),
    );
    const claves = llamadas
      .filter((llamada) => llamada.init?.method === "POST")
      .map(
        (llamada) => ((llamada.init?.headers ?? {}) as Record<string, string>)["Idempotency-Key"],
      );
    expect(claves[0]).toBeTruthy();
    expect(claves[1]).toBe(claves[0]);
    cambiar(/Folio/, "TN-2");
    await usuario.click(screen.getByRole("button", { name: "Enviar a monitoreo" }));
    await waitFor(() =>
      expect(llamadas.filter((llamada) => llamada.init?.method === "POST")).toHaveLength(3),
    );
    const tercera = llamadas.filter((llamada) => llamada.init?.method === "POST")[2]!;
    expect(((tercera.init?.headers ?? {}) as Record<string, string>)["Idempotency-Key"]).not.toBe(
      claves[0],
    );
  });

  it("R58: el 409 de empalme se muestra en la Unidad y en Validaciones, conservando lo capturado", async () => {
    const { api } = apiFalsa((llamada) => {
      if (llamada.init?.method === "POST")
        throw new ErrorDeApi(
          409,
          "empalme",
          "La unidad 101 ya tiene el viaje TN-48340 en ese horario.",
        );
      return undefined;
    });
    montar(api);
    await llenarValido();
    const usuario = userEvent.setup();
    await usuario.click(screen.getByRole("button", { name: "Enviar a monitoreo" }));
    expect(
      (await screen.findAllByText("La unidad 101 ya tiene el viaje TN-48340 en ese horario."))
        .length,
    ).toBeGreaterThanOrEqual(2);
    expect((screen.getByLabelText(/Folio/) as HTMLInputElement).value).toBe("TN-1");
  });
});

describe("R56: resumen y disponibilidad en vivo", () => {
  it("R56: con un empalme en vivo la validación lo nombra con folio y horario", async () => {
    const { api } = apiFalsa((llamada) => {
      if (llamada.ruta.startsWith("/api/v2/empalmes"))
        return {
          empalmes: [
            {
              viaje_id: 999,
              folio: "TN-48340",
              estado: "planificado",
              unidad_id: 11,
              economico: "101",
              operador_id: 5,
              operador: "Juan Pérez",
              ocupacion_inicio: "2026-12-17T08:00:00-06:00",
              ocupacion_fin: "2026-12-17T18:00:00-06:00",
              motivo: "unidad",
              estimada: false,
            },
          ],
        };
      return undefined;
    });
    montar(api);
    await llenarValido();
    expect(
      await screen.findByText(
        /La unidad 101 ya tiene el viaje TN-48340 de 08:00 a 18:00/,
        undefined,
        { timeout: 4000 },
      ),
    ).toBeTruthy();
  });
});

describe("R54: ruta frecuente", () => {
  it("R54: al escribir busca rutas, al elegir llena el tramo y se puede ocultar una ruta", async () => {
    const { api } = apiFalsa();
    montar(api);
    await screen.findByRole("option", { name: "101 · ABC-1" });
    fireEvent.change(screen.getByLabelText("Ruta frecuente"), { target: { value: "León" } });
    const elegida = await screen.findByRole(
      "button",
      { name: /Usada 3 veces/ },
      {
        timeout: 4000,
      },
    );
    expect(screen.getByText(/Usada 3 veces/)).toBeTruthy();
    fireEvent.click(elegida);
    await waitFor(() =>
      expect((screen.getByLabelText(/Origen/) as HTMLInputElement).value).toBe("Patio León"),
    );
  });
});

describe("R42/R59: escritura apagada", () => {
  it("R59: sin escritura nativa el botón queda deshabilitado con el texto de solo lectura y el formulario se ve", async () => {
    const { api } = apiFalsa();
    montar(api, { escrituraHabilitada: false });
    await screen.findByRole("option", { name: "101 · ABC-1" });
    expect(screen.getByRole("button", { name: "Enviar a monitoreo" })).toHaveProperty(
      "disabled",
      true,
    );
    expect(
      screen.getAllByText(
        "No se pueden guardar cambios: la aplicación está en modo de solo lectura.",
      ).length,
    ).toBeGreaterThanOrEqual(1);
    expect(screen.getByLabelText(/Folio/)).toBeTruthy();
  });
});

describe("R61: duplicar viaje", () => {
  it("R61: avisa la copia con folio vacío y al mover la fecha de inicio se mueven todos los horarios", async () => {
    const { api } = apiFalsa();
    const viaje = viajePrecargado();
    montar(api, { modo: "duplicar", viajePrecargado: viaje });
    expect(
      await screen.findByText(
        "Copia del viaje TN-48340. Escribe el folio nuevo y revisa la fecha.",
      ),
    ).toBeTruthy();
    expect((screen.getByLabelText(/Folio/) as HTMLInputElement).value).toBe("");
    cambiar("Fecha de inicio", "2026-12-18");
    await waitFor(() =>
      expect(
        (screen.getAllByLabelText(/Salida de patio \(fecha\)/)[0] as HTMLInputElement).value,
      ).toBe("2026-12-18"),
    );
    // El segundo tramo también se mueve dos días, incluso el que cruza a otro día.
    const salidas = screen.getAllByLabelText(/Salida de patio \(fecha\)/) as HTMLInputElement[];
    expect(salidas[1]?.value).toBe("2026-12-18");
  });
});

describe("R62: agregar tramo y corregir programación", () => {
  it("R62: al agregar, lo existente se ve sin editar y se manda solo el tramo nuevo con If-Match", async () => {
    const { api, llamadas } = apiFalsa((llamada) => {
      if (llamada.init?.method === "POST") return { viaje: { id: 201, folio: "TN-48340" } };
      return undefined;
    });
    const { alTerminar } = montar(api, {
      modo: "agregar-tramo",
      viajePrecargado: viajePrecargado(),
    });
    expect(screen.getByRole("heading", { name: "Tramo 3" })).toBeTruthy();
    const origenes = screen.getAllByLabelText(/Origen/) as HTMLInputElement[];
    expect(origenes[0]?.disabled).toBe(true);
    expect(origenes.at(-1)?.disabled).toBe(false);
    cambiarUltimo("Origen", "Querétaro");
    cambiarUltimo("Destino", "Patio Querétaro");
    cambiarUltimo("Salida de patio (fecha)", HOY);
    cambiarUltimo("Salida de patio (hora)", "20:00");
    cambiarUltimo("Cita de carga (hora)", "21:00");
    cambiarUltimo("Salida de carga (hora)", "22:00");
    cambiarUltimo("Descarga (hora)", "23:00");
    const usuario = userEvent.setup();
    await usuario.click(screen.getByRole("button", { name: "Enviar a monitoreo" }));
    await waitFor(() => expect(alTerminar).toHaveBeenCalled());
    const envio = llamadas.find((llamada) => llamada.init?.method === "POST")!;
    expect(envio.ruta).toBe("/api/v2/viajes/201/tramos");
    expect(((envio.init?.headers ?? {}) as Record<string, string>)["If-Match"]).toBe('"v7"');
    const cuerpo = JSON.parse(String(envio.init?.body)) as Record<string, unknown>;
    expect(cuerpo).toMatchObject({ origen: "Querétaro", destino: "Patio Querétaro" });
    expect(cuerpo).not.toHaveProperty("folio");
  });

  it("R53: al corregir, las tarjetas y el resumen usan el número real del tramo, no la posición", async () => {
    const { api } = apiFalsa();
    const viaje = viajePrecargado();
    const previos = viaje.tramos ?? [];
    const segundo = previos[1]!;
    viaje.tramos = [
      previos[0]!,
      { ...segundo, id: 1003, tramo_numero: 3 },
      { ...segundo, id: 1004, tramo_numero: 4, ruta: "Celaya → Toluca" },
    ];
    montar(api, { modo: "corregir", viajePrecargado: viaje });
    expect(await screen.findByRole("heading", { name: "Tramo 1" })).toBeTruthy();
    expect(screen.getByRole("heading", { name: "Tramo 3" })).toBeTruthy();
    expect(screen.getByRole("heading", { name: "Tramo 4" })).toBeTruthy();
    expect(screen.queryByRole("heading", { name: "Tramo 2" })).toBeNull();
    expect(screen.getByText(/^Tramo 3:/)).toBeTruthy();
    expect(screen.getByText(/^Tramo 4:/)).toBeTruthy();
    expect(screen.queryByText(/^Tramo 2:/)).toBeNull();
  });

  it("R62: al corregir, el tramo terminado se ve sin editar con su causa y se manda solo lo que cambió", async () => {
    const { api, llamadas } = apiFalsa((llamada) => {
      if (llamada.init?.method === "PATCH") return { viaje: { id: 201, folio: "TN-48340" } };
      return undefined;
    });
    const { alTerminar } = montar(api, {
      modo: "corregir",
      viajePrecargado: viajePrecargado(),
    });
    expect(await screen.findByText("Terminado o cancelado")).toBeTruthy();
    const origenes = screen.getAllByLabelText(/Origen/) as HTMLInputElement[];
    expect(origenes[0]?.disabled).toBe(true);
    expect(origenes[1]?.disabled).toBe(false);
    // El primer tramo tiene la misma etiqueta de hora; se edita el segundo.
    const citas = screen.getAllByLabelText(/Cita de carga \(hora\)/) as HTMLInputElement[];
    fireEvent.change(citas[1]!, { target: { value: "14:30" } });
    const usuario = userEvent.setup();
    await usuario.click(screen.getByRole("button", { name: "Guardar correcciones" }));
    await waitFor(() => expect(alTerminar).toHaveBeenCalled());
    const envio = llamadas.find((llamada) => llamada.init?.method === "PATCH")!;
    expect(envio.ruta).toBe("/api/v2/viajes/201");
    const cuerpo = JSON.parse(String(envio.init?.body)) as Record<string, unknown>;
    expect(cuerpo).toEqual({
      tramos: [{ id: 1002, cita_carga: "2026-12-16T14:30:00-06:00" }],
    });
  });

  it("N1/R62: un tramo terminado sin un horario no revienta el guardado ni se disfraza de falla de conexión", async () => {
    const { api, llamadas } = apiFalsa((llamada) => {
      if (llamada.init?.method === "PATCH") return { viaje: { id: 201, folio: "TN-48340" } };
      return undefined;
    });
    const viaje = viajePrecargado();
    viaje.tramos = (viaje.tramos ?? []).map((tramo, indice) =>
      indice === 0 ? { ...tramo, cita_carga: null } : tramo,
    );
    const { alTerminar } = montar(api, { modo: "corregir", viajePrecargado: viaje });
    expect(await screen.findByText("Terminado o cancelado")).toBeTruthy();
    const citas = screen.getAllByLabelText(/Cita de carga \(hora\)/) as HTMLInputElement[];
    fireEvent.change(citas[1]!, { target: { value: "14:30" } });
    const usuario = userEvent.setup();
    await usuario.click(screen.getByRole("button", { name: "Guardar correcciones" }));
    await waitFor(() => expect(alTerminar).toHaveBeenCalled());
    expect(llamadas.some((llamada) => llamada.init?.method === "PATCH")).toBe(true);
    expect(screen.queryByText(/Revisa tu conexión/)).toBeNull();
  });

  it("N1/R55: borrar un horario en un tramo editable es error junto a su campo, sin PATCH", async () => {
    const { api, llamadas } = apiFalsa();
    montar(api, { modo: "corregir", viajePrecargado: viajePrecargado() });
    expect(await screen.findByText("Terminado o cancelado")).toBeTruthy();
    const citas = screen.getAllByLabelText(/Cita de carga \(hora\)/) as HTMLInputElement[];
    fireEvent.change(citas[1]!, { target: { value: "" } });
    const usuario = userEvent.setup();
    await usuario.click(screen.getByRole("button", { name: "Guardar correcciones" }));
    expect(await screen.findByText(/Escribe la fecha y hora de la cita de carga/)).toBeTruthy();
    expect(llamadas.some((llamada) => llamada.init?.method === "PATCH")).toBe(false);
    expect(screen.queryByText(/Revisa tu conexión/)).toBeNull();
  });

  it("N1/R58: un error de la propia web no se presenta como falla de conexión con «Reintentar»", async () => {
    const { api } = apiFalsa((llamada) => {
      if (llamada.init?.method === "PATCH") throw new Error("Falta un horario completo.");
      return undefined;
    });
    montar(api, { modo: "corregir", viajePrecargado: viajePrecargado() });
    expect(await screen.findByText("Terminado o cancelado")).toBeTruthy();
    const citas = screen.getAllByLabelText(/Cita de carga \(hora\)/) as HTMLInputElement[];
    fireEvent.change(citas[1]!, { target: { value: "14:30" } });
    const usuario = userEvent.setup();
    await usuario.click(screen.getByRole("button", { name: "Guardar correcciones" }));
    expect(await screen.findByText(/No se pudo preparar el envío/)).toBeTruthy();
    expect(screen.queryByText(/Revisa tu conexión/)).toBeNull();
    expect(screen.queryByRole("button", { name: "Reintentar" })).toBeNull();
  });
});

describe("REV 1/3/5: nada sale mientras haya un error visible", () => {
  it("REV-C/1: en agregar-tramo, la cadena R14 contra el tramo anterior detiene el envío", async () => {
    const { api, llamadas } = apiFalsa();
    montar(api, { modo: "agregar-tramo", viajePrecargado: viajePrecargado() });
    cambiarUltimo("Origen", "Querétaro");
    cambiarUltimo("Destino", "Patio Querétaro");
    cambiarUltimo("Salida de patio (fecha)", HOY);
    cambiarUltimo("Salida de patio (hora)", "18:00");
    cambiarUltimo("Cita de carga (hora)", "19:30");
    cambiarUltimo("Salida de carga (hora)", "20:30");
    cambiarUltimo("Descarga (hora)", "22:00");
    const usuario = userEvent.setup();
    await usuario.click(screen.getByRole("button", { name: "Enviar a monitoreo" }));
    const alertas = await screen.findAllByRole("alert");
    expect(alertas.map((alerta) => alerta.textContent ?? "")).toContainEqual(
      expect.stringContaining("Revisa el formulario: hay"),
    );
    expect(llamadas.some((llamada) => llamada.init?.method === "POST")).toBe(false);
  });

  it("REV-D/1: en corregir, un folio vacío detiene el envío sin mandar el PATCH", async () => {
    const { api, llamadas } = apiFalsa();
    const viaje = viajePrecargado();
    viaje.tramos = (viaje.tramos ?? []).map((tramo) => ({ ...tramo, estado: "pendiente" }));
    montar(api, { modo: "corregir", viajePrecargado: viaje });
    fireEvent.change(screen.getByLabelText(/Folio/), { target: { value: "" } });
    const usuario = userEvent.setup();
    await usuario.click(screen.getByRole("button", { name: "Guardar correcciones" }));
    const alertas = await screen.findAllByRole("alert");
    expect(alertas.map((alerta) => alerta.textContent ?? "")).toContainEqual(
      expect.stringContaining("Revisa el formulario"),
    );
    expect(llamadas.some((llamada) => llamada.init?.method === "PATCH")).toBe(false);
  });

  it("REV-E/3: «Reintentar» tampoco envía si al corregir el dato el formulario quedó inválido", async () => {
    let intentos = 0;
    const { api, llamadas } = apiFalsa((llamada) => {
      if (llamada.init?.method === "POST" && ++intentos === 1)
        throw new ErrorDeApi(0, "sin_conexion", "No hubo respuesta de la API.");
      return undefined;
    });
    montar(api);
    await llenarValido();
    const usuario = userEvent.setup();
    await usuario.click(screen.getByRole("button", { name: "Enviar a monitoreo" }));
    const reintentar = await screen.findByRole("button", { name: "Reintentar" });
    fireEvent.change(screen.getByLabelText(/Folio/), { target: { value: "" } });
    await usuario.click(reintentar);
    const alertas = await screen.findAllByRole("alert");
    expect(alertas.map((alerta) => alerta.textContent ?? "")).toContainEqual(
      expect.stringContaining("Revisa el formulario: hay"),
    );
    expect(llamadas.filter((llamada) => llamada.init?.method === "POST")).toHaveLength(1);
  });

  it("REV-K/5: corregir la ruta de un tramo con la descarga de ayer (sin cambiarla) guarda sin romperse", async () => {
    const { api, llamadas } = apiFalsa((llamada) => {
      if (llamada.init?.method === "PATCH") return { viaje: { id: 201, folio: "TN-48340" } };
      return undefined;
    });
    const viaje = viajePrecargado();
    viaje.tramos = [
      {
        ...(viaje.tramos ?? [])[0]!,
        estado: "pendiente",
        salida_patio: "2026-12-15T06:00:00-06:00",
        cita_carga: "2026-12-15T07:00:00-06:00",
        salida_carga: "2026-12-15T08:00:00-06:00",
        descarga_programada: "2026-12-15T12:00:00-06:00",
      },
    ];
    const { alTerminar } = montar(api, { modo: "corregir", viajePrecargado: viaje });
    expect(await screen.findByRole("heading", { name: "Tramo 1" })).toBeTruthy();
    fireEvent.change(screen.getByLabelText("Ruta"), { target: { value: "Ruta corregida" } });
    const usuario = userEvent.setup();
    await usuario.click(screen.getByRole("button", { name: "Guardar correcciones" }));
    await waitFor(() => expect(alTerminar).toHaveBeenCalled());
    const envio = llamadas.find((llamada) => llamada.init?.method === "PATCH")!;
    expect(JSON.parse(String(envio.init?.body))).toEqual({
      tramos: [{ id: 1001, ruta: "Ruta corregida" }],
    });
  });
});

describe("REV-G/7, REV-I/9, REV-J/10, REV-F/12: disponibilidad, solo lectura e If-Match", () => {
  it("REV-G/7: al cambiar un horario, la disponibilidad vuelve a «Comprobando…» de inmediato", async () => {
    const { api } = apiFalsa();
    montar(api);
    await llenarValido();
    expect(
      await screen.findByText("Unidad y operador disponibles", undefined, {
        timeout: 4000,
      }),
    ).toBeTruthy();
    cambiar("Descarga (hora)", "19:00");
    expect(screen.queryByText("Unidad y operador disponibles")).toBeNull();
    expect(screen.getByText("Comprobando disponibilidad…")).toBeTruthy();
  });

  it("REV-J/10: sin unidad ni horarios completos, Validaciones dice qué falta y no afirma disponibilidad", async () => {
    const { api } = apiFalsa();
    montar(api);
    await screen.findByRole("option", { name: "101 · ABC-1" });
    expect(screen.queryByText("Unidad y operador disponibles")).toBeNull();
    expect(await screen.findByText(/Falta .*para comprobar la disponibilidad\./)).toBeTruthy();
  });

  it("REV-I/9: en solo lectura, «Ocultar la ruta» queda deshabilitado con el texto de R59", async () => {
    const { api, llamadas } = apiFalsa();
    montar(api, { escrituraHabilitada: false });
    fireEvent.change(screen.getByLabelText("Ruta frecuente"), { target: { value: "León" } });
    const ocultar = await screen.findByRole(
      "button",
      { name: "Ocultar la ruta León → Querétaro" },
      { timeout: 4000 },
    );
    expect(ocultar).toHaveProperty("disabled", true);
    expect(
      screen.getAllByText(
        "No se pueden guardar cambios: la aplicación está en modo de solo lectura.",
      ).length,
    ).toBeGreaterThanOrEqual(1);
    expect(llamadas.some((llamada) => llamada.ruta.includes("ocultar"))).toBe(false);
  });

  it("REV-F/12: una versión que ya viene entrecomillada se manda tal cual en If-Match", async () => {
    const { api, llamadas } = apiFalsa((llamada) => {
      if (llamada.init?.method === "PATCH") return { viaje: { id: 201, folio: "TN-48340" } };
      return undefined;
    });
    const viaje = { ...viajePrecargado(), version: '"v7"' };
    const { alTerminar } = montar(api, { modo: "corregir", viajePrecargado: viaje });
    const citas = screen.getAllByLabelText(/Cita de carga \(hora\)/) as HTMLInputElement[];
    fireEvent.change(citas[1]!, { target: { value: "14:30" } });
    const usuario = userEvent.setup();
    await usuario.click(screen.getByRole("button", { name: "Guardar correcciones" }));
    await waitFor(() => expect(alTerminar).toHaveBeenCalled());
    const envio = llamadas.find((llamada) => llamada.init?.method === "PATCH")!;
    expect(((envio.init?.headers ?? {}) as Record<string, string>)["If-Match"]).toBe('"v7"');
  });
});

describe("Contrato real: 400 por campo y 409 de las tres escrituras", () => {
  it("400 PATCH por regla de horarios: el número es el tramo del viaje (tramo_numero)", async () => {
    const { api, llamadas } = apiFalsa((llamada) => {
      if (llamada.init?.method === "PATCH")
        throw new ErrorDeApi(
          400,
          "datos_invalidos",
          "Revisa «tramos[5].salida_patio»: Este tramo tiene que salir después de la descarga del tramo 2 (08:00).",
        );
      return undefined;
    });
    const viaje = viajePrecargado();
    viaje.tramos = (viaje.tramos ?? []).map((tramo, i) => ({
      ...tramo,
      tramo_numero: i === 0 ? 2 : 5,
      estado: "pendiente" as const,
      dia_captura: HOY,
      salida_patio: i === 0 ? `${HOY}T05:00:00-06:00` : `${HOY}T09:00:00-06:00`,
      cita_carga: i === 0 ? `${HOY}T06:00:00-06:00` : `${HOY}T10:00:00-06:00`,
      salida_carga: i === 0 ? `${HOY}T07:00:00-06:00` : `${HOY}T11:00:00-06:00`,
      descarga_programada: i === 0 ? `${HOY}T08:00:00-06:00` : `${HOY}T12:00:00-06:00`,
    }));
    montar(api, { modo: "corregir", viajePrecargado: viaje });
    const salidas = screen.getAllByLabelText(/Salida de patio \(hora\)/) as HTMLInputElement[];
    fireEvent.change(salidas[1]!, { target: { value: "09:30" } });
    const usuario = userEvent.setup();
    await usuario.click(screen.getByRole("button", { name: "Guardar correcciones" }));
    await waitFor(() =>
      expect(llamadas.some((llamada) => llamada.init?.method === "PATCH")).toBe(true),
    );
    await waitFor(() =>
      expect(
        (screen.getAllByLabelText(/Salida de patio \(hora\)/)[1] as HTMLInputElement).getAttribute(
          "aria-invalid",
        ),
      ).toBe("true"),
    );
  });

  it("400 PATCH por formato: el número es el tramo del viaje, también en formato", async () => {
    const { api, llamadas } = apiFalsa((llamada) => {
      if (llamada.init?.method === "PATCH")
        throw new ErrorDeApi(
          400,
          "datos_invalidos",
          "Revisa «tramos[2].origen»: tiene un formato incorrecto.",
        );
      return undefined;
    });
    montar(api, { modo: "corregir", viajePrecargado: viajePrecargado() });
    const origenes = screen.getAllByLabelText(/Origen/) as HTMLInputElement[];
    fireEvent.change(origenes[1]!, { target: { value: "Celaya\u0001" } });
    const usuario = userEvent.setup();
    await usuario.click(screen.getByRole("button", { name: "Guardar correcciones" }));
    await waitFor(() =>
      expect(llamadas.some((llamada) => llamada.init?.method === "PATCH")).toBe(true),
    );
    // El tramo 2 del viaje es el segundo del formulario, no el primero.
    await waitFor(() =>
      expect(
        (screen.getAllByLabelText(/Origen/)[1] as HTMLInputElement).getAttribute("aria-invalid"),
      ).toBe("true"),
    );
    expect(
      (screen.getAllByLabelText(/Origen/)[0] as HTMLInputElement).getAttribute("aria-invalid"),
    ).toBeNull();
  });

  it("400 al agregar un tramo: el campo viene sin prefijo y cae en el tramo nuevo", async () => {
    const { api, llamadas } = apiFalsa((llamada) => {
      if (llamada.init?.method === "POST")
        throw new ErrorDeApi(
          400,
          "datos_invalidos",
          "Revisa «cita_carga»: debe ser posterior a la salida de patio del tramo.",
        );
      return undefined;
    });
    montar(api, { modo: "agregar-tramo", viajePrecargado: viajePrecargado() });
    cambiarUltimo("Origen", "Querétaro");
    cambiarUltimo("Destino", "Patio Querétaro");
    cambiarUltimo("Salida de patio (fecha)", HOY);
    cambiarUltimo("Salida de patio (hora)", "20:00");
    cambiarUltimo("Cita de carga (hora)", "21:00");
    cambiarUltimo("Salida de carga (hora)", "22:00");
    cambiarUltimo("Descarga (hora)", "23:00");
    const usuario = userEvent.setup();
    await usuario.click(screen.getByRole("button", { name: "Enviar a monitoreo" }));
    await waitFor(() =>
      expect(llamadas.some((llamada) => llamada.init?.method === "POST")).toBe(true),
    );
    const citas = screen.getAllByLabelText(/Cita de carga \(hora\)/) as HTMLInputElement[];
    await waitFor(() => expect(citas.at(-1)?.getAttribute("aria-invalid")).toBe("true"));
  });

  it.each([
    [
      "conflicto",
      "Alguien cambió estos datos mientras los editabas. Vuelve a cargarlos y revisa tus cambios.",
    ],
    ["estado_no_permite", "Este tramo ya terminó o se canceló: no se puede corregir."],
    ["sin_despacho", "Este tramo no tiene un despacho que se pueda corregir. Avísale a monitoreo."],
    [
      "fuera_de_ventana",
      "Este tramo se capturó otro día. Pide una solicitud de edición del tramo.",
    ],
  ] as const)(
    "409 PATCH %s: aviso con su mensaje y «Volver a cargar», sin terminar y conservando la captura",
    async (codigo, mensajeApi) => {
      const { api, llamadas } = apiFalsa((llamada) => {
        if (llamada.init?.method === "PATCH") throw new ErrorDeApi(409, codigo, mensajeApi);
        return undefined;
      });
      const { alTerminar } = montar(api, {
        modo: "corregir",
        viajePrecargado: viajePrecargado(),
      });
      const citas = screen.getAllByLabelText(/Cita de carga \(hora\)/) as HTMLInputElement[];
      fireEvent.change(citas[1]!, { target: { value: "14:30" } });
      const usuario = userEvent.setup();
      await usuario.click(screen.getByRole("button", { name: "Guardar correcciones" }));
      expect(await screen.findByText(mensajeApi)).toBeTruthy();
      expect(screen.getByRole("button", { name: "Volver a cargar" })).toBeTruthy();
      expect(alTerminar).not.toHaveBeenCalled();
      expect(llamadas.some((llamada) => llamada.init?.method === "PATCH")).toBe(true);
      expect(
        (screen.getAllByLabelText(/Cita de carga \(hora\)/)[1] as HTMLInputElement).value,
      ).toBe("14:30");
    },
  );

  it("409 al agregar: estado_no_permite muestra aviso con «Volver a cargar» y no termina", async () => {
    const { api } = apiFalsa((llamada) => {
      if (llamada.init?.method === "POST")
        throw new ErrorDeApi(
          409,
          "estado_no_permite",
          "Este viaje ya terminó o se canceló: no se le pueden agregar tramos.",
        );
      return undefined;
    });
    const { alTerminar } = montar(api, {
      modo: "agregar-tramo",
      viajePrecargado: viajePrecargado(),
    });
    cambiarUltimo("Origen", "Querétaro");
    cambiarUltimo("Destino", "Patio Querétaro");
    cambiarUltimo("Salida de patio (fecha)", HOY);
    cambiarUltimo("Salida de patio (hora)", "20:00");
    cambiarUltimo("Cita de carga (hora)", "21:00");
    cambiarUltimo("Salida de carga (hora)", "22:00");
    cambiarUltimo("Descarga (hora)", "23:00");
    const usuario = userEvent.setup();
    await usuario.click(screen.getByRole("button", { name: "Enviar a monitoreo" }));
    expect(
      await screen.findByText(
        "Este viaje ya terminó o se canceló: no se le pueden agregar tramos.",
      ),
    ).toBeTruthy();
    expect(screen.getByRole("button", { name: "Volver a cargar" })).toBeTruthy();
    expect(alTerminar).not.toHaveBeenCalled();
  });

  it("409 al crear: folio_repetido cae en el campo Folio", async () => {
    const { api } = apiFalsa((llamada) => {
      if (llamada.init?.method === "POST")
        throw new ErrorDeApi(
          409,
          "folio_repetido",
          "Ya hay un viaje con el folio TN-1. Usa otro folio.",
        );
      return undefined;
    });
    montar(api);
    await llenarValido();
    const usuario = userEvent.setup();
    await usuario.click(screen.getByRole("button", { name: "Enviar a monitoreo" }));
    expect(
      (await screen.findAllByText("Ya hay un viaje con el folio TN-1. Usa otro folio.")).length,
    ).toBeGreaterThanOrEqual(1);
    expect((screen.getByLabelText(/Folio/) as HTMLInputElement).getAttribute("aria-invalid")).toBe(
      "true",
    );
  });
});

describe("Tramo por número: el 400 cae en su tramo, no en su posición", () => {
  function viajeConNumeros(numeros: number[]): ViajeDetalle {
    const viaje = viajePrecargado();
    viaje.tramos = numeros.map((numero, i) => ({
      ...(viaje.tramos ?? [])[0]!,
      id: 1000 + numero,
      tramo_numero: numero,
      estado: "pendiente" as const,
      dia_captura: HOY,
      salida_patio: `${HOY}T${String(5 + i * 4).padStart(2, "0")}:00:00-06:00`,
      cita_carga: `${HOY}T${String(6 + i * 4).padStart(2, "0")}:00:00-06:00`,
      salida_carga: `${HOY}T${String(7 + i * 4).padStart(2, "0")}:00:00-06:00`,
      descarga_programada: `${HOY}T${String(8 + i * 4).padStart(2, "0")}:00:00-06:00`,
    }));
    return viaje;
  }

  const origenes = () => screen.getAllByLabelText(/Origen/) as HTMLInputElement[];

  it("corregir solo el tramo 3 de 3: el error de formato cae en su origen, asociado y con el foco ahí", async () => {
    const mensaje = "Revisa «tramos[3].origen»: tiene un formato incorrecto.";
    const { api } = apiFalsa((llamada) => {
      if (llamada.init?.method === "PATCH") throw new ErrorDeApi(400, "datos_invalidos", mensaje);
      return undefined;
    });
    montar(api, { modo: "corregir", viajePrecargado: viajeConNumeros([1, 2, 3]) });
    fireEvent.change(origenes()[2]!, { target: { value: "Celaya\u0001" } });
    const usuario = userEvent.setup();
    await usuario.click(screen.getByRole("button", { name: "Guardar correcciones" }));

    await waitFor(() => {
      expect(origenes()[2]?.getAttribute("aria-invalid")).toBe("true");
    });
    expect(origenes()[0]?.getAttribute("aria-invalid")).toBeNull();
    expect(origenes()[1]?.getAttribute("aria-invalid")).toBeNull();
    // Mensaje asociado al campo y foco en él.
    const descritoPor = (origenes()[2]?.getAttribute("aria-describedby") ?? "").split(/\s+/);
    expect(
      descritoPor.some((id) => id && document.getElementById(id)?.textContent?.includes(mensaje)),
    ).toBe(true);
    await waitFor(() => {
      expect(document.activeElement).toBe(origenes()[2]);
    });
  });

  it("dos tramos con error a la vez: cada mensaje cae en su tramo por número", async () => {
    let intentos = 0;
    const { api } = apiFalsa((llamada) => {
      if (llamada.init?.method === "PATCH") {
        intentos += 1;
        throw new ErrorDeApi(
          400,
          "datos_invalidos",
          intentos === 1
            ? "Revisa «tramos[3].origen»: tiene un formato incorrecto (tramo 3)."
            : "Revisa «tramos[4].origen»: tiene un formato incorrecto (tramo 4).",
        );
      }
      return undefined;
    });
    montar(api, { modo: "corregir", viajePrecargado: viajeConNumeros([1, 3, 4]) });
    const usuario = userEvent.setup();

    fireEvent.change(origenes()[1]!, { target: { value: "Celaya\u0001" } });
    await usuario.click(screen.getByRole("button", { name: "Guardar correcciones" }));
    await waitFor(() => {
      expect(origenes()[1]?.getAttribute("aria-invalid")).toBe("true");
    });

    fireEvent.change(origenes()[2]!, { target: { value: "Querétaro\u0002" } });
    await usuario.click(screen.getByRole("button", { name: "Guardar correcciones" }));
    await waitFor(() => {
      expect(origenes()[2]?.getAttribute("aria-invalid")).toBe("true");
    });
    // El primero sigue visible a la vez que el segundo.
    expect(origenes()[1]?.getAttribute("aria-invalid")).toBe("true");
    expect((await screen.findAllByText(/tramo 3\)/)).length).toBeGreaterThanOrEqual(1);
    expect((await screen.findAllByText(/tramo 4\)/)).length).toBeGreaterThanOrEqual(1);
  });

  it("un viaje al que se le quitó un tramo intermedio: el error del tramo 3 cae en su campo, no en el siguiente índice", async () => {
    const { api } = apiFalsa((llamada) => {
      if (llamada.init?.method === "PATCH")
        throw new ErrorDeApi(
          400,
          "datos_invalidos",
          "Revisa «tramos[3].origen»: tiene un formato incorrecto.",
        );
      return undefined;
    });
    montar(api, { modo: "corregir", viajePrecargado: viajeConNumeros([1, 3]) });
    fireEvent.change(origenes()[1]!, { target: { value: "Celaya\u0001" } });
    const usuario = userEvent.setup();
    await usuario.click(screen.getByRole("button", { name: "Guardar correcciones" }));

    await waitFor(() => {
      expect(origenes()[1]?.getAttribute("aria-invalid")).toBe("true");
    });
    expect(origenes()[0]?.getAttribute("aria-invalid")).toBeNull();
  });

  it("un número que no está en el formulario muestra el mensaje arriba en vez de perderlo", async () => {
    const mensaje = "Revisa «tramos[9].origen»: es obligatorio.";
    const { api } = apiFalsa((llamada) => {
      if (llamada.init?.method === "PATCH") throw new ErrorDeApi(400, "datos_invalidos", mensaje);
      return undefined;
    });
    montar(api, { modo: "corregir", viajePrecargado: viajeConNumeros([1, 2]) });
    fireEvent.change(origenes()[1]!, { target: { value: "Celaya\u0001" } });
    const usuario = userEvent.setup();
    await usuario.click(screen.getByRole("button", { name: "Guardar correcciones" }));

    expect((await screen.findAllByText(mensaje)).length).toBeGreaterThanOrEqual(1);
    for (const origen of origenes()) expect(origen.getAttribute("aria-invalid")).toBeNull();
  });
});

describe("Faltantes R51–R54, R56–R58, R62 y R63 (informe-trazabilidad 12–21)", () => {
  it("R58: si la fase se apaga al enviar, el 503 se ve junto al botón y no se pierde lo capturado", async () => {
    const alResponderSoloLectura = vi.fn();
    const { api } = apiFalsa((llamada) => {
      if (llamada.init?.method === "POST")
        throw new ErrorDeApi(503, "solo_lectura", "La aplicación está en modo de solo lectura.");
      return undefined;
    });
    montar(api, { alResponderSoloLectura });
    await llenarValido();
    const usuario = userEvent.setup();
    await usuario.click(screen.getByRole("button", { name: "Enviar a monitoreo" }));
    expect(await screen.findByText("La aplicación está en modo de solo lectura.")).toBeTruthy();
    expect(alResponderSoloLectura).toHaveBeenCalled();
    expect((screen.getByLabelText(/Folio/) as HTMLInputElement).value).toBe("TN-1");
  });

  it("R58: si el permiso se pierde al enviar, el 403 se ve junto al botón y se conserva lo capturado", async () => {
    const { api } = apiFalsa((llamada) => {
      if (llamada.init?.method === "POST")
        throw new ErrorDeApi(403, "sin_permiso", "Tu permiso cambió y ya no puedes enviar viajes.");
      return undefined;
    });
    montar(api);
    await llenarValido();
    const usuario = userEvent.setup();
    await usuario.click(screen.getByRole("button", { name: "Enviar a monitoreo" }));
    expect(await screen.findByText("Tu permiso cambió y ya no puedes enviar viajes.")).toBeTruthy();
    expect((screen.getByLabelText(/Folio/) as HTMLInputElement).value).toBe("TN-1");
    expect(screen.getByRole("button", { name: "Enviar a monitoreo" })).toBeTruthy();
  });

  it("R57: al enviar con errores propios, el foco va al primer campo con error", async () => {
    const { api } = apiFalsa();
    montar(api);
    await screen.findByRole("option", { name: "101 · ABC-1" });
    const usuario = userEvent.setup();
    await usuario.click(screen.getByRole("button", { name: "Enviar a monitoreo" }));
    expect(await screen.findByText(/Revisa el formulario: hay \d+ errores?\./)).toBeTruthy();
    await waitFor(() => {
      expect(document.activeElement).toBe(screen.getByLabelText(/Folio/));
    });
  });

  it("R62: el folio solo es editable si todos los tramos se pueden editar", async () => {
    const { api } = apiFalsa();
    montar(api, { modo: "corregir", viajePrecargado: viajePrecargado() });
    // El primer tramo está completado: el folio no se puede tocar.
    expect((screen.getByLabelText(/Folio/) as HTMLInputElement).disabled).toBe(true);

    cleanup();
    const editable = viajePrecargado();
    editable.tramos = (editable.tramos ?? []).map((tramo) => ({
      ...tramo,
      estado: "pendiente" as const,
    }));
    montar(api, { modo: "corregir", viajePrecargado: editable });
    expect((await screen.findByLabelText(/Folio/)) as HTMLInputElement).toBeTruthy();
    expect((screen.getByLabelText(/Folio/) as HTMLInputElement).disabled).toBe(false);
  });

  it("R62: al cambiar el día con el formulario abierto, el 409 se explica y al recargar vuelve el viaje guardado", async () => {
    const { api } = apiFalsa((llamada) => {
      if (llamada.init?.method === "PATCH")
        throw new ErrorDeApi(
          409,
          "fuera_de_ventana",
          "Este tramo se capturó otro día. Pide una solicitud de edición del tramo.",
        );
      return undefined;
    });
    const alRecargarViaje = vi.fn(async () => null);
    const queryClient = new QueryClient({ defaultOptions: { queries: { retry: false } } });
    const viajeV1 = viajePrecargado();
    viajeV1.tramos = (viajeV1.tramos ?? []).map((tramo) => ({
      ...tramo,
      estado: "pendiente" as const,
    }));
    // El aviso de «Capturado otro día» enlaza a Mis solicitudes: necesita un router.
    const router = createRouter({
      routeTree: createRootRoute(),
      history: createMemoryHistory({ initialEntries: ["/"] }),
    });
    const arbol = (viaje: ViajeDetalle, hoy = HOY) => (
      <RouterContextProvider router={router}>
        <QueryClientProvider client={queryClient}>
          <FormularioViajeInterno
            api={api}
            clientes={[{ id: 2, nombre: "Logística Bajío" }]}
            hoy={hoy}
            modo="corregir"
            escrituraHabilitada
            viajePrecargado={viaje}
            alTerminar={vi.fn()}
            alRecargarViaje={alRecargarViaje}
          />
        </QueryClientProvider>
      </RouterContextProvider>
    );
    const { rerender } = render(arbol(viajeV1));
    const citas = screen.getAllByLabelText(/Cita de carga \(hora\)/) as HTMLInputElement[];
    fireEvent.change(citas[0]!, { target: { value: "07:30" } });
    const usuario = userEvent.setup();
    await usuario.click(screen.getByRole("button", { name: "Guardar correcciones" }));
    expect(
      await screen.findByText(
        "Este tramo se capturó otro día. Pide una solicitud de edición del tramo.",
      ),
    ).toBeTruthy();
    const recargar = screen.getByRole("button", { name: "Volver a cargar" });
    await usuario.click(recargar);
    expect(alRecargarViaje).toHaveBeenCalled();

    // La pantalla recarga el viaje ya en el día siguiente: el tramo no se puede
    // corregir, así que se ve como está guardado y se dice qué no se enviará (R58).
    const viajeV2 = {
      ...viajeV1,
      version: "v8",
      tramos: (viajeV1.tramos ?? []).map((tramo) => ({ ...tramo })),
    };
    rerender(arbol(viajeV2, "2026-12-17"));
    await waitFor(() => {
      const restauradas = screen.getAllByLabelText(/Cita de carga \(hora\)/) as HTMLInputElement[];
      expect(restauradas[0]?.value).toBe("07:00");
    });
    expect(screen.getByText(/Tramo 1: cita de carga 16 dic\. 07:30/)).toBeTruthy();
  });

  it("R56: el empalme en vivo por operador nombra al operador y a su viaje", async () => {
    const { api } = apiFalsa((llamada) => {
      if (llamada.ruta.startsWith("/api/v2/empalmes"))
        return {
          empalmes: [
            {
              viaje_id: 999,
              folio: "TN-99999",
              estado: "planificado",
              unidad_id: 12,
              economico: "102",
              operador_id: 5,
              operador: "Juan Pérez",
              ocupacion_inicio: "2026-12-17T08:00:00-06:00",
              ocupacion_fin: "2026-12-17T18:00:00-06:00",
              motivo: "operador",
              estimada: false,
            },
          ],
        };
      return undefined;
    });
    montar(api);
    await llenarValido();
    expect(
      await screen.findByText(/El operador Juan Pérez ya tiene el viaje TN-99999/, undefined, {
        timeout: 4000,
      }),
    ).toBeTruthy();
  });

  it("R56: el empalme con ocupación estimada dice que ocupa el día completo", async () => {
    const { api } = apiFalsa((llamada) => {
      if (llamada.ruta.startsWith("/api/v2/empalmes"))
        return {
          empalmes: [
            {
              viaje_id: 999,
              folio: "TN-48340",
              estado: "planificado",
              unidad_id: 11,
              economico: "101",
              operador_id: 5,
              operador: "Juan Pérez",
              ocupacion_inicio: "2026-12-17T00:00:00-06:00",
              ocupacion_fin: "2026-12-18T00:00:00-06:00",
              motivo: "unidad",
              estimada: true,
            },
          ],
        };
      return undefined;
    });
    montar(api);
    await llenarValido();
    expect(
      await screen.findByText(
        /La unidad 101 ya tiene el viaje TN-48340 y ocupa el .* completo\./,
        undefined,
        { timeout: 4000 },
      ),
    ).toBeTruthy();
  });

  it("R56: el resumen muestra folio, unidad, operador y cada tramo con su ruta y horarios", async () => {
    const { api } = apiFalsa();
    montar(api);
    await llenarValido();
    const usuario = userEvent.setup();
    await usuario.click(screen.getByRole("button", { name: "Agregar tramo" }));
    cambiarUltimo("Origen", "Celaya");
    cambiarUltimo("Destino", "Bodega Toluca");
    cambiarUltimo("Salida de patio (hora)", "19:00");
    cambiarUltimo("Cita de carga (hora)", "20:00");
    cambiarUltimo("Salida de carga (hora)", "21:00");
    cambiarUltimo("Descarga (hora)", "23:00");

    const resumen = screen.getByRole("region", { name: "Resumen del viaje" });
    expect(resumen.textContent).toContain("TN-1");
    expect(resumen.textContent).toContain("101");
    expect(resumen.textContent).toContain("Juan Pérez");
    expect(resumen.textContent).toContain("Patio León → Patio Querétaro");
    expect(resumen.textContent).toContain("Celaya → Bodega Toluca");
    expect(resumen.textContent).toContain("08:40");
    expect(resumen.textContent).toContain("19:00");
  });

  it("R56: el cambio de cada validación se anuncia con aria-live", async () => {
    const { api } = apiFalsa();
    montar(api);
    await llenarValido();
    expect(
      await screen.findByText(
        /Falta .*para comprobar la disponibilidad\.|Unidad y operador disponibles/,
      ),
    ).toBeTruthy();
    const aviso = screen.getByText(
      /Falta .*para comprobar la disponibilidad\.|Unidad y operador disponibles/,
    );
    expect(aviso.closest('[aria-live="polite"]')).not.toBeNull();
  });

  it("R61: al duplicar se precarga cada campo: tramos, regreso e instrucciones", async () => {
    const { api } = apiFalsa();
    const viaje = viajePrecargado();
    viaje.tramos = (viaje.tramos ?? []).map((tramo, i) => ({
      ...tramo,
      ruta: `Ruta ${i + 1} precargada`,
      lugar_carga: `Lugar ${i + 1}`,
      instrucciones: `Instrucción tramo ${i + 1}`,
      requiere_regreso_origen: i === 0,
      regreso_origen_programado: i === 0 ? `${HOY}T20:00:00-06:00` : null,
    }));
    montar(api, { modo: "duplicar", viajePrecargado: viaje });
    expect(await screen.findByText(/Copia del viaje TN-48340/)).toBeTruthy();

    const porEtiqueta = (etiqueta: RegExp, indice: number) =>
      screen.getAllByLabelText(etiqueta)[indice] as HTMLInputElement;
    expect(porEtiqueta(/^Ruta$/, 0).value).toBe("Ruta 1 precargada");
    expect(porEtiqueta(/^Ruta$/, 1).value).toBe("Ruta 2 precargada");
    expect(porEtiqueta(/Origen/, 1).value).toBe("Celaya");
    expect(porEtiqueta(/Lugar de carga/, 0).value).toBe("Lugar 1");
    expect(porEtiqueta(/Lugar de carga/, 1).value).toBe("Lugar 2");
    expect(porEtiqueta(/Destino/, 1).value).toBe("Querétaro");
    expect(porEtiqueta(/Instrucciones para el operador/, 0).value).toBe("Instrucción tramo 1");
    expect(porEtiqueta(/Instrucciones para el operador/, 1).value).toBe("Instrucción tramo 2");
    const regresoFecha = screen.getByLabelText(/Regreso a origen \(fecha\)/) as HTMLInputElement;
    const regresoHora = screen.getByLabelText(/Regreso a origen \(hora\)/) as HTMLInputElement;
    expect(regresoFecha.value).toBe(HOY);
    expect(regresoHora.value).toBe("20:00");
  });

  it("R52: elegir otro operador muestra la ayuda de asignación a la unidad", async () => {
    const { api } = apiFalsa();
    montar(api);
    await screen.findByRole("option", { name: "101 · ABC-1" });
    cambiar("Unidad", "11");
    await waitFor(() =>
      expect((screen.getByLabelText(/Operador/) as HTMLSelectElement).value).toBe("5"),
    );
    // Con el operador asignado de la unidad no hay ayuda: aparecerá solo al elegir otro.
    expect(screen.queryByText("Se asignará a la unidad 101 y a sus viajes activos.")).toBeNull();
    cambiar("Operador", "6");
    expect(
      await screen.findByText("Se asignará a la unidad 101 y a sus viajes activos."),
    ).toBeTruthy();
  });

  it("R52: sin unidades ni operadores del cliente, el campo lo dice y enlaza a Unidades", async () => {
    // Se dibuja «Datos generales» con los catálogos ya cargados y vacíos, dentro de un
    // router mínimo (el aviso usa EnlaceBoton, que exige RouterProvider, como en la app).
    const raiz = createRootRoute();
    const inicio = createRoute({
      getParentRoute: () => raiz,
      path: "/",
      component: () => (
        <DatosGenerales
          mostrarCliente={false}
          clienteId={2}
          folio=""
          fechaInicio={HOY}
          hoy={HOY}
          unidadId=""
          operadorId=""
          unidades={[]}
          operadores={[]}
          cargandoCatalogos={false}
          deshabilitado={false}
          errores={{}}
          alCambiarCliente={vi.fn()}
          alCambiarFolio={vi.fn()}
          alCambiarFechaInicio={vi.fn()}
          alCambiarUnidad={vi.fn()}
          alCambiarOperador={vi.fn()}
          clientes={[{ id: 2, nombre: "Logística Bajío" }]}
        />
      ),
    });
    const unidades = createRoute({
      getParentRoute: () => raiz,
      path: "/unidades",
      component: () => null,
    });
    const router = createRouter({
      routeTree: raiz.addChildren([inicio, unidades]),
      history: createMemoryHistory({ initialEntries: ["/"] }),
    });
    await act(async () => {
      render(<RouterProvider router={router} />);
      await router.load();
    });
    expect(await screen.findByText(/Este cliente no tiene unidades activas\./)).toBeTruthy();
    expect(screen.getByText(/Este cliente no tiene operadores en su catálogo\./)).toBeTruthy();
    const enlaces = screen.getAllByRole("link", { name: "Unidades" });
    expect(enlaces.length).toBeGreaterThanOrEqual(1);
    expect(enlaces[0]?.getAttribute("href")).toBe("/unidades");
  });

  it("R53: la casilla de regreso muestra su horario, la fecha se propone desde el horario anterior y hay tope de 20", async () => {
    const { api } = apiFalsa();
    montar(api);
    await llenarValido();
    const usuario = userEvent.setup();
    await usuario.click(screen.getByRole("checkbox", { name: /Requiere regreso a origen/ }));
    const regresoFecha = (await screen.findByLabelText(
      /Regreso a origen \(fecha\)/,
    )) as HTMLInputElement;
    // La fecha propuesta es la de la descarga capturada.
    expect(regresoFecha.value).toBe(HOY);

    // Fecha propuesta (R53): con la salida vacía, «Fecha de inicio» la propone; con la
    // cita vacía, la fecha de salida propone la de la cita. (Al montar, las fechas vienen
    // con hoy, por eso se vacían antes de provocar la propuesta.)
    cleanup();
    montar(api);
    fireEvent.change(screen.getByLabelText(/Salida de patio \(fecha\)/), { target: { value: "" } });
    fireEvent.change(screen.getByLabelText(/Fecha de inicio/), { target: { value: "2026-12-20" } });
    await waitFor(() => {
      expect((screen.getByLabelText(/Salida de patio \(fecha\)/) as HTMLInputElement).value).toBe(
        "2026-12-20",
      );
    });
    fireEvent.change(screen.getByLabelText(/Cita de carga \(fecha\)/), { target: { value: "" } });
    cambiar("Salida de patio (fecha)", "2026-12-21");
    await waitFor(() => {
      expect((screen.getByLabelText(/Cita de carga \(fecha\)/) as HTMLInputElement).value).toBe(
        "2026-12-21",
      );
    });

    // Tope: 20 tramos y «Agregar tramo» deshabilitado.
    for (let i = 0; i < 19; i++)
      fireEvent.click(screen.getByRole("button", { name: "Agregar tramo" }));
    expect(screen.getByRole("heading", { name: "Tramo 20" })).toBeTruthy();
    expect(
      (screen.getByRole("button", { name: "Agregar tramo" }) as HTMLButtonElement).disabled,
    ).toBe(true);
    // Dibujar 20 tramos tarda unos 2 s a solas; con el equipo cargado pasa de 5.
  }, 20_000);

  it("R63: textos largos de ruta e instrucciones se conservan completos en el resumen", async () => {
    const largo = "Parque Industrial Querétaro Norte, acceso de unidades de carga, andén veinte";
    const { api } = apiFalsa();
    montar(api);
    await llenarValido();
    fireEvent.change(screen.getByLabelText(/Origen/), { target: { value: largo } });
    fireEvent.change(screen.getByLabelText(/Destino/), {
      target: { value: "Bodega de salida nacional poniente, puerta doce" },
    });
    const resumen = screen.getByRole("region", { name: "Resumen del viaje" });
    await waitFor(() => {
      expect(resumen.textContent).toContain(largo);
    });
    expect(resumen.textContent).toContain("Bodega de salida nacional poniente, puerta doce");
  });

  it("R52: con un solo cliente no hay selector «Cliente» en Datos generales", async () => {
    const { api } = apiFalsa();
    montar(api);
    await screen.findByRole("option", { name: "101 · ABC-1" });
    expect(screen.queryByLabelText(/^Cliente/)).toBeNull();
    expect(screen.getByLabelText(/Folio/)).toBeTruthy();
    expect(screen.getByLabelText(/Fecha de inicio/)).toBeTruthy();
  });

  it("R54: sin rutas que coincidan, el buscador dice que se escribe la ruta a mano", async () => {
    const { api } = apiFalsa((llamada) => {
      if (llamada.ruta.startsWith("/api/v2/rutas-frecuentes")) return { rutas: [], total: 0 };
      return undefined;
    });
    montar(api);
    await screen.findByRole("option", { name: "101 · ABC-1" });
    fireEvent.change(screen.getByLabelText(/Ruta frecuente/), {
      target: { value: "Ruta inexistente" },
    });
    expect(
      await screen.findByText("No hay rutas guardadas que coincidan. Escribe la ruta a mano."),
    ).toBeTruthy();
  });

  it("R56: la disponibilidad se consulta a los 400 ms del último cambio, ni a los 399 ms", async () => {
    vi.useFakeTimers();
    try {
      const { api, llamadas } = apiFalsa();
      montar(api);
      // Sin findBy (se cuelga con los temporizadores falsos): se vacían las
      // promesas de los catálogos y se llena igual que en llenarValido.
      for (let i = 0; i < 8; i++) await act(async () => {});
      cambiar(/Folio/, "TN-1");
      cambiar("Unidad", "11");
      cambiar("Origen", "Patio León");
      cambiarUltimo("Destino", "Patio Querétaro");
      cambiarUltimo("Salida de patio (fecha)", HOY);
      cambiar("Salida de patio (hora)", "08:40");
      cambiar("Cita de carga (fecha)", HOY);
      cambiar("Cita de carga (hora)", "09:00");
      cambiar("Salida de carga (fecha)", HOY);
      cambiar("Salida de carga (hora)", "10:00");
      cambiar("Descarga (fecha)", HOY);
      cambiar("Descarga (hora)", "18:00");
      for (let i = 0; i < 4; i++) await act(async () => {});
      const empalmes = () =>
        llamadas.filter((llamada) => llamada.ruta.startsWith("/api/v2/empalmes"));
      expect(empalmes()).toHaveLength(0);
      await vi.advanceTimersByTimeAsync(399);
      await act(async () => {});
      expect(empalmes()).toHaveLength(0);
      await vi.advanceTimersByTimeAsync(1);
      await act(async () => {});
      expect(empalmes().length).toBeGreaterThanOrEqual(1);
    } finally {
      vi.useRealTimers();
    }
  });
});

describe("Tope del envío (hallazgo 17 de la revisión)", () => {
  it.each(["crear", "agregar-tramo", "corregir"] as const)(
    "R58: %s sin respuesta a los 20 s es un error de red: conserva lo capturado y reintenta con la misma clave",
    async (modo) => {
      vi.useFakeTimers();
      try {
        const { api } = apiFalsa();
        const envios: Array<{ clave: string | undefined; signal: AbortSignal }> = [];
        const enviar = vi.fn(
          (
            _ruta: string,
            opciones: { params: { header: Record<string, string> }; signal: AbortSignal },
          ) => {
            envios.push({
              clave: opciones.params.header["Idempotency-Key"],
              signal: opciones.signal,
            });
            return envios.length === 1
              ? new Promise<never>(() => {})
              : Promise.resolve({ data: { viaje: { id: 201, folio: "TN-48340" } } });
          },
        );
        Object.assign(api, { POST: enviar, PATCH: enviar });
        const { alTerminar } = montar(
          api,
          modo === "crear" ? {} : { modo, viajePrecargado: viajePrecargado() },
        );
        // Con el reloj simulado no hay findBy: se vacían las promesas a mano.
        const asentar = async () => {
          for (let i = 0; i < 10; i++) await act(async () => {});
        };
        await asentar();
        if (modo === "crear") {
          cambiar(/Folio/, "TN-1");
          cambiar("Unidad", "11");
        }
        if (modo !== "corregir") {
          cambiarUltimo("Origen", "Querétaro");
          cambiarUltimo("Destino", "Patio León");
          cambiarUltimo("Salida de patio (hora)", "20:00");
          cambiarUltimo("Cita de carga (hora)", "21:00");
          cambiarUltimo("Salida de carga (hora)", "22:00");
        }
        cambiarUltimo("Descarga (hora)", "23:00");
        const boton = modo === "corregir" ? "Guardar correcciones" : "Enviar a monitoreo";
        fireEvent.click(screen.getByRole("button", { name: boton }));
        await asentar();
        expect(envios).toHaveLength(1);

        await act(async () => void (await vi.advanceTimersByTimeAsync(19_999)));
        expect(screen.queryByRole("button", { name: "Reintentar" })).toBeNull();
        expect(envios[0]!.signal.aborted).toBe(false);

        await act(async () => void (await vi.advanceTimersByTimeAsync(1)));
        expect(
          screen.getByText("No se envió el viaje. Revisa tu conexión y vuelve a intentarlo."),
        ).toBeTruthy();
        expect(envios[0]!.signal.aborted).toBe(true);
        expect(
          (screen.getAllByLabelText(/Descarga \(hora\)/).at(-1) as HTMLInputElement).value,
        ).toBe("23:00");

        fireEvent.click(screen.getByRole("button", { name: "Reintentar" }));
        await asentar();
        expect(envios).toHaveLength(2);
        expect(envios[0]!.clave).toBeTruthy();
        expect(envios[1]!.clave).toBe(envios[0]!.clave);
        expect(alTerminar).toHaveBeenCalled();
      } finally {
        vi.useRealTimers();
      }
    },
  );
});
