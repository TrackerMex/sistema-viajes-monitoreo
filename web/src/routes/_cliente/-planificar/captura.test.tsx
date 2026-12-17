// @vitest-environment happy-dom
// R51–R62: lo que la persona captura en /planificar, con la ruta real y una
// API falsa que responde por HTTP. Aquí no se prepara el formulario a mano: se
// abre la pantalla y se usa como la usa el cliente.
import type { QueryClient } from "@tanstack/react-query";
import { act, fireEvent, screen, waitFor, within } from "@testing-library/react";
import userEvent from "@testing-library/user-event";
import { beforeEach, describe, expect, it, vi } from "vitest";

import { falso } from "../../../lib/auth/prueba/clerk-falso";
import { YO, montar, usarEntornoDePrueba, yo } from "../../../lib/auth/prueba/entorno";
import type { TramoDetalle, ViajeDetalle } from "./envio";

vi.mock(
  "@clerk/react",
  async () => (await import("../../../lib/auth/prueba/clerk-falso")).moduloFalso,
);

usarEntornoDePrueba();

const HOY = "2026-12-16";
const CONFLICTO =
  "Alguien cambió estos datos mientras los editabas. Vuelve a cargarlos y revisa tus cambios.";
const SIN_CONEXION = "No se envió el viaje. Revisa tu conexión y vuelve a intentarlo.";

beforeEach(() => {
  // Solo se fija el día: los temporizadores siguen siendo los reales.
  vi.useFakeTimers({ toFake: ["Date"], now: new Date(`${HOY}T10:00:00-06:00`) });
});

interface Peticion {
  metodo: string;
  ruta: string;
  cabeceras: Headers;
  cuerpo: Record<string, unknown>;
}
type Respuesta = { estado: number; cuerpo: unknown } | "red";

const bien = (cuerpo: unknown, estado = 200): Respuesta => ({ estado, cuerpo });
const falla = (estado: number, code: string, message: string): Respuesta => ({
  estado,
  cuerpo: { error: { code, message } },
});

const UNIDADES = [
  { id: 11, economico: "101", placas: "ABC-1", operador_id: 5, version: "u11" },
  { id: 12, economico: "102", placas: null, operador_id: 6, version: "u12" },
];
const OPERADORES = [
  { id: 5, nombre: "Juan Pérez", version: "o5", created_at: HOY, updated_at: HOY },
  { id: 6, nombre: "Ana Torres", version: "o6", created_at: HOY, updated_at: HOY },
];

function porOmision({ metodo, ruta }: Peticion): Respuesta {
  if (ruta === YO) return yo("cliente_editor") as Respuesta;
  if (ruta === "/api/v2/fase")
    return bien({
      escritura_nativa: true,
      solo_lectura: false,
      ultimo_refresco: `${HOY}T09:00:00-06:00`,
      atrasado: false,
    });
  if (ruta.startsWith("/api/v2/unidades")) return bien({ unidades: UNIDADES });
  if (ruta.startsWith("/api/v2/operadores")) return bien({ operadores: OPERADORES, total: 2 });
  if (ruta.startsWith("/api/v2/rutas-frecuentes")) return bien({ rutas: [], total: 0 });
  if (ruta.startsWith("/api/v2/empalmes")) return bien({ empalmes: [] });
  if (metodo === "POST" && ruta === "/api/v2/viajes")
    return bien({ viaje: { id: 301, folio: "TN-1" } }, 201);
  return falla(404, "no_encontrado", "No encontramos ese viaje.");
}

/** API falsa por HTTP: lo que `atender` no contesta, lo contesta `porOmision`. */
function servir(atender: (peticion: Peticion) => Respuesta | undefined = () => undefined) {
  const peticiones: Peticion[] = [];
  vi.stubGlobal("fetch", async (entrada: Request) => {
    const url = new URL(entrada.url);
    const texto = await entrada.text();
    const peticion: Peticion = {
      metodo: entrada.method,
      ruta: url.pathname + url.search,
      cabeceras: entrada.headers,
      cuerpo: texto ? JSON.parse(texto) : {},
    };
    peticiones.push(peticion);
    const respuesta = atender(peticion) ?? porOmision(peticion);
    if (respuesta === "red") throw new TypeError("Failed to fetch");
    return new Response(JSON.stringify(respuesta.cuerpo), {
      status: respuesta.estado,
      headers: { "Content-Type": "application/json" },
    });
  });
  return {
    peticiones,
    envios: () => peticiones.filter((p) => p.metodo === "POST" || p.metodo === "PATCH"),
    lecturasDeViaje: () =>
      peticiones.filter((p) => p.metodo === "GET" && /^\/api\/v2\/viajes\/\w+$/.test(p.ruta)),
  };
}

function tramo(datos: Partial<TramoDetalle> & { id: number; tramo_numero: number }): TramoDetalle {
  return {
    con_retraso: false,
    created_at: `${HOY}T05:00:00-06:00`,
    updated_at: `${HOY}T05:00:00-06:00`,
    es_favorito: false,
    es_ruta_frecuente: false,
    incidencias: [],
    veces_usada: 0,
    viaje_id: 201,
    estado: "pendiente",
    dia_captura: HOY,
    ruta: "",
    origen: "Patio León",
    lugar_carga: "",
    destino: "Celaya",
    instrucciones: "",
    salida_patio: `${HOY}T11:00:00-06:00`,
    cita_carga: `${HOY}T12:00:00-06:00`,
    salida_carga: `${HOY}T13:00:00-06:00`,
    descarga_programada: `${HOY}T14:00:00-06:00`,
    requiere_regreso_origen: false,
    regreso_origen_programado: null,
    ...datos,
  };
}

const TRAMO_2 = tramo({
  id: 1002,
  tramo_numero: 2,
  origen: "Celaya",
  destino: "Querétaro",
  salida_patio: `${HOY}T15:00:00-06:00`,
  cita_carga: `${HOY}T16:00:00-06:00`,
  salida_carga: `${HOY}T17:00:00-06:00`,
  descarga_programada: `${HOY}T18:00:00-06:00`,
});

function viaje(datos: Partial<ViajeDetalle> = {}): ViajeDetalle {
  return {
    id: 201,
    folio: "TN-48340",
    cliente_id: 1,
    cliente_nombre: "Transportes Uno",
    con_incidencias: false,
    con_retraso: false,
    created_at: `${HOY}T05:00:00-06:00`,
    economico: "101",
    es_multi_dia: false,
    operador: "Juan Pérez",
    version: "v7",
    estado: "planificado",
    fecha_inicio: HOY,
    fecha_fin: HOY,
    total_tramos: 2,
    tramos_completados: 0,
    unidad_id: 11,
    updated_at: `${HOY}T05:00:00-06:00`,
    tramos: [tramo({ id: 1001, tramo_numero: 1 }), TRAMO_2],
    ...datos,
  };
}

const campos = (etiqueta: RegExp) => screen.getAllByLabelText(etiqueta) as HTMLInputElement[];
const valores = (etiqueta: RegExp) => campos(etiqueta).map((campo) => campo.value);
const escribir = (etiqueta: RegExp, valor: string, indice = 0) =>
  fireEvent.change(campos(etiqueta).at(indice)!, { target: { value: valor } });
/** Vuelve a pedir el viaje por detrás, como al regresar a la pestaña. */
const refrescarPorDetras = (queryClient: QueryClient) =>
  act(async () => {
    await queryClient.invalidateQueries({ queryKey: ["planificar"] });
    await new Promise((listo) => setTimeout(listo, 50));
  });
