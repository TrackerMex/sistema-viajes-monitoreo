// @vitest-environment happy-dom
import { fireEvent, screen, waitFor, within } from "@testing-library/react";
import { beforeEach, expect, it, vi } from "vitest";
import { falso } from "../auth/prueba/clerk-falso";
import {
  YO,
  error,
  fetchFalso,
  montar,
  respuestas,
  rutasPedidas,
  usarEntornoDePrueba,
  yo,
} from "../auth/prueba/entorno";
import type { Viaje } from "../dominio/viajes";
import {
  RUTA_CONTADOR_INCIDENCIAS as contador,
  RUTA_FASE as fase,
  RUTA_EVENTOS,
  RUTA_MENSAJES,
  RUTA_PLANIFICACIONES,
  responderMensajesVacios,
  responderPlanificacionesVacias,
} from "./prueba/marco";

vi.mock("@clerk/react", async () => (await import("../auth/prueba/clerk-falso")).moduloFalso);
vi.mock("./MapaTracker", async () => {
  const { createElement: h } = await import("react");
  interface MarcadorStub {
    id: string | number;
    economico: string;
    estadoTexto: string;
  }
  const Mapa = (props: {
    marcadores?: MarcadorStub[] | undefined;
    etiqueta?: string | undefined;
  }) =>
    h(
      "section",
      { "aria-label": props.etiqueta ?? "Mapa" },
      h(
        "ul",
        { "aria-label": "Leyenda del mapa" },
        ["En tiempo", "En riesgo", "Con retraso", "Detenido", "Sin GPS"].map((texto) =>
          h("li", { key: texto }, texto),
        ),
      ),
      h(
        "ul",
        null,
        (props.marcadores ?? []).map((m) =>
          h("li", { key: String(m.id) }, `${m.economico} · ${m.estadoTexto}`),
        ),
      ),
    );
  return { default: Mapa, MapaTracker: Mapa, LEYENDA_MAPA: [] };
});

usarEntornoDePrueba();
const ruta = "/viajes/812345";
const detalle = "/api/v2" + ruta;
const conversacion = detalle + "/mensajes?limite=50";
const mapaDetalle = detalle + "/mapa";
const cuerpoMapaDetalle = {
  viaje_id: 812345,
  folio: "T-901",
  economico: "T-21",
  estado_viaje: "en_curso",
  con_retraso: false,
  geocodificado: true,
  aviso_ruta: null,
  gps: {
    lat: 21.1236,
    lng: -101.6821,
    velocidad: 72.5,
    rumbo: 135,
    detenido: false,
    ts: "2026-12-16T16:55:00Z",
  },
  eta: "2026-12-16T19:10:00Z",
  km_restantes: 184.2,
  avance_pct: 64,
  paradas: [
    { tipo: "origen", etiqueta: "León", lat: 21.1167, lng: -101.6833 },
    { tipo: "destino", etiqueta: "Toluca", lat: 19.2826, lng: -99.6557 },
  ],
  traza_real: [
    [-101.6833, 21.1167],
    [-101.6821, 21.1236],
  ],
  tramo_programado: [
    [-101.6821, 21.1236],
    [-99.6557, 19.2826],
  ],
};
const copia = (ultimo_refresco: string) => ({
  estado: 200,
  cuerpo: { escritura_nativa: false, solo_lectura: true, ultimo_refresco, atrasado: false },
});
const fecha = "2026-12-16T17:00:00Z";
const viaje: Viaje = {
  id: 812345,
  cliente_id: 3,
  cliente_nombre: "Transportes Centro",
  unidad_id: 4,
  operador: "Ana Ruiz",
  placas: "MX-115",
  economico: "T-21",
  folio: "T-901",
  estado: "en_curso",
  con_incidencias: false,
  con_retraso: false,
  created_at: fecha,
  updated_at: fecha,
  es_multi_dia: false,
  fecha_inicio: "2026-12-16",
  total_tramos: 2,
  tramos_completados: 1,
  tramos: [1, 2].map((n) => ({
    id: n,
    viaje_id: 812345,
    tramo_numero: n,
    estado: n === 1 ? "completado" : "en_curso",
    origen: "León",
    destino: n === 1 ? "Puebla" : "Toluca",
    operador_monitoreo: "GEO-04",
    requiere_regreso_origen: false,
    es_favorito: false,
    es_ruta_frecuente: false,
    veces_usada: 0,
    con_retraso: false,
    incidencias: [],
    created_at: fecha,
    updated_at: fecha,
    descarga_programada: fecha,
    instrucciones: "Andén " + n,
  })),
};
const ok = { estado: 200, cuerpo: { viaje } };
beforeEach(() => {
  vi.setSystemTime(new Date(fecha));
  respuestas.set(YO, yo("monitorista"));
  respuestas.set(fase, copia("2026-12-16T16:57:00Z"));
  responderPlanificacionesVacias();
  responderMensajesVacios();
  respuestas.set(conversacion, {
    estado: 200,
    cuerpo: { mensajes: [], total: 0, pagina: 1, limite: 100 },
  });
  respuestas.set(detalle, ok);
  respuestas.set(mapaDetalle, { estado: 200, cuerpo: cuerpoMapaDetalle });
});

