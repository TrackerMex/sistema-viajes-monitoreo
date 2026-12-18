// @vitest-environment happy-dom
import { fireEvent, screen, waitFor, within } from "@testing-library/react";
import { beforeEach, expect, it, vi } from "vitest";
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
  RUTA_EVENTOS,
  RUTA_FASE as fase,
  RUTA_MENSAJES,
  RUTA_PLANIFICACIONES,
  responderMensajesVacios,
  responderPlanificacionesVacias,
  rutasSinMarco,
} from "./prueba/marco";

vi.mock("@clerk/react", async () => (await import("../auth/prueba/clerk-falso")).moduloFalso);

vi.mock("./MapaTracker", async () => {
  const { createElement: h } = await import("react");
  const Mapa = (props: { etiqueta?: string | undefined }) =>
    h("section", { "aria-label": props.etiqueta ?? "Mapa" });
  return { default: Mapa, MapaTracker: Mapa, LEYENDA_MAPA: [], ICONO_ESTADO_MAPA: {} };
});

usarEntornoDePrueba();

const ahora = "2026-12-16T17:00:00Z";
const copia = (ultimo_refresco: string) => ({
  estado: 200,
  cuerpo: { escritura_nativa: false, solo_lectura: true, ultimo_refresco, atrasado: false },
});
const viaje: Viaje = {
  id: 1,
  cliente_id: 7,
  unidad_id: 2,
  economico: "E-70",
  cliente_nombre: "Transportes Dos",
  operador: "Alicia Morales",
  con_retraso: true,
  con_incidencias: false,
  created_at: ahora,
  updated_at: ahora,
  es_multi_dia: false,
  estado: "en_curso",
  fecha_inicio: "2026-12-16",
  folio: "V-100",
  total_tramos: 1,
  tramos_completados: 0,
  tramos: [
    {
      id: 5,
      viaje_id: 1,
      tramo_numero: 1,
      estado: "en_curso",
      con_retraso: true,
      origen: "Saltillo",
      destino: "Monterrey",
      created_at: ahora,
      updated_at: ahora,
      es_favorito: false,
      es_ruta_frecuente: false,
      veces_usada: 0,
      incidencias: [],
      requiere_regreso_origen: false,
      descarga_programada: "2026-12-16T18:30:00Z",
    },
  ],
};
const segundo = { ...viaje, id: 2, folio: "V-200", operador: "José Pérez" };
const lista = (filtros = "", pagina = 1) =>
  "/api/v2/viajes?" + (filtros ? filtros + "&" : "") + "con_tramos=true&limite=50&pagina=" + pagina;
const datos = (viajes: Viaje[], total = viajes.length) => ({
  estado: 200,
  cuerpo: { viajes, total },
});
const boton = (name: string) => screen.getByRole("button", { name });
const region = (name: string) => screen.findByRole("region", { name }, { timeout: 4000 });
beforeEach(() => {
  vi.setSystemTime(new Date(ahora));
  respuestas.set(YO, yo("monitorista"));
  respuestas.set(fase, copia("2026-12-16T16:57:00Z"));
  responderPlanificacionesVacias();
  responderMensajesVacios();
  respuestas.set(lista(), datos([viaje, segundo]));
  for (const id of [1, 2]) {
    respuestas.set("/api/v2/viajes/" + id + "/mapa", {
      estado: 200,
      cuerpo: {
        viaje_id: id,
        folio: "V-100",
        economico: "E-70",
        estado_viaje: "en_curso",
        con_retraso: false,
        geocodificado: true,
        aviso_ruta: null,
        gps: null,
        eta: null,
        km_restantes: null,
        avance_pct: null,
        paradas: [],
        traza_real: [],
        tramo_programado: [],
      },
    });
  }
});