const pulsar = (nombre: string | RegExp) =>
  fireEvent.click(screen.getByRole("button", { name: nombre }));

const FECHAS = {
  salida: /Salida de patio \(fecha\)/,
  cita: /Cita de carga \(fecha\)/,
  salidaCarga: /Salida de carga \(fecha\)/,
  descarga: /Descarga \(fecha\)/,
};
const HORAS = {
  salida: /Salida de patio \(hora\)/,
  cita: /Cita de carga \(hora\)/,
  salidaCarga: /Salida de carga \(hora\)/,
  descarga: /Descarga \(hora\)/,
};
const fechasDelTramo = (indice: number) =>
  Object.values(FECHAS).map((etiqueta) => valores(etiqueta).at(indice));

function escribirHoras(horas: [string, string, string, string], indice = 0) {
  Object.values(HORAS).forEach((etiqueta, i) => escribir(etiqueta, horas[i]!, indice));
}

async function abrirCrear() {
  const montado = montar("/planificar");
  await screen.findByRole("option", { name: "101 · ABC-1" });
  return montado;
}

/** Llena lo que pide R57 sin tocar ninguna fecha de horario. */
function llenarSinFechas() {
  escribir(/Folio/, "TN-1");
  escribir(/^Unidad/, "11");
  escribir(/Origen/, "Patio León");
  escribir(/Destino/, "Patio Querétaro");
  escribirHoras(["08:40", "09:00", "10:00", "18:00"]);
}

async function abrirViaje(modo: "corregir" | "agregar-tramo") {
  const montado = montar(`/planificar?viaje=201&modo=${modo}`);
  await screen.findByRole("heading", { name: "Tramo 1" });
  return montado;
}

/** El tramo nuevo completo, al final del formulario. */
function capturarTramoNuevo() {
  escribir(/Origen/, "Querétaro", -1);
  escribir(/Destino/, "Patio León", -1);
  escribir(/Instrucciones para el operador/, "Entrar por el andén 4", -1);
  escribirHoras(["19:00", "20:00", "21:00", "22:00"], -1);
}

function comprobarTramoNuevo() {
  expect(valores(/Origen/).at(-1)).toBe("Querétaro");
  expect(valores(/Destino/).at(-1)).toBe("Patio León");
  expect(valores(/Instrucciones para el operador/).at(-1)).toBe("Entrar por el andén 4");
  expect(Object.values(HORAS).map((etiqueta) => valores(etiqueta).at(-1))).toEqual([
    "19:00",
    "20:00",
    "21:00",
    "22:00",
  ]);
}

describe("La fecha de inicio y los horarios", () => {
  it("R53/R56/R57: con otra fecha de inicio el viaje se envía para ese día, sin tocar fechas a mano", async () => {
    const { envios } = servir();
    await abrirCrear();
    escribir(/Fecha de inicio/, "2026-12-18");
    llenarSinFechas();
    expect(fechasDelTramo(0)).toEqual(Array(4).fill("2026-12-18"));

    pulsar("Enviar a monitoreo");
    await waitFor(() => expect(envios()).toHaveLength(1));
    expect((envios()[0]!.cuerpo.tramos as object[])[0]).toMatchObject({
      salida_patio: "2026-12-18T08:40:00-06:00",
      cita_carga: "2026-12-18T09:00:00-06:00",
      salida_carga: "2026-12-18T10:00:00-06:00",
      descarga_programada: "2026-12-18T18:00:00-06:00",
    });
  });

  it("R53: conserva horas y días de diferencia en todos los tramos, y no toca una fecha cambiada a mano", async () => {
    servir();
    await abrirCrear();
    llenarSinFechas();
    // La descarga cruza la medianoche: la persona la pone el 17.
    escribir(FECHAS.descarga, "2026-12-17");
    escribir(HORAS.descarga, "02:00");
    pulsar("Agregar tramo");
    expect(fechasDelTramo(1)).toEqual(Array(4).fill("2026-12-17"));

    escribir(/Fecha de inicio/, "2026-12-18");
    expect(fechasDelTramo(0)).toEqual(["2026-12-18", "2026-12-18", "2026-12-18", "2026-12-17"]);
    expect(fechasDelTramo(1)).toEqual(Array(4).fill("2026-12-19"));
    expect(valores(HORAS.salida)[0]).toBe("08:40");
    expect(valores(HORAS.descarga)[0]).toBe("02:00");
  });

  it("R53: borrar la fecha de inicio y escribir otra mueve los horarios igual", async () => {
    servir();
    await abrirCrear();
    escribir(/Fecha de inicio/, "");
    expect(fechasDelTramo(0)).toEqual(Array(4).fill(HOY));
    // Lo que da el campo de fecha mientras se teclea el año.
    escribir(/Fecha de inicio/, "0202-12-20");
    expect(fechasDelTramo(0)).toEqual(Array(4).fill(HOY));
    escribir(/Fecha de inicio/, "2026-12-20");
    expect(fechasDelTramo(0)).toEqual(Array(4).fill("2026-12-20"));
  });

  it("R53/R61: al duplicar, los cruces de medianoche y el regreso se mueven los mismos días", async () => {
    const original = viaje({
      fecha_inicio: "2026-12-10",
      tramos: [
        tramo({
          id: 1001,
          tramo_numero: 1,
          salida_patio: "2026-12-10T22:00:00-06:00",
          cita_carga: "2026-12-11T01:00:00-06:00",
          salida_carga: "2026-12-11T03:00:00-06:00",
          descarga_programada: "2026-12-12T09:00:00-06:00",
          requiere_regreso_origen: true,
          regreso_origen_programado: "2026-12-12T23:30:00-06:00",
        }),
      ],
    });
    const { envios } = servir(({ ruta }) =>
      ruta === "/api/v2/viajes/201" ? bien({ viaje: original }) : undefined,
    );
    montar("/planificar?duplicar=201");
    await screen.findByText(/Copia del viaje TN-48340/);
    await screen.findByRole("option", { name: "101 · ABC-1" });
    escribir(/Folio/, "TN-2");
    escribir(/Fecha de inicio/, "2026-12-30");
    expect(fechasDelTramo(0)).toEqual(["2026-12-30", "2026-12-31", "2026-12-31", "2027-01-01"]);

    await waitFor(() => expect(valores(/^Operador/)).toEqual(["5"]));
    pulsar("Enviar a monitoreo");
    await waitFor(() => expect(envios()).toHaveLength(1));
    expect((envios()[0]!.cuerpo.tramos as object[])[0]).toMatchObject({
      salida_patio: "2026-12-30T22:00:00-06:00",
      cita_carga: "2026-12-31T01:00:00-06:00",
      descarga_programada: "2027-01-01T09:00:00-06:00",
      regreso_origen_programado: "2027-01-01T23:30:00-06:00",
    });
  });

  it("R56: el resumen muestra la fecha junto a cada hora, también la del regreso", async () => {
    servir();
    await abrirCrear();
    llenarSinFechas();
    escribir(FECHAS.descarga, "2026-12-17");
    await userEvent.click(screen.getByRole("checkbox", { name: /Requiere regreso a origen/ }));
    escribir(/Regreso a origen \(hora\)/, "23:15");
    const resumen = screen.getByRole("region", { name: "Resumen del viaje" });
    const textos = within(resumen)
      .getAllByRole("definition")
      .map((dato) => dato.textContent);
    expect(textos.slice(-5)).toEqual([
      "16 dic. 08:40",
      "16 dic. 09:00",
      "16 dic. 10:00",
      "17 dic. 18:00",
      "17 dic. 23:15",
    ]);
  });

  it("R56: avisa si la primera salida no cae en la fecha de inicio, sin impedir el envío", async () => {
    const { envios } = servir();
    await abrirCrear();
    llenarSinFechas();
    escribir(/Fecha de inicio/, "2026-12-18");
    const validaciones = screen.getByRole("region", { name: "Validaciones" });
    expect(validaciones.textContent).not.toContain("La salida de patio es el");

    for (const etiqueta of Object.values(FECHAS)) escribir(etiqueta, HOY);
    expect(
      within(validaciones).getByText(
        "La salida de patio es el 16 dic. y la fecha de inicio es el 18 dic.",
      ),
    ).toBeTruthy();
    pulsar("Enviar a monitoreo");
    await waitFor(() => expect(envios()).toHaveLength(1));
  });

  it("R56/R62: al corregir la primera salida a otro día también avisa, y la corrección se guarda", async () => {
    const guardado = viaje({ tramos: [tramo({ id: 1001, tramo_numero: 1 })] });
    const { envios } = servir(({ metodo, ruta }) =>
      ruta === "/api/v2/viajes/201"
        ? bien({ viaje: metodo === "PATCH" ? { id: 201, folio: "TN-48340" } : guardado })
        : undefined,
    );
    await abrirViaje("corregir");
    for (const etiqueta of Object.values(FECHAS)) escribir(etiqueta, "2026-12-17");
    expect(
      screen.getByText("La salida de patio es el 17 dic. y la fecha de inicio es el 16 dic."),
    ).toBeTruthy();
    pulsar("Guardar correcciones");
    await waitFor(() => expect(envios()).toHaveLength(1));
  });
});