it("R1 R6 R7 R8 R14 R19 pide el detalle con token y muestra el folio, unidad y cita sin exponer el id", async () => {
  montar(ruta);
  await screen.findByRole("heading", { name: "Viaje T-901" }, { timeout: 4000 });
  await screen.findByText("Solo lectura. Datos de las 10:57 (hace 3 min).");
  expect(rutasPedidas().sort()).toEqual(
    [
      YO,
      detalle,
      fase,
      contador,
      RUTA_PLANIFICACIONES,
      RUTA_MENSAJES,
      RUTA_EVENTOS,
      conversacion,
      mapaDetalle,
    ].sort(),
  );
  const init = fetchFalso.mock.calls.find(([url]) => url === detalle)?.[1];
  expect(init?.method).toBe("GET");
  expect(new Headers(init?.headers).get("Authorization")).toBe("Bearer token-de-prueba-1");
  expect(screen.getByText("VIAJES / Transportes Centro")).toBeTruthy();
  expect(screen.getByRole("link", { name: "Volver a Viajes" }).getAttribute("href")).toBe(
    "/viajes",
  );
  const tarjeta = within(screen.getByRole("region", { name: "Viaje destacado" }));
  for (const texto of ["T-901", "León → Toluca", "Cita", "Ana Ruiz"])
    expect(tarjeta.getByText(texto)).toBeTruthy();
  expect(tarjeta.getAllByText("Sin GPS").length).toBeGreaterThan(0);
  expect(tarjeta.queryByRole("link")).toBeNull();
  expect(tarjeta.getByAltText("").getAttribute("src")).toBe("/tracto.webp");
  expect(document.body.textContent).toContain("MX-115");
  expect(document.body.textContent).toContain("GEO-04");
  expect(document.body.textContent).not.toMatch(
    /812345|Registrar|Ver en mapa|Añadir nota|Avisar al cliente|Revisar propuesta|Compartir ETA/,
  );
  // La conversación del viaje (23) sí está en el detalle, con su vacío.
  expect(screen.getByRole("region", { name: "Mensajes del viaje" })).toBeTruthy();
  expect(screen.getByText("Aún no hay mensajes en este viaje.")).toBeTruthy();
  // Y monitoreo puede avisar al operador desde aquí (23, R11).
  expect(screen.getByRole("button", { name: "Avisar al operador por WhatsApp" })).toBeTruthy();
});

it("R12: el detalle muestra el mapa del trayecto con leyenda y la ETA", async () => {
  montar(ruta);
  await screen.findByRole("heading", { name: "Viaje T-901" }, { timeout: 4000 });
  const mapa = within(await screen.findByRole("region", { name: "Mapa del viaje" }));
  expect(mapa.getByText("En tiempo")).toBeTruthy();
  expect(mapa.getByText(/ETA/)).toBeTruthy();
  expect(mapa.getByText(/184.2 km restantes/)).toBeTruthy();
  expect(rutasPedidas()).toContain(mapaDetalle);
});