it.each([
  ["/despacho", "Despacho", "send", "Cola de viajes"],
  ["/viajes", "Viajes", "package", "Listado de viajes"],
])(
  "R1 R2 %s tiene navegación de monitoreo, búsqueda global y credencial de sesión",
  async (ruta, titulo, icono, nombre) => {
    respuestas.set(YO, yo("admin"));
    montar(ruta);
    await region(nombre);
    expect(screen.getByRole("heading", { level: 1, name: titulo })).toBeTruthy();
    expect(screen.getByText("OPERACIÓN / " + titulo.toUpperCase())).toBeTruthy();
    const nav = within(screen.getByRole("navigation", { name: "Navegación principal" }));
    expect(
      nav.getByRole("link", { name: titulo, current: "page" }).querySelector("svg.lucide-" + icono),
    ).toBeTruthy();
    expect(screen.getByRole("button", { name: /Buscar viaje/ })).toBeTruthy();
    expect(document.body.textContent).not.toMatch(/Nuevo viaje|Vista cliente/);
    await screen.findByText("Solo lectura. Datos de las 10:57 (hace 3 min).");
    expect(rutasPedidas().sort()).toEqual(
      [
        YO,
        fase,
        contador,
        RUTA_PLANIFICACIONES,
        RUTA_MENSAJES,
        RUTA_EVENTOS,
        lista(),
        ...(ruta === "/despacho" ? ["/api/v2/viajes/1/mapa"] : ["/api/v2/seguimiento-vivo"]),
      ].sort(),
    );
    for (const [, init] of fetchFalso.mock.calls)
      expect(new Headers(init?.headers).get("Authorization")).toBe("Bearer token-de-prueba-1");
  },
);
it.each(["/despacho", "/viajes"])(
  "R1 un cliente en %s no consulta datos de monitoreo",
  async (ruta) => {
    respuestas.set(YO, yo("cliente_lector"));
    montar(ruta);
    await screen.findByText("Sin permiso");
    expect(rutasPedidas()).toEqual([YO]);
  },
);
it("R3 R4 R5 R6 la cola selecciona sin recargar y conserva el turno y las reservas", async () => {
  const { router } = montar("/despacho");
  const resumen = await region("Viaje seleccionado");
  const cola = within(await region("Cola de viajes"));
  expect(cola.getByText("2")).toBeTruthy();
  expect(cola.getByRole("button", { name: /V-100/ }).getAttribute("aria-current")).toBe("true");
  for (const dato of [
    "V-100",
    "Con retraso",
    "Saltillo → Monterrey",
    "Alicia Morales",
    "E-70",
    "12:30",
  ])
    expect(resumen.textContent).toContain(dato);
  fireEvent.click(cola.getByRole("button", { name: /V-200/ }));
  await waitFor(() => expect(router.state.location.search.viaje).toBe(2));
  expect(resumen.textContent).toContain("José Pérez");
  expect(within(resumen).getByRole("link", { name: "Ver viaje" }).getAttribute("href")).toBe(
    "/viajes/2",
  );
  expect(
    within(await region("Turno de operadores"))
      .getByRole("link", { name: "Ver viajes" })
      .getAttribute("href"),
  ).toBe("/viajes");
  expect(await region("Mapa de despacho")).toBeTruthy();
  // Motor de reglas (18, R8/R20): el panel provisional se reemplazó por el
  // del motor; en solo lectura muestra su aviso.
  expect((await region("Acciones propuestas del motor")).textContent).toContain(
    "Las acciones propuestas llegan con el motor de reglas.",
  );
  expect(rutasSinMarco()).toEqual([YO, lista(), "/api/v2/viajes/1/mapa", "/api/v2/viajes/2/mapa"]);
});
it.each([
  "solo_activos=true",
  "estado=en_curso",
  "estado=completado",
  "estado=en_curso&con_retraso=true",
  "con_incidencias=true",
])("R4 conserva el indicador %s de Inicio y los clientes", async (filtro) => {
  const params = "clientes=7,8&desde=2026-12-16&hasta=2026-12-16&" + filtro;
  montar("/despacho?" + params);
  await waitFor(() => expect(rutasSinMarco().map(decodeURIComponent)).toEqual([YO, lista(params)]));
});
it("R4 R5 abre la selección y respeta cliente, fecha y texto al cambiar de filtro", async () => {
  const filtros = "clientes=7&desde=2026-12-16&q=TN";
  respuestas.set(lista(filtros + "&con_retraso=true"), datos([viaje, segundo]));
  respuestas.set(lista(filtros + "&estado=planificado"), datos([viaje]));
  const { router } = montar(
    "/despacho?viaje=2&cliente_id=7&desde=2026-12-16&q=TN&filtro=con_retraso",
  );
  expect((await region("Viaje seleccionado")).textContent).toContain("V-200");
  fireEvent.click(boton("Programados"));
  await waitFor(() => expect(router.state.location.search.filtro).toBe("programados"));
  expect(router.state.location.search.viaje).toBeUndefined();
  expect((await region("Viaje seleccionado")).textContent).toContain("V-100");
});
it("R7 R8 la búsqueda local conserva texto, filtro, total y tabla", async () => {
  respuestas.set(lista("q=TN"), datos([viaje], 55));
  const { router } = montar("/viajes");
  await screen.findByRole("table");
  fireEvent.change(screen.getByRole("searchbox", { name: "Buscar en viajes" }), {
    target: { value: "TN" },
  });
  await screen.findByText("55 viajes");
  expect(router.state.location.search.q).toBe("TN");
  for (const [texto, filtro, api] of [
    ["Activos", "activos", "solo_activos=true"],
    ["Con retraso", "con_retraso", "con_retraso=true"],
    ["Con incidencias", "con_incidencias", "con_incidencias=true"],
    ["Programados", "programados", "estado=planificado"],
    ["En curso", "en_curso", "estado=en_curso"],
    ["Completados", "completados", "estado=completado"],
    ["Todos", "todos", ""],
  ] as const) {
    const ruta = lista("q=TN" + (api ? "&" + api : ""));
    respuestas.set(ruta, datos([viaje], 55));
    fireEvent.click(boton(texto));
    await waitFor(() => expect(boton(texto).getAttribute("aria-pressed")).toBe("true"));
    await waitFor(() => expect(rutasSinMarco().at(-1)).toBe(ruta));
    expect(router.state.location.search.filtro ?? "todos").toBe(filtro);
    expect(router.state.location.search.q).toBe("TN");
  }
});
it.each([
  "q=%20",
  "q=a%09b",
  "q=" + "x".repeat(101),
  "clientes=1,-2",
  "cliente_id=0",
  "viaje=-1",
  "filtro=riesgo",
  "desde=2026-02-29",
  "desde=0000-01-01",
  "desde=2026-12-17&hasta=2026-12-16",
  "estado=todo&con_retraso=1",
  "cliente_id=1&cliente_id=2",
])("R4 R7 C8 descarta %s antes de consultar", async (params) => {
  montar("/despacho?" + params);
  await waitFor(() => expect(rutasSinMarco()).toContain("/api/v2/viajes/1/mapa"));
  expect(rutasSinMarco().slice(0, 2)).toEqual([YO, lista()]);
  expect(
    rutasSinMarco().every((ruta) =>
      [YO, lista(), "/api/v2/viajes/1/mapa", "/api/v2/viajes/2/mapa"].includes(ruta),
    ),
  ).toBeTruthy();
  expect((await region("Viaje seleccionado")).textContent).toContain("V-100");
});
for (const [ruta, mas] of [
  ["/despacho", "Mostrar más"],
  ["/viajes", "Cargar más viajes"],
] as const) {
  it(
    "R9 R12 " + ruta + " conserva resultados al reintentar la página siguiente y evita duplicados",
    async () => {
      respuestas.set(lista(), datos([viaje], 2));
      respuestas.set(lista("", 2), "red");
      montar(ruta);
      fireEvent.click(await screen.findByRole("button", { name: mas }));
      await screen.findByRole("alert");
      const filas = () =>
        ruta === "/despacho"
          ? screen.getAllByRole("button", { name: /V-\d/ })
          : screen.getAllByRole("link", { name: /V-\d/ });
      expect(filas()).toHaveLength(1);
      respuestas.set(lista("", 2), datos([viaje, segundo]));
      fireEvent.click(await screen.findByRole("button", { name: "Reintentar" }));
      await waitFor(() => expect(filas()).toHaveLength(2));
      expect(screen.queryByRole("button", { name: mas })).toBeNull();
      expect(rutasSinMarco()).toEqual(
        ruta === "/despacho"
          ? [YO, lista(), "/api/v2/viajes/1/mapa", lista("", 2), lista("", 2)]
          : [YO, lista(), "/api/v2/seguimiento-vivo", lista("", 2), lista("", 2)],
      );
    },
  );
  it("R10 " + ruta + " reserva espacio durante la carga inicial", async () => {
    respuestas.set(lista(), "pendiente");
    montar(ruta);
    await waitFor(() => expect(rutasPedidas()).toContain(lista()));
    expect(document.querySelectorAll('[data-slot="skeleton"]').length).toBeGreaterThanOrEqual(
      ruta === "/despacho" ? 2 : 1,
    );
  });
  it("R11 " + ruta + " permite borrar filtros y distingue el vacío sin viajes", async () => {
    respuestas.set(lista("q=TN&estado=planificado"), datos([]));
    respuestas.set(lista(), datos([]));
    const { router } = montar(ruta + "?q=TN&filtro=programados");
    await screen.findByText("No hay viajes que coincidan con este filtro.");
    fireEvent.click(boton("Limpiar filtros"));
    await screen.findByText("No hay viajes registrados todavía.");
    expect(router.state.location.searchStr).toBe("");
    expect(boton("Todos").getAttribute("aria-pressed")).toBe("true");
  });
  it("R12 " + ruta + " avisa del fallo y permite reintentar", async () => {
    respuestas.set(lista(), error(500, "interno"));
    montar(ruta);
    expect((await screen.findByRole("alert")).textContent).toContain(
      "No pudimos cargar los viajes. Revisa tu conexión o vuelve a intentarlo.",
    );
    respuestas.set(lista(), datos([]));
    fireEvent.click(boton("Reintentar"));
    await screen.findByText("No hay viajes registrados todavía.");
  });
}