describe("Lo capturado no se pierde", () => {
  /** El viaje como queda cuando monitoreo termina el primer tramo. */
  const CON_TRAMO_TERMINADO = viaje({
    version: "v8",
    estado: "en_curso",
    tramos: [
      tramo({ id: 1001, tramo_numero: 1, estado: "completado", instrucciones: "Con sello 88" }),
      TRAMO_2,
    ],
  });

  it("R58/R62: al agregar, «Volver a cargar» conserva el tramo nuevo y el envío usa la versión nueva", async () => {
    let guardado = viaje();
    const { envios } = servir(({ metodo, ruta, cabeceras }) => {
      if (ruta === "/api/v2/viajes/201") return bien({ viaje: guardado });
      if (metodo !== "POST" || ruta !== "/api/v2/viajes/201/tramos") return undefined;
      if (cabeceras.get("If-Match") === '"v8"')
        return bien({ viaje: { id: 201, folio: "TN-48340" } }, 201);
      guardado = CON_TRAMO_TERMINADO;
      return falla(409, "conflicto", CONFLICTO);
    });
    await abrirViaje("agregar-tramo");
    capturarTramoNuevo();
    pulsar("Enviar a monitoreo");
    await screen.findByText(CONFLICTO);
    pulsar("Volver a cargar");

    // Lo demás sí se refresca: el tramo 1 trae lo que guardó monitoreo.
    await waitFor(() => expect(valores(/Instrucciones para el operador/)[0]).toBe("Con sello 88"));
    comprobarTramoNuevo();
    expect(screen.queryByText(CONFLICTO)).toBeNull();

    pulsar("Enviar a monitoreo");
    await waitFor(() => expect(envios()).toHaveLength(2));
    expect(envios()[1]!.cabeceras.get("If-Match")).toBe('"v8"');
    expect(envios()[1]!.cuerpo).toMatchObject({
      origen: "Querétaro",
      salida_patio: `${HOY}T19:00:00-06:00`,
    });
  });

  it("R58: si la recarga falla, el formulario sigue ahí, se dice y se puede volver a intentar", async () => {
    let caida = false;
    let guardado = viaje();
    servir(({ metodo, ruta }) => {
      if (ruta === "/api/v2/viajes/201") return caida ? "red" : bien({ viaje: guardado });
      if (metodo !== "POST" || ruta !== "/api/v2/viajes/201/tramos") return undefined;
      guardado = CON_TRAMO_TERMINADO;
      return falla(409, "conflicto", CONFLICTO);
    });
    await abrirViaje("agregar-tramo");
    capturarTramoNuevo();
    pulsar("Enviar a monitoreo");
    await screen.findByText(CONFLICTO);
    caida = true;
    pulsar("Volver a cargar");
    const aviso = await screen.findByText(/No se pudo volver a cargar el viaje\./);
    comprobarTramoNuevo();
    await waitFor(() => expect(document.activeElement?.contains(aviso)).toBe(true));

    caida = false;
    pulsar("Volver a cargar");
    await waitFor(() => expect(valores(/Instrucciones para el operador/)[0]).toBe("Con sello 88"));
    comprobarTramoNuevo();
  });

  it("R58/R59: un 503 de solo lectura conserva la captura y el aviso aunque el viaje haya cambiado", async () => {
    let guardado = viaje();
    const { lecturasDeViaje } = servir(({ metodo, ruta }) => {
      if (ruta === "/api/v2/viajes/201") return bien({ viaje: guardado });
      if (metodo !== "POST" || ruta !== "/api/v2/viajes/201/tramos") return undefined;
      guardado = CON_TRAMO_TERMINADO;
      return falla(503, "solo_lectura", "La aplicación está en modo de solo lectura.");
    });
    await abrirViaje("agregar-tramo");
    capturarTramoNuevo();
    pulsar("Enviar a monitoreo");
    await screen.findByText("La aplicación está en modo de solo lectura.");
    // R42 vuelve a pedir el viaje: llega la versión nueva sin que nadie pulse nada.
    await waitFor(() => expect(lecturasDeViaje().length).toBeGreaterThan(1));
    await waitFor(() => expect(valores(/Instrucciones para el operador/)[0]).toBe("Con sello 88"));
    comprobarTramoNuevo();
    expect(screen.getByText("La aplicación está en modo de solo lectura.")).toBeTruthy();
  });

  it("R58/R62: al corregir, la recarga conserva lo cambiado, refresca lo demás y manda solo el cambio", async () => {
    let guardado = viaje();
    const { envios } = servir(({ metodo, ruta, cabeceras }) => {
      if (ruta !== "/api/v2/viajes/201") return undefined;
      if (metodo === "GET") return bien({ viaje: guardado });
      if (cabeceras.get("If-Match") === '"v8"')
        return bien({ viaje: { id: 201, folio: "TN-48340" } });
      guardado = viaje({
        version: "v8",
        tramos: [
          tramo({ id: 1001, tramo_numero: 1, cita_carga: `${HOY}T12:20:00-06:00` }),
          { ...TRAMO_2, destino: "San Juan del Río" },
        ],
      });
      return falla(409, "conflicto", CONFLICTO);
    });
    await abrirViaje("corregir");
    escribir(HORAS.descarga, "18:30", 1);
    pulsar("Guardar correcciones");
    await screen.findByText(CONFLICTO);
    pulsar("Volver a cargar");

    await waitFor(() => expect(valores(/Destino/)[1]).toBe("San Juan del Río"));
    expect(valores(HORAS.cita)[0]).toBe("12:20");
    expect(valores(HORAS.descarga)[1]).toBe("18:30");
    pulsar("Guardar correcciones");
    await waitFor(() => expect(envios()).toHaveLength(2));
    expect(envios()[1]!.cuerpo).toEqual({
      tramos: [{ id: 1002, descarga_programada: `${HOY}T18:30:00-06:00` }],
    });
  });

  it("R58/R62: si el tramo corregido ya no se puede corregir, dice qué cambio no se enviará y no lo manda", async () => {
    let guardado = viaje();
    const { envios } = servir(({ metodo, ruta }) => {
      if (ruta !== "/api/v2/viajes/201") return undefined;
      if (metodo === "GET") return bien({ viaje: guardado });
      if (envios().length > 1) return bien({ viaje: { id: 201, folio: "TN-48340" } });
      guardado = CON_TRAMO_TERMINADO;
      return falla(
        409,
        "estado_no_permite",
        "Este tramo ya terminó o se canceló: no se puede corregir.",
      );
    });
    await abrirViaje("corregir");
    escribir(HORAS.cita, "12:30", 0);
    escribir(HORAS.descarga, "18:30", 1);
    pulsar("Guardar correcciones");
    await screen.findByText(/Este tramo ya terminó/);
    pulsar("Volver a cargar");

    expect(await screen.findByText("Terminado o cancelado")).toBeTruthy();
    expect(screen.getByText(/Tramo 1: cita de carga 16 dic\. 12:30/)).toBeTruthy();
    expect(valores(HORAS.cita)[0]).toBe("12:00");
    pulsar("Guardar correcciones");
    await waitFor(() => expect(envios()).toHaveLength(2));
    expect(envios()[1]!.cuerpo).toEqual({
      tramos: [{ id: 1002, descarga_programada: `${HOY}T18:30:00-06:00` }],
    });
  });

  /** El viaje con los mismos datos del tramo 2 que cambia la persona, cambiados por otro. */
  const CAMBIADO_POR_OTRO = viaje({
    version: "v8",
    folio: "TN-48340-B",
    tramos: [
      tramo({ id: 1001, tramo_numero: 1 }),
      {
        ...TRAMO_2,
        destino: "San Juan del Río",
        descarga_programada: `${HOY}T19:00:00-06:00`,
        instrucciones: "Llamar antes",
      },
    ],
  });
  const EN_LOS_DOS_LADOS = /Alguien cambió los mismos datos que tú/;
  const VALORES_NUEVOS = "Tramo 2: destino «San Juan del Río», descarga 16 dic. 19:00";

  it("R9/R58: si la recarga trae otro valor en lo que cambió la persona, lo nombra con el valor nuevo", async () => {
    let guardado = viaje();
    const { envios } = servir(({ metodo, ruta, cabeceras }) => {
      if (ruta !== "/api/v2/viajes/201") return undefined;
      if (metodo === "GET") return bien({ viaje: guardado });
      if (cabeceras.get("If-Match") === '"v8"')
        return bien({ viaje: { id: 201, folio: "TN-48340" } });
      guardado = CAMBIADO_POR_OTRO;
      return falla(409, "conflicto", CONFLICTO);
    });
    await abrirViaje("corregir");
    escribir(/Destino/, "Toluca", 1);
    escribir(HORAS.descarga, "18:30", 1);
    pulsar("Guardar correcciones");
    await screen.findByText(CONFLICTO);
    pulsar("Volver a cargar");

    const aviso = await screen.findByText(EN_LOS_DOS_LADOS);
    // Solo lo que cambió en los dos lados: el folio y las instrucciones no los tocó.
    expect(screen.getByText(VALORES_NUEVOS)).toBeTruthy();
    expect(valores(/Folio/)).toEqual(["TN-48340-B"]);
    expect(valores(/Destino/)[1]).toBe("Toluca");
    expect(valores(HORAS.descarga)[1]).toBe("18:30");
    await waitFor(() => expect(document.activeElement?.contains(aviso)).toBe(true));

    pulsar("Guardar correcciones");
    await waitFor(() => expect(envios()).toHaveLength(2));
    expect(envios()[1]!.cuerpo).toEqual({
      tramos: [{ id: 1002, destino: "Toluca", descarga_programada: `${HOY}T18:30:00-06:00` }],
    });
  });

  it("R9/R58: si el viaje se refresca por detrás también lo dice, y no guarda encima hasta que se vea", async () => {
    let guardado = viaje();
    const { envios } = servir(({ metodo, ruta }) =>
      ruta !== "/api/v2/viajes/201"
        ? undefined
        : metodo === "GET"
          ? bien({ viaje: guardado })
          : bien({ viaje: { id: 201, folio: "TN-48340" } }),
    );
    const { queryClient } = await abrirViaje("corregir");
    escribir(/Folio/, "TN-9");
    escribir(/Destino/, "Toluca", 1);
    const destino = campos(/Destino/)[1]!;
    destino.focus();
    guardado = CAMBIADO_POR_OTRO;
    await refrescarPorDetras(queryClient);

    const aviso = await screen.findByText(EN_LOS_DOS_LADOS);
    expect(screen.getByText("Folio «TN-48340-B»")).toBeTruthy();
    expect(screen.getByText("Tramo 2: destino «San Juan del Río»")).toBeTruthy();
    expect(aviso.closest('[role="alert"]')).not.toBeNull();
    // No le quita el foco a quien está escribiendo.
    expect(document.activeElement).toBe(destino);
    expect(valores(/Folio/)).toEqual(["TN-9"]);

    // Escribir lo que ya dice el viaje resuelve ese dato.
    escribir(/Folio/, "TN-48340-B");
    expect(screen.queryByText("Folio «TN-48340-B»")).toBeNull();

    // El botón está al final: la primera vez lleva al aviso en lugar de enviar.
    pulsar("Guardar correcciones");
    await waitFor(() => expect(document.activeElement?.contains(aviso)).toBe(true));
    expect(envios()).toHaveLength(0);
    pulsar("Guardar correcciones");
    await waitFor(() => expect(envios()).toHaveLength(1));
    expect(envios()[0]!.cabeceras.get("If-Match")).toBe('"v8"');
    expect(envios()[0]!.cuerpo).toEqual({ tramos: [{ id: 1002, destino: "Toluca" }] });
  });

  it("R62: guardar sin haber cambiado nada lo explica y no manda la corrección", async () => {
    const { envios } = servir(({ metodo, ruta }) =>
      ruta === "/api/v2/viajes/201" && metodo === "GET" ? bien({ viaje: viaje() }) : undefined,
    );
    await abrirViaje("corregir");
    pulsar("Guardar correcciones");
    const aviso = await screen.findByText(/No hay cambios que guardar/);
    await waitFor(() => expect(document.activeElement?.contains(aviso)).toBe(true));
    expect(envios()).toHaveLength(0);

    // Al cambiar algo el aviso ya no dice la verdad: se quita.
    escribir(/Destino/, "Toluca", 1);
    await waitFor(() => expect(screen.queryByText(/No hay cambios que guardar/)).toBeNull());
    // Un espacio de más tampoco es un cambio.
    escribir(/Destino/, "Querétaro ", 1);
    pulsar("Guardar correcciones");
    await screen.findByText(/No hay cambios que guardar/);
    expect(envios()).toHaveLength(0);
  });

  it("R58: si al recargar el viaje ya no existe, lo dice sin ofrecer reintentar y conserva la captura", async () => {
    let existe = true;
    servir(({ metodo, ruta }) => {
      if (ruta !== "/api/v2/viajes/201") return undefined;
      if (metodo === "GET" && existe) return bien({ viaje: viaje() });
      existe = false;
      return falla(404, "no_encontrado", "No encontramos ese viaje.");
    });
    await abrirViaje("corregir");
    escribir(/Destino/, "Toluca", 1);
    pulsar("Guardar correcciones");
    await screen.findByText("No encontramos ese viaje.");
    pulsar("Volver a cargar");

    const aviso = await screen.findByText(
      "No encontramos ese viaje. Lo que capturaste ya no se puede guardar; sigue aquí por si quieres copiarlo.",
    );
    expect(screen.queryByRole("button", { name: /Volver a cargar|Reintentar/ })).toBeNull();
    expect(screen.queryByText(/vuelve a intentarlo/)).toBeNull();
    expect(screen.getByRole("link", { name: "Ir a Mis viajes" })).toBeTruthy();
    await waitFor(() => expect(document.activeElement?.contains(aviso)).toBe(true));
    expect(valores(/Destino/)[1]).toBe("Toluca");
  });

  it("R62: si el día cambió, al volver a cargar el tramo queda sin editar con su causa", async () => {
    servir(({ metodo, ruta }) => {
      if (ruta !== "/api/v2/viajes/201") return undefined;
      return metodo === "GET"
        ? bien({ viaje: viaje() })
        : falla(409, "fuera_de_ventana", "Este tramo se capturó otro día.");
    });
    await abrirViaje("corregir");
    escribir(HORAS.descarga, "18:30", 1);
    vi.setSystemTime(new Date("2026-12-17T00:05:00-06:00"));
    pulsar("Guardar correcciones");
    await screen.findByText("Este tramo se capturó otro día.");
    pulsar("Volver a cargar");
    expect(
      (await screen.findAllByText("Capturado otro día: pide una solicitud de edición")).length,
    ).toBe(2);
    expect(screen.getByText(/Tramo 2: descarga 16 dic\. 18:30/)).toBeTruthy();
  });

  it("R58/R61: al duplicar, que cambie el viaje copiado no borra la copia", async () => {
    let guardado = viaje();
    const { lecturasDeViaje } = servir(({ ruta }) =>
      ruta === "/api/v2/viajes/201" ? bien({ viaje: guardado }) : undefined,
    );
    const { queryClient } = montar("/planificar?duplicar=201");
    await screen.findByText(/Copia del viaje TN-48340/);
    escribir(/Folio/, "TN-2");
    escribir(/Fecha de inicio/, "2026-12-18");
    guardado = CON_TRAMO_TERMINADO;
    await refrescarPorDetras(queryClient);
    expect(lecturasDeViaje().length).toBeGreaterThan(1);
    expect(valores(/Folio/)).toEqual(["TN-2"]);
    expect(fechasDelTramo(1)).toEqual(Array(4).fill("2026-12-18"));
  });

  it("R58: con un envío incierto, «Reintentar» repite la misma petición aunque llegue otra versión", async () => {
    let guardado = viaje();
    const { envios } = servir(({ metodo, ruta }) => {
      if (ruta === "/api/v2/viajes/201") return bien({ viaje: guardado });
      if (metodo !== "POST" || ruta !== "/api/v2/viajes/201/tramos") return undefined;
      return envios().length === 1 ? "red" : bien({ viaje: { id: 201, folio: "TN-48340" } }, 201);
    });
    const { queryClient } = await abrirViaje("agregar-tramo");
    capturarTramoNuevo();
    pulsar("Enviar a monitoreo");
    await screen.findByText(SIN_CONEXION);
    // El primer intento sí llegó: el viaje ya trae el tramo y otra versión.
    guardado = viaje({
      version: "v8",
      tramos: [...viaje().tramos!, { ...TRAMO_2, id: 1003, tramo_numero: 3 }],
    });
    await refrescarPorDetras(queryClient);
    pulsar("Reintentar");
    await waitFor(() => expect(envios()).toHaveLength(2));
    const [primero, segundo] = envios();
    for (const cabecera of ["Idempotency-Key", "If-Match"])
      expect(segundo!.cabeceras.get(cabecera)).toBe(primero!.cabeceras.get(cabecera));
    expect(segundo!.cuerpo).toEqual(primero!.cuerpo);
  });

  it("R58: el aviso del envío fallido recibe el foco", async () => {
    servir(({ metodo }) => (metodo === "POST" ? "red" : undefined));
    await abrirCrear();
    llenarSinFechas();
    pulsar("Enviar a monitoreo");
    const aviso = await screen.findByText(SIN_CONEXION);
    await waitFor(() => expect(document.activeElement?.contains(aviso)).toBe(true));
    expect(document.activeElement).not.toBe(document.body);
  });

  it("R58: al corregir, un empalme lleva el foco a un aviso: «Unidad» no se puede editar ahí", async () => {
    const mensaje = "La unidad 101 ya tiene el viaje TN-9 en ese horario.";
    servir(({ metodo, ruta }) => {
      if (ruta !== "/api/v2/viajes/201") return undefined;
      return metodo === "GET" ? bien({ viaje: viaje() }) : falla(409, "empalme", mensaje);
    });
    await abrirViaje("corregir");
    escribir(HORAS.descarga, "18:30", 1);
    pulsar("Guardar correcciones");
    await waitFor(() => expect(document.activeElement?.textContent).toContain(mensaje));
    expect(campos(/^Unidad/)[0]!.getAttribute("aria-invalid")).toBe("true");
  });
});