it("R2 sin sesión solo hay ingreso", async () => {
  falso.poner({ isSignedIn: false, sessionId: null });
  montar(ruta);
  await screen.findByText("Formulario de Clerk");
  expect(rutasPedidas()).toEqual([]);
});
it("R2 sin doble factor no consulta el viaje", async () => {
  respuestas.set(YO, error(403, "doble_factor_requerido"));
  montar(ruta);
  await screen.findByText("Activa el doble factor");
  expect(rutasPedidas()).toEqual([YO]);
});
it("R2 si vence al consultar cierra una vez", async () => {
  respuestas.set(detalle, error(401, "sin_sesion"));
  montar(ruta);
  await screen.findByText("Formulario de Clerk");
  expect(falso.signOut).toHaveBeenCalledTimes(1);
});
it("R3 reserva cabecera, tarjeta y tabla mientras se consulta la fase", async () => {
  respuestas.set(detalle, "pendiente");
  montar(ruta);
  await screen.findByText("Cargando el viaje");
  expect(document.querySelectorAll('[data-slot="skeleton"]').length).toBeGreaterThanOrEqual(3);
  expect(rutasPedidas().sort()).toEqual(
    [YO, detalle, fase, contador, RUTA_PLANIFICACIONES, RUTA_MENSAJES, RUTA_EVENTOS].sort(),
  );
});
it("R4 el reintento conserva el foco en otro fallo y repite solo el detalle", async () => {
  respuestas.set(detalle, "red");
  montar(ruta);
  await screen.findByText("No se pudo cargar el viaje. Revisa tu conexión y vuelve a intentarlo.");
  const boton = screen.getByRole("button", { name: "Reintentar" });
  boton.focus();
  respuestas.set(detalle, error(503, "base_no_disponible"));
  fireEvent.click(boton);
  await waitFor(() => expect(rutasPedidas().filter((url) => url === detalle)).toHaveLength(2));
  await waitFor(() => expect(boton.getAttribute("aria-busy")).toBeNull());
  expect(document.activeElement).toBe(boton);
  respuestas.set(detalle, ok);
  respuestas.set(mapaDetalle, { estado: 200, cuerpo: cuerpoMapaDetalle });
  fireEvent.click(boton);
  await screen.findByText("Viaje T-901");
  expect(rutasPedidas().sort()).toEqual(
    [
      YO,
      fase,
      contador,
      RUTA_PLANIFICACIONES,
      RUTA_MENSAJES,
      RUTA_EVENTOS,
      conversacion,
      detalle,
      detalle,
      detalle,
      mapaDetalle,
    ].sort(),
  );
});
it.each(["812345", "0", "-2", "abc", "1.2", "1e3", "9007199254740993"])(
  "R5 R15 respuesta uniforme para %s sin consultar ids inválidos",
  async (id) => {
    respuestas.set(detalle, error(404, "no_encontrado"));
    montar("/viajes/" + id);
    await screen.findByText("No encontramos ese viaje.");
    expect(screen.getByRole("link", { name: "Volver a Viajes" })).toBeTruthy();
    expect(document.body.textContent).not.toMatch(/812345|T-901|mensaje de la API/);
    expect(rutasPedidas().sort()).toEqual(
      (id === "812345"
        ? [YO, fase, detalle, contador, RUTA_PLANIFICACIONES, RUTA_MENSAJES, RUTA_EVENTOS]
        : [YO, fase, contador, RUTA_PLANIFICACIONES, RUTA_MENSAJES, RUTA_EVENTOS]
      ).sort(),
    );
  },
);
it.each(["cliente_editor", "cliente_lector"] as const)(
  "R15 R16 un %s no carga el detalle de monitoreo",
  async (rol) => {
    respuestas.set(YO, yo(rol));
    montar(ruta);
    await screen.findByText("Sin permiso");
    expect(screen.getByRole("link", { name: "Ir a Mis viajes" })).toBeTruthy();
    expect(rutasPedidas()).toEqual([YO]);
  },
);
it("R9 el tramo inválido usa el activo y cambiarlo conserva el viaje en caché", async () => {
  const { router } = montar(ruta + "?tramo=99");
  await screen.findByText("Andén 2");
  fireEvent.click(screen.getByText("Tramo 1"));
  await screen.findByText("Andén 1");
  expect(router.state.location.searchStr).toBe("?tramo=1");
  expect(rutasPedidas().sort()).toEqual(
    [
      YO,
      detalle,
      fase,
      contador,
      RUTA_PLANIFICACIONES,
      RUTA_MENSAJES,
      RUTA_EVENTOS,
      conversacion,
      mapaDetalle,
    ].sort(),
  );
});

it.each([
  [2, "Tramo 2 de 2"],
  [4, "Tramo 4 · 2 tramos visibles"],
] as const)(
  "R7 R11 el tramo %s cuenta los cancelados y conserva su número si hay huecos",
  async (numero, leyenda) => {
    const tramos =
      viaje.tramos?.map((t) =>
        t.tramo_numero === 1
          ? { ...t, estado: "cancelado" as const }
          : { ...t, tramo_numero: numero },
      ) ?? [];
    respuestas.set(detalle, {
      estado: 200,
      cuerpo: { viaje: { ...viaje, total_tramos: 1, tramos } },
    });
    montar(ruta);
    const ficha = await screen.findByRole("region", { name: "Viaje destacado" });
    expect(ficha.textContent).toContain(leyenda);
  },
);

it("R22 R24 R9 una copia nueva actualiza el detalle una vez y mantiene el tramo elegido", async () => {
  const { router } = montar(ruta + "?tramo=1");
  await screen.findByText("Andén 1");
  await screen.findByText("Solo lectura. Datos de las 10:57 (hace 3 min).");
  respuestas.set(fase, copia(fecha));
  const tramos = viaje.tramos?.map((t) =>
    t.tramo_numero === 1 ? { ...t, instrucciones: "Andén actualizado" } : t,
  );
  respuestas.set(detalle, { estado: 200, cuerpo: { viaje: { ...viaje, tramos } } });
  fireEvent.focus(window);
  await screen.findByText("Andén actualizado");
  expect(screen.queryByText("Andén 1")).toBeNull();
  expect(router.state.location.searchStr).toBe("?tramo=1");
  expect(rutasPedidas().sort()).toEqual(
    [
      YO,
      YO,
      fase,
      fase,
      contador,
      contador,
      RUTA_PLANIFICACIONES,
      RUTA_PLANIFICACIONES,
      RUTA_PLANIFICACIONES,
      RUTA_MENSAJES,
      RUTA_MENSAJES,
      RUTA_MENSAJES,
      RUTA_EVENTOS,
      RUTA_EVENTOS,
      conversacion,
      conversacion,
      detalle,
      detalle,
      mapaDetalle,
      mapaDetalle,
    ].sort(),
  );
});