it("R4 R5 R9 una selección fuera de página se recupera sin apuntar a otro viaje", async () => {
  respuestas.set(lista(), datos([viaje], 2));
  respuestas.set(lista("", 2), datos([segundo], 2));
  montar("/despacho?viaje=2");
  const mas = await screen.findByRole("button", { name: "Mostrar más" });
  expect(screen.queryByRole("link", { name: "Ver viaje" })).toBeNull();
  expect(screen.getByRole("button", { name: /V-100/ }).hasAttribute("aria-current")).toBe(false);
  fireEvent.click(mas);
  const resumen = await region("Viaje seleccionado");
  expect(resumen.textContent).toContain("V-200");
  expect(within(resumen).getByRole("link", { name: "Ver viaje" }).getAttribute("href")).toBe(
    "/viajes/2",
  );
  expect(screen.getByRole("button", { name: /V-200/ }).getAttribute("aria-current")).toBe("true");
});
it("R4 R5 una selección inexistente avisa y permite elegir en la cola", async () => {
  montar("/despacho?viaje=99");
  const primero = await screen.findByRole("button", { name: /V-100/ });
  expect(screen.queryByRole("link", { name: "Ver viaje" })).toBeNull();
  expect(screen.getByText(/El viaje seleccionado no está disponible/)).toBeTruthy();
  fireEvent.click(primero);
  expect((await region("Viaje seleccionado")).textContent).toContain("V-100");
});