describe("Cambiar de modo o de viaje", () => {
  const irAlRiel = () =>
    fireEvent.click(
      within(screen.getByRole("navigation", { name: "Navegación principal" })).getByRole("link", {
        name: "Planificar viaje",
      }),
    );
  const conViaje = () =>
    servir(({ ruta }) => (ruta === "/api/v2/viajes/201" ? bien({ viaje: viaje() }) : undefined));

  it("R51: de «Corregir» a «Planificar viaje» el formulario empieza limpio", async () => {
    conViaje();
    const { router } = await abrirViaje("corregir");
    irAlRiel();
    await waitFor(() => expect(router.state.location.href).toBe("/planificar"));
    await screen.findByRole("button", { name: "Enviar a monitoreo" });
    expect(valores(/Folio/)).toEqual([""]);
    expect(valores(/Origen/)).toEqual([""]);
    expect(campos(/Folio/)[0]!.disabled).toBe(false);
  });

  it("R51/R60: tras «Salir sin enviar» empieza limpio y la siguiente salida vuelve a preguntar", async () => {
    conViaje();
    await abrirViaje("corregir");
    escribir(/Folio/, "TN-OTRO");
    irAlRiel();
    await screen.findByRole("dialog");
    pulsar("Salir sin enviar");
    await screen.findByRole("button", { name: "Enviar a monitoreo" });
    expect(valores(/Folio/)).toEqual([""]);

    escribir(/Folio/, "TN-3");
    fireEvent.click(screen.getByRole("link", { name: "Volver a Mis viajes" }));
    expect(await screen.findByText("¿Salir sin enviar el viaje?")).toBeTruthy();
  });

  it("R60: elegir «Planificar viaje» estando ahí no pregunta ni borra lo capturado", async () => {
    servir();
    await abrirCrear();
    escribir(/Folio/, "TN-3");
    await act(async () => {
      irAlRiel();
      await new Promise((listo) => setTimeout(listo, 50));
    });
    expect(screen.queryByText("¿Salir sin enviar el viaje?")).toBeNull();
    expect(valores(/Folio/)).toEqual(["TN-3"]);
  });
});

describe("Cerrar sesión con cambios sin enviar", () => {
  const cerrarSesion = async () => {
    await userEvent.click(screen.getByRole("button", { name: "Menú de la cuenta" }));
    fireEvent.click(await screen.findByRole("menuitem", { name: "Cerrar sesión" }));
  };

  it("R60: pregunta antes de cerrarla; «Seguir capturando» conserva la sesión y la captura", async () => {
    servir();
    const { router } = await abrirCrear();
    escribir(/Folio/, "TN-3");
    await cerrarSesion();
    expect(await screen.findByText("¿Salir sin enviar el viaje?")).toBeTruthy();
    expect(falso.signOut).not.toHaveBeenCalled();
    pulsar("Seguir capturando");
    await waitFor(() => expect(screen.queryByRole("dialog")).toBeNull());
    expect(falso.signOut).not.toHaveBeenCalled();
    expect(router.state.location.pathname).toBe("/planificar");
    expect(valores(/Folio/)).toEqual(["TN-3"]);

    await cerrarSesion();
    fireEvent.click(await screen.findByRole("button", { name: "Salir sin enviar" }));
    await waitFor(() => expect(router.state.location.pathname).toBe("/entrar"));
    expect(falso.signOut).toHaveBeenCalledTimes(1);
  });

  it("R60: sin cambios, o ya en otra pantalla, la cierra sin preguntar", async () => {
    servir();
    const { router } = await abrirCrear();
    escribir(/Folio/, "TN-3");
    fireEvent.click(screen.getByRole("link", { name: "Volver a Mis viajes" }));
    fireEvent.click(await screen.findByRole("button", { name: "Salir sin enviar" }));
    await waitFor(() => expect(router.state.location.pathname).toBe("/mis-viajes"));
    await cerrarSesion();
    await waitFor(() => expect(falso.signOut).toHaveBeenCalledTimes(1));
    expect(screen.queryByText("¿Salir sin enviar el viaje?")).toBeNull();
  });
});