it("R7 la búsqueda numérica conserva el valor de la URL sin comillas añadidas", async () => {
  respuestas.set(lista("q=123"), datos([viaje]));
  const { router } = montar("/viajes");
  await screen.findByRole("table");
  fireEvent.change(screen.getByRole("searchbox", { name: "Buscar en viajes" }), {
    target: { value: "123" },
  });
  await waitFor(() => expect(rutasSinMarco().at(-1)).toBe(lista("q=123")));
  expect(new URLSearchParams(router.state.location.searchStr).get("q")).toBe("123");
});
it("R7 C8 la tabla descarta q repetido y los filtros ajenos al listado", async () => {
  montar("/viajes?q=123&q=456&con_retraso=true&viaje=9&estado=en_curso");
  await waitFor(() => expect(rutasSinMarco().length).toBeGreaterThan(1));
  expect(rutasSinMarco()).toEqual([YO, lista(), "/api/v2/seguimiento-vivo"]);
  await screen.findByRole("table");
});
it("R12 un 401 devuelve al acceso sin reintentar el listado", async () => {
  respuestas.set(lista(), error(401, "sin_sesion"));
  montar("/despacho");
  await screen.findByText("Formulario de Clerk");
  expect(screen.queryByRole("button", { name: "Reintentar" })).toBeNull();
  expect(rutasPedidas().filter((ruta) => ruta === lista())).toHaveLength(1);
});

it("R22 R24 R5 el cambio de copia recarga la cola una vez y retira el enlace del viaje ausente", async () => {
  montar("/despacho?viaje=2");
  await screen.findByText("Solo lectura. Datos de las 10:57 (hace 3 min).");
  expect((await region("Viaje seleccionado")).textContent).toContain("V-200");
  respuestas.set(fase, copia(ahora));
  respuestas.set(lista(), datos([viaje]));
  fireEvent.focus(window);
  await screen.findByText(/El viaje seleccionado no está disponible/);
  expect(screen.queryByRole("link", { name: "Ver viaje" })).toBeNull();
  expect(rutasPedidas().filter((ruta) => ruta === fase)).toHaveLength(2);
  expect(rutasSinMarco()).toEqual([YO, lista(), "/api/v2/viajes/2/mapa", YO, lista()]);
});