describe("Catálogos y disponibilidad que fallan", () => {
  it("R52: si fallan unidades y operadores lo dice con «Reintentar», sin afirmar que no hay", async () => {
    let caidos = true;
    servir(({ ruta }) =>
      caidos && /^\/api\/v2\/(unidades|operadores)/.test(ruta)
        ? falla(500, "error_interno", "Ocurrió un error inesperado.")
        : undefined,
    );
    montar("/planificar");
    await screen.findByText("No se pudieron cargar las unidades ni los operadores.");
    expect(screen.queryByText(/Este cliente no tiene/)).toBeNull();

    caidos = false;
    pulsar("Reintentar");
    expect(await screen.findByRole("option", { name: "101 · ABC-1" })).toBeTruthy();
    expect(document.activeElement).toBe(campos(/^Unidad/)[0]);
    expect(await screen.findByRole("option", { name: "Juan Pérez" })).toBeTruthy();
    expect(screen.queryByText(/No se pudieron cargar/)).toBeNull();
  });

  it("R56: si falla la consulta de empalmes, deja de decir «Comprobando…» y ofrece «Reintentar»", async () => {
    let caida = true;
    servir(({ ruta }) =>
      caida && ruta.startsWith("/api/v2/empalmes")
        ? falla(500, "error_interno", "Ocurrió un error inesperado.")
        : undefined,
    );
    await abrirCrear();
    llenarSinFechas();
    const validaciones = screen.getByRole("region", { name: "Validaciones" });
    await within(validaciones).findByText("No se pudo comprobar la disponibilidad.");
    expect(validaciones.textContent).not.toContain("Comprobando");
    caida = false;
    fireEvent.click(within(validaciones).getByRole("button", { name: "Reintentar" }));
    expect(await within(validaciones).findByText("Unidad y operador disponibles")).toBeTruthy();
  });

  it("R58: al crear, «Volver a cargar» refresca unidades y operadores, no un viaje inexistente", async () => {
    let unidades = UNIDADES;
    const { peticiones } = servir(({ metodo, ruta }) => {
      if (ruta.startsWith("/api/v2/unidades")) return bien({ unidades });
      if (metodo !== "POST") return undefined;
      unidades = [UNIDADES[1]!];
      return falla(404, "no_encontrado", "No encontramos esa unidad.");
    });
    await abrirCrear();
    llenarSinFechas();
    pulsar("Enviar a monitoreo");
    await screen.findByText("No encontramos esa unidad.");
    const antes = peticiones.length;
    pulsar("Volver a cargar");
    await waitFor(() => expect(screen.queryByRole("option", { name: "101 · ABC-1" })).toBeNull());
    const nuevas = peticiones.slice(antes).map((p) => p.ruta);
    expect(nuevas).toContain("/api/v2/unidades?cliente=1");
    expect(nuevas).toContain("/api/v2/operadores?cliente=1");
    expect(nuevas.join(" ")).not.toContain("undefined");
    // La unidad elegida ya no existe: hay que elegir otra, y lo demás sigue.
    expect(await screen.findByText("Elige una unidad.")).toBeTruthy();
    expect(valores(/Folio/)).toEqual(["TN-1"]);
    expect(valores(HORAS.salida)).toEqual(["08:40"]);
  });

  it("R58: el 409 de empalme del operador cae en «Operador» y se quita al cambiar de unidad", async () => {
    const mensaje = "El operador Juan Pérez ya tiene el viaje TN-9 en ese horario.";
    servir(({ metodo }) => (metodo === "POST" ? falla(409, "empalme", mensaje) : undefined));
    await abrirCrear();
    llenarSinFechas();
    pulsar("Enviar a monitoreo");
    const operador = campos(/^Operador/)[0]!;
    await waitFor(() => expect(operador.getAttribute("aria-invalid")).toBe("true"));
    expect(campos(/^Unidad/)[0]!.getAttribute("aria-invalid")).toBeNull();
    await waitFor(() => expect(document.activeElement).toBe(operador));
    expect(
      within(screen.getByRole("region", { name: "Validaciones" })).getByText(mensaje),
    ).toBeTruthy();

    escribir(/^Unidad/, "12");
    expect(operador.value).toBe("6");
    expect(operador.getAttribute("aria-invalid")).toBeNull();
    expect(screen.queryByText(mensaje)).toBeNull();
  });
});

describe("Quitar un tramo", () => {
  it("R53/R63: el foco va al tramo anterior, y al quitar el primero, al que queda primero", async () => {
    servir();
    await abrirCrear();
    pulsar("Agregar tramo");
    pulsar("Agregar tramo");
    pulsar("Quitar tramo 3");
    expect(document.activeElement).toBe(screen.getByRole("heading", { name: "Tramo 2" }));
    pulsar("Quitar tramo 1");
    expect(document.activeElement).toBe(screen.getByRole("heading", { name: "Tramo 1" }));
  });

  it("R55/R58: los errores y los campos tocados siguen a su tramo al quitar uno intermedio", async () => {
    const mensaje = "Revisa «tramos[3].origen»: tiene un formato incorrecto.";
    servir(({ metodo }) =>
      metodo === "POST" ? falla(400, "datos_invalidos", mensaje) : undefined,
    );
    await abrirCrear();
    llenarSinFechas();
    for (const [indice, hora] of [
      [1, ["19:00", "19:30", "20:00", "20:30"]],
      [2, ["21:00", "21:30", "22:00", "22:30"]],
    ] as const) {
      pulsar("Agregar tramo");
      escribir(/Origen/, `Origen ${indice + 1}`, indice);
      escribir(/Destino/, `Destino ${indice + 1}`, indice);
      escribirHoras([...hora], indice);
    }
    pulsar("Enviar a monitoreo");
    await waitFor(() => expect(campos(/Origen/)[2]!.getAttribute("aria-invalid")).toBe("true"));

    // El destino del tramo 2 queda vacío y tocado; al quitar ese tramo, ni su
    // error pasa al siguiente ni el tramo 3 pierde el suyo.
    escribir(/Destino/, "", 1);
    fireEvent.blur(campos(/Destino/)[1]!);
    pulsar("Quitar tramo 2");
    expect(valores(/Origen/)).toEqual(["Patio León", "Origen 3"]);
    expect(campos(/Origen/)[1]!.getAttribute("aria-invalid")).toBe("true");
    expect(campos(/Origen/)[0]!.getAttribute("aria-invalid")).toBeNull();
    escribir(/Destino/, "", 1);
    expect(campos(/Destino/)[1]!.getAttribute("aria-invalid")).toBeNull();
  });
});

describe("Etiquetas de los campos", () => {
  it("R52/R53: fecha y hora de cada horario, también el regreso, muestran su etiqueta", async () => {
    servir();
    await abrirCrear();
    await userEvent.click(screen.getByRole("checkbox", { name: /Requiere regreso a origen/ }));
    const tramo1 = screen.getByRole("region", { name: "Tramo 1" });
    const etiquetas = [...tramo1.querySelectorAll("fieldset label")].filter((etiqueta) =>
      /\((fecha|hora)\)/.test(etiqueta.textContent ?? ""),
    );
    expect(etiquetas).toHaveLength(10);
    for (const etiqueta of etiquetas)
      expect(etiqueta.classList.contains("sr-only"), etiqueta.textContent ?? "").toBe(false);
  });

  it("R52: la hora de Ciudad de México se dice una vez y describe a «Datos generales»", async () => {
    servir();
    await abrirCrear();
    const ayuda = screen.getByText("Horarios en hora de Ciudad de México");
    const datos = screen.getByRole("region", { name: "Datos generales" });
    expect(ayuda.id).not.toBe("");
    expect(datos.getAttribute("aria-describedby")).toBe(ayuda.id);
  });
});

describe("Revisión cruzada: errores que ya no valen y permiso perdido", () => {
  const DOS_CLIENTES = bien({
    usuario: {
      nombre: "Ana Pérez",
      correo: "ana@example.com",
      rol: "cliente_editor",
      clientes: [
        { id: 1, nombre: "Transportes Uno" },
        { id: 2, nombre: "Transportes Dos" },
      ],
    },
  });

  it("R54/R58: elegir una ruta frecuente quita los errores de la API en lo que rellena", async () => {
    const mensaje = "Revisa «tramos[1].origen»: tiene un formato incorrecto.";
    servir(({ metodo, ruta }) => {
      if (metodo === "POST") return falla(400, "datos_invalidos", mensaje);
      if (!ruta.startsWith("/api/v2/rutas-frecuentes")) return undefined;
      const lugares = { origen: "Silao", lugar_carga: "", destino: "Toluca", instrucciones: "" };
      const ruta7 = { id: 7, ruta: "Silao → Toluca", etiqueta: "Silao → Toluca", ...lugares };
      return bien({ rutas: [{ ...ruta7, veces_usada: 3 }], total: 1 });
    });
    await abrirCrear();
    llenarSinFechas();
    pulsar("Enviar a monitoreo");
    await screen.findByText(mensaje);

    fireEvent.focus(screen.getByLabelText("Ruta frecuente"));
    fireEvent.click(await screen.findByRole("button", { name: /^Silao → Toluca/ }));
    expect(valores(/Origen/)).toEqual(["Silao"]);
    expect(screen.queryByText(mensaje)).toBeNull();
  });

  it.each(["unidad_id", "operador_id"])(
    "R52/R58: cambiar de cliente quita el error de la API en «%s»",
    async (campo) => {
      const mensaje = `Revisa «${campo}»: tiene un formato incorrecto.`;
      servir(({ metodo, ruta }) =>
        ruta === YO
          ? DOS_CLIENTES
          : metodo === "POST"
            ? falla(400, "datos_invalidos", mensaje)
            : undefined,
      );
      await abrirCrear();
      llenarSinFechas();
      pulsar("Enviar a monitoreo");
      await screen.findByText(mensaje);
      escribir(/^Cliente/, "2");
      expect(screen.queryByText(mensaje)).toBeNull();
    },
  );

  it("R52/R58: cambiar de cliente quita el empalme del envío anterior", async () => {
    const mensaje = "La unidad 101 ya tiene el viaje TN-9 en ese horario.";
    servir(({ metodo, ruta }) =>
      ruta === YO ? DOS_CLIENTES : metodo === "POST" ? falla(409, "empalme", mensaje) : undefined,
    );
    await abrirCrear();
    llenarSinFechas();
    pulsar("Enviar a monitoreo");
    await waitFor(() => expect(screen.getAllByText(mensaje)).toHaveLength(2));
    escribir(/^Cliente/, "2");
    expect(screen.queryByText(mensaje)).toBeNull();
  });

  it("R50/R58: si pierde el permiso al enviar, consulta la sesión, lo explica y conserva la captura", async () => {
    let rol: "cliente_editor" | "cliente_lector" = "cliente_editor";
    const { peticiones } = servir(({ metodo, ruta }) => {
      if (ruta === YO) return yo(rol) as Respuesta;
      if (metodo !== "POST") return undefined;
      rol = "cliente_lector";
      return falla(403, "sin_permiso", "Tu usuario no tiene permiso para hacer esto.");
    });
    const consultas = () => peticiones.filter(({ ruta }) => ruta === YO).length;
    const { router } = await abrirCrear();
    llenarSinFechas();
    const antes = consultas();
    pulsar("Enviar a monitoreo");
    const aviso = await screen.findByText(
      /Tu usuario solo puede consultar viajes\. Pide a un usuario editor de tu empresa que programe el viaje\./,
    );
    expect(aviso.textContent).toContain("Lo que capturaste sigue aquí");
    expect(consultas()).toBe(antes + 1);
    await waitFor(() => expect(document.activeElement?.contains(aviso)).toBe(true));
    expect(valores(/Folio/)).toEqual(["TN-1"]);
    expect(valores(HORAS.salida)).toEqual(["08:40"]);

    // Al salir, el portal ya se ve como corresponde al rol nuevo.
    fireEvent.click(screen.getByRole("link", { name: "Volver a Mis viajes" }));
    fireEvent.click(await screen.findByRole("button", { name: "Salir sin enviar" }));
    await waitFor(() => expect(router.state.location.pathname).toBe("/mis-viajes"));
    await waitFor(() =>
      expect(screen.queryByRole("link", { name: "Planificar viaje" })).toBeNull(),
    );
  });

  it("R50/R60: sin el permiso, elegir «Planificar viaje» pregunta antes de quitar lo capturado", async () => {
    let rol: "cliente_editor" | "cliente_lector" = "cliente_editor";
    const { peticiones } = servir(({ metodo, ruta }) => {
      if (ruta === YO) return yo(rol) as Respuesta;
      if (metodo !== "POST") return undefined;
      rol = "cliente_lector";
      return falla(403, "sin_permiso", "Tu usuario no tiene permiso para hacer esto.");
    });
    const alRiel = () =>
      fireEvent.click(
        within(screen.getByRole("navigation", { name: "Navegación principal" })).getByRole("link", {
          name: "Planificar viaje",
        }),
      );
    await abrirCrear();
    llenarSinFechas();
    pulsar("Enviar a monitoreo");
    await screen.findByText(/Lo que capturaste sigue aquí/);

    alRiel();
    await screen.findByText("¿Salir sin enviar el viaje?");
    pulsar("Seguir capturando");
    await waitFor(() => expect(screen.queryByRole("dialog")).toBeNull());
    expect(valores(/Folio/)).toEqual(["TN-1"]);
    expect(valores(HORAS.salida)).toEqual(["08:40"]);

    // Si le devuelven el permiso, envía sin volver a capturar; si no, al volver a
    // fallar sigue sin perder nada.
    pulsar("Enviar a monitoreo");
    await waitFor(() => expect(peticiones.filter((p) => p.metodo === "POST")).toHaveLength(2));
    expect(valores(/Folio/)).toEqual(["TN-1"]);
  });

  it("R50/R60: sin el permiso, «Salir sin enviar» deja el estado «Sin permiso»", async () => {
    let rol: "cliente_editor" | "cliente_lector" = "cliente_editor";
    servir(({ ruta }) => (ruta === YO ? (yo(rol) as Respuesta) : undefined));
    const { router, queryClient } = await abrirCrear();
    const volverAConsultar = async () => {
      rol = "cliente_lector";
      await act(async () => {
        await queryClient.invalidateQueries({ queryKey: ["sesion"] });
        await router.invalidate();
      });
    };
    escribir(/Folio/, "TN-3");
    await volverAConsultar();
    // Nadie había enviado nada: el aviso dice por qué se pregunta.
    expect(await screen.findByText(/Lo que capturaste sigue aquí/)).toBeTruthy();
    fireEvent.click(await screen.findByRole("button", { name: "Salir sin enviar" }));
    expect(await screen.findByText("Sin permiso")).toBeTruthy();
    expect(screen.queryByLabelText(/Folio/)).toBeNull();
    expect(screen.queryByRole("dialog")).toBeNull();
  });

  it("R50: si pierde el permiso sin haber capturado nada, ve «Sin permiso» sin que se le pregunte", async () => {
    let rol: "cliente_editor" | "cliente_lector" = "cliente_editor";
    servir(({ ruta }) => (ruta === YO ? (yo(rol) as Respuesta) : undefined));
    const { router, queryClient } = await abrirCrear();
    rol = "cliente_lector";
    await act(async () => {
      await queryClient.invalidateQueries({ queryKey: ["sesion"] });
      await router.invalidate();
    });
    expect(await screen.findByText("Sin permiso")).toBeTruthy();
    expect(screen.queryByText("¿Salir sin enviar el viaje?")).toBeNull();
  });

  it("R58: un 403 con el rol de editor vigente, o sin poder consultar la sesión, muestra el mensaje de la API", async () => {
    const mensaje = "Tu usuario no tiene permiso para hacer esto.";
    let caida = false;
    servir(({ metodo, ruta }) => {
      if (ruta === YO && caida) return "red";
      return metodo === "POST" ? falla(403, "sin_permiso", mensaje) : undefined;
    });
    await abrirCrear();
    llenarSinFechas();
    for (const sinRed of [false, true]) {
      caida = sinRed;
      pulsar("Enviar a monitoreo");
      await waitFor(() => expect(document.activeElement?.textContent).toBe(mensaje));
      expect(valores(/Folio/)).toEqual(["TN-1"]);
    }
  });

  it.each([
    [403, "sin_acceso", "/sin-acceso"],
    [401, "sin_sesion", "/entrar"],
  ])(
    "R58/R60: con un %i %s al enviar, la aplicación va a %s sin preguntar",
    async (estado, codigo, destino) => {
      servir(({ metodo }) => (metodo === "POST" ? falla(estado, codigo, "") : undefined));
      const { router } = await abrirCrear();
      llenarSinFechas();
      pulsar("Enviar a monitoreo");
      await waitFor(() => expect(router.state.location.pathname).toBe(destino));
      expect(screen.queryByText("¿Salir sin enviar el viaje?")).toBeNull();
    },
  );
});

describe("Lo que cuidan los topes y el resumen", () => {
  it("R42/R59: con la escritura apagada, ni Enter ni «Reintentar» mandan nada", async () => {
    let apagada = false;
    const { envios } = servir(({ metodo, ruta }) => {
      if (metodo === "POST") return "red";
      return ruta === "/api/v2/fase" && apagada
        ? bien({
            escritura_nativa: false,
            solo_lectura: true,
            ultimo_refresco: `${HOY}T09:00:00-06:00`,
            atrasado: false,
          })
        : undefined;
    });
    const { queryClient } = await abrirCrear();
    llenarSinFechas();
    pulsar("Enviar a monitoreo");
    await screen.findByRole("button", { name: "Reintentar" });
    expect(envios()).toHaveLength(1);

    // La escritura se apaga con el reintento pendiente.
    apagada = true;
    await act(() => queryClient.invalidateQueries());
    const enviar = screen.getByRole("button", { name: "Enviar a monitoreo" }) as HTMLButtonElement;
    await waitFor(() => expect(enviar.disabled).toBe(true));
    for (const intentar of [
      () => pulsar("Reintentar"),
      () => fireEvent.submit(campos(/Folio/)[0]!.form!),
    ])
      await act(async () => {
        intentar();
        await new Promise((listo) => setTimeout(listo, 50));
      });
    expect(envios()).toHaveLength(1);
    expect(valores(/Folio/)).toEqual(["TN-1"]);
  });

  it("R53: dos pulsaciones seguidas con 19 tramos dejan 20, no 21", async () => {
    servir();
    await abrirCrear();
    for (let i = 0; i < 18; i++) pulsar("Agregar tramo");
    const agregar = screen.getByRole("button", { name: "Agregar tramo" });
    // Las dos llegan antes de que el botón se deshabilite.
    act(() => {
      agregar.click();
      agregar.click();
    });
    expect(screen.getAllByRole("heading", { name: /^Tramo \d+$/ })).toHaveLength(20);
    // Son 20 tramos dibujados: con el equipo cargado pasa de 5 s.
  }, 20_000);

  it("R56: el resumen nombra cada tramo con su número y su ruta", async () => {
    servir();
    await abrirCrear();
    llenarSinFechas();
    pulsar("Agregar tramo");
    escribir(/Origen/, "Celaya", 1);
    escribir(/Destino/, "Toluca", 1);
    const resumen = within(screen.getByRole("region", { name: "Resumen del viaje" }));
    expect(resumen.getAllByRole("listitem").map((tramo) => tramo.textContent)).toEqual([
      expect.stringMatching(/^Tramo 1: Patio León → Patio Querétaro/),
      expect.stringMatching(/^Tramo 2: Celaya → Toluca/),
    ]);
  });
});
