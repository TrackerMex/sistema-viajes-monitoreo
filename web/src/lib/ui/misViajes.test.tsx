// @vitest-environment happy-dom
import { act, fireEvent, screen, waitFor, within } from "@testing-library/react";
import userEvent from "@testing-library/user-event";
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
  RUTA_CONTADOR_INCIDENCIAS,
  RUTA_EVENTOS,
  RUTA_FASE as fase,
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

// En CDMX todavía es 31 de diciembre. «Próximos» también cambia de año.
const ahora = "2027-01-01T04:30:00Z";
const copia = (ultimo_refresco: string) => ({
  estado: 200,
  cuerpo: { escritura_nativa: false, solo_lectura: true, ultimo_refresco, atrasado: false },
});
// MarcoApp pide la fase en paralelo. Se comprueba por separado para mantener
// las aserciones de orden de los filtros y las páginas. La conversación del
// viaje selecciona pidiendo sus mensajes: esa ruta se aparta igual que la
// fase y la campana, para no mezclarla con el orden del portal.
const mensajesDeViaje = (id: number) => `/api/v2/viajes/${id}/mensajes?limite=50`;
const esConversacion = (ruta: string) => /^\/api\/v2\/viajes\/\d+\/mensajes\?limite=50$/.test(ruta);
function peticionesPortal() {
  const rutas = rutasPedidas();
  expect(rutas.filter((r) => r === fase)).toHaveLength(1);
  expect(rutas.filter((r) => r === RUTA_PLANIFICACIONES)).toHaveLength(0);
  // El viaje pedido por id (R12: fuera de la primera página) tampoco cuenta
  // como petición de la lista del portal.
  const esViajeSuelto = (ruta: string) => /^\/api\/v2\/viajes\/\d+$/.test(ruta);
  return rutas.filter(
    (r) => r !== fase && r !== RUTA_MENSAJES && !esConversacion(r) && !esViajeSuelto(r),
  );
}
const hoy = "desde=2026-12-31&hasta=2026-12-31";
const proximos = "desde=2027-01-01";

function viaje(id: number, folio: string, destino: string): Viaje {
  return {
    id,
    folio,
    cliente_id: 1,
    cliente_nombre: "Transportes Uno",
    unidad_id: 2,
    economico: "E-70",
    operador: "Alicia Morales",
    con_retraso: true,
    con_incidencias: false,
    created_at: ahora,
    updated_at: ahora,
    es_multi_dia: false,
    estado: "en_curso",
    fecha_inicio: "2026-12-31",
    total_tramos: 1,
    tramos_completados: 0,
    tramos: [
      {
        id: id + 1,
        viaje_id: id,
        tramo_numero: 1,
        estado: "en_curso",
        con_retraso: true,
        origen: "Saltillo",
        destino,
        created_at: ahora,
        updated_at: ahora,
        es_favorito: false,
        es_ruta_frecuente: false,
        veces_usada: 0,
        incidencias: [],
        requiere_regreso_origen: false,
        descarga_programada: "2027-01-01T05:30:00Z",
      },
    ],
  };
}
const primero = viaje(732801, "TN-100", "Monterrey");
const segundo = viaje(842902, "TN-200", "Torreón");
const lista = (params = "", pagina = 1) =>
  "/api/v2/viajes?" + (params ? params + "&" : "") + "con_tramos=true&limite=50&pagina=" + pagina;
const datos = (viajes: Viaje[], total = viajes.length) => ({
  estado: 200,
  cuerpo: { viajes, total },
});
const cola = "Viajes de la empresa";
const mapaDe = (id: number) => "/api/v2/viajes/" + id + "/mapa";
function cuerpoMapa(id: number, folio: string) {
  return {
    viaje_id: id,
    folio,
    economico: "E-70",
    estado_viaje: "en_curso",
    con_retraso: true,
    geocodificado: true,
    aviso_ruta: null,
    gps: {
      lat: 25.6866,
      lng: -100.3161,
      velocidad: 60,
      rumbo: 90,
      detenido: false,
      ts: "2027-01-01T04:28:00Z",
    },
    eta: "2027-01-01T06:10:00Z",
    km_restantes: 92.5,
    avance_pct: 40,
    paradas: [],
    traza_real: [],
    tramo_programado: [],
  };
}
const resumen = "Resumen del viaje";
const tabla = "Programado vs. real";
const region = (name: string) => screen.findByRole("region", { name }, { timeout: 4000 });
const boton = (name: string | RegExp) => screen.getByRole("button", { name });
const sinDetalle = () => {
  for (const name of [resumen, tabla]) expect(screen.queryByRole("region", { name })).toBeNull();
  expect(document.querySelector('button[aria-current="true"]')).toBeNull();
};

beforeEach(() => {
  vi.setSystemTime(new Date(ahora));
  respuestas.set(YO, yo("cliente_lector"));
  respuestas.set(fase, copia("2027-01-01T04:27:00Z"));
  respuestas.set(lista(), datos([primero, segundo]));
  for (const id of [primero.id, segundo.id]) {
    respuestas.set(mensajesDeViaje(id), {
      estado: 200,
      cuerpo: { mensajes: [], total: 0, pagina: 1, limite: 100 },
    });
    respuestas.set(mapaDe(id), {
      estado: 200,
      cuerpo: cuerpoMapa(id, id === primero.id ? primero.folio : segundo.folio),
    });
  }
});

it("R1 R2 R6 un viaje ajeno no selecciona el primero ni permite consultar fuera de la lista del cliente", async () => {
  montar(
    "/mis-viajes?viaje=999888&clientes=90&cliente_id=90&estado=en_curso&desde=2026-01-01&hasta=2026-01-31&limite=1&pagina=3&con_tramos=false",
  );
  await waitFor(() => expect(peticionesPortal()).toEqual([YO, lista()]));
  const tarjeta = await screen.findByRole("button", { name: /TN-100/ });
  sinDetalle();
  expect(document.body.textContent).not.toMatch(/999888|732801|842902/);
  fireEvent.click(tarjeta);
  expect((await region(resumen)).textContent).toContain(primero.folio);
  expect((await region(tabla)).textContent).toContain("Monterrey");
  expect(peticionesPortal()).toEqual([YO, lista(), mapaDe(primero.id)]);
});

it("R12: Mis viajes muestra el mapa del trayecto con leyenda y la ETA", async () => {
  montar("/mis-viajes");
  await screen.findByRole("region", { name: "Mapa del viaje" }, { timeout: 4000 });
  expect(await screen.findByText("En tiempo", {}, { timeout: 4000 })).toBeTruthy();
  expect(await screen.findByText(/ETA/, {}, { timeout: 4000 })).toBeTruthy();
  expect(await screen.findByText(/92.5 km restantes/, {}, { timeout: 4000 })).toBeTruthy();
  expect(rutasPedidas()).toContain(mapaDe(primero.id));
});

it("R12: un viaje fuera de la primera página se pide por su id y se muestra su resumen y su conversación", async () => {
  // La primera página solo trae a `primero` (hay un segundo viaje); el
  // aviso de la campana enlaza al segundo con ?viaje=…: debe verse aunque
  // no esté entre los cargados, sin pedir «Mostrar más».
  respuestas.set(lista(), datos([primero], 2));
  respuestas.set(`/api/v2/viajes/${segundo.id}`, { estado: 200, cuerpo: { viaje: segundo } });
  montar("/mis-viajes?viaje=" + segundo.id);
  expect((await region(resumen)).textContent).toContain(segundo.folio);
  expect((await region(tabla)).textContent).toContain("Torreón");
  expect(rutasPedidas()).toContain(`/api/v2/viajes/${segundo.id}`);
  expect(screen.getByRole("region", { name: "Mensajes del viaje" })).toBeTruthy();
  expect(peticionesPortal()).toEqual([YO, lista(), mapaDe(segundo.id)]);
  expect(document.body.textContent).not.toContain("Usa «Mostrar más»");
});

it("R1 sin sesión espera el acceso de Clerk y vuelve al viaje solicitado", async () => {
  falso.poner({ isSignedIn: false, sessionId: null });
  const ruta = "/mis-viajes?viaje=" + segundo.id;
  const { router } = montar(ruta);
  await screen.findByText("Formulario de Clerk");
  expect(router.state.location.pathname).toBe("/entrar");
  expect(falso.signIn?.["forceRedirectUrl"]).toBe(ruta);
  expect(rutasPedidas()).toEqual([]);
  act(() => falso.poner({ isSignedIn: true, sessionId: "sess_prueba_2" }));
  expect((await region(resumen)).textContent).toContain(segundo.folio);
  expect(router.state.location.href).toBe(ruta);
  expect(peticionesPortal()).toEqual([YO, lista(), mapaDe(segundo.id)]);
});

it.each(["monitorista", "admin"] as const)(
  "R1 la guarda impide al rol %s pedir viajes del portal",
  async (rol) => {
    respuestas.set(YO, yo(rol));
    montar("/mis-viajes");
    await screen.findByText("Sin permiso");
    expect(rutasPedidas()).toEqual([YO]);
    sinDetalle();
  },
);

it.each(["cliente_editor", "cliente_lector"] as const)(
  "R1 R2 R3 %s usa el marco del cliente, la miga de su empresa y la sesión en la lista",
  async (rol) => {
    respuestas.set(YO, yo(rol));
    montar("/mis-viajes");
    await region(resumen);
    const nav = within(screen.getByRole("navigation", { name: "Navegación principal" }));
    expect(nav.getByRole("link", { name: "Mis viajes", current: "page" })).toBeTruthy();
    expect(nav.queryByRole("link", { name: "Despacho" })).toBeNull();
    const titulo = screen.getByRole("heading", { name: "Mis viajes", level: 1 });
    expect(titulo.closest("header")?.textContent).toMatch(/Transportes Uno/i);
    expect(document.body.textContent).not.toMatch(/Vista cliente|Ir a monitoreo|732801|842902/);
    // R50/R61/R62 (migracion-portal-cliente): solo el editor ve «Planificar
    // viaje» en la navegación y en el encabezado, y las acciones del viaje.
    if (rol === "cliente_editor") {
      expect(screen.getAllByRole("link", { name: "Planificar viaje" })).toHaveLength(2);
      expect(screen.getByRole("link", { name: "Duplicar viaje" })).toBeTruthy();
      expect(screen.getByRole("link", { name: "Agregar tramo" })).toBeTruthy();
    } else {
      expect(screen.queryByRole("link", { name: "Planificar viaje" })).toBeNull();
      expect(screen.queryByRole("link", { name: "Duplicar viaje" })).toBeNull();
    }
    expect(peticionesPortal()).toEqual([YO, lista(), mapaDe(primero.id)]);
    const peticion = fetchFalso.mock.calls.find(([url]) => url === lista())?.[1];
    expect(peticion?.method).toBe("GET");
    expect(new Headers(peticion?.headers).get("Authorization")).toBe("Bearer token-de-prueba-1");
  },
);

it("R62: con un tramo corregible hoy, «Corregir programación» aparece y apunta al modo corregir", async () => {
  respuestas.set(YO, yo("cliente_editor"));
  // En CDMX hoy es 2026-12-31 (ahora = 2027-01-01T04:30Z): el tramo trae su día de captura.
  const corregible: Viaje = {
    ...primero,
    tramos: (primero.tramos ?? []).map((tramo) => ({ ...tramo, dia_captura: "2026-12-31" })),
  };
  respuestas.set(lista(), datos([corregible, segundo]));
  montar("/mis-viajes");
  await region(resumen);
  const enlace = screen.getByRole("link", { name: "Corregir programación" });
  expect(enlace.getAttribute("href")).toContain(`/planificar?viaje=${primero.id}`);
  expect(enlace.getAttribute("href")).toContain("modo=corregir");
});

it.each([
  { estado: "planificado" as const, esperado: true },
  { estado: "en_curso" as const, esperado: true },
  { estado: "completado" as const, esperado: false },
  { estado: "cancelado" as const, esperado: false },
])(
  "R61/R62: en estado «$estado», Agregar tramo y Corregir programación = $esperado",
  async ({ estado, esperado }) => {
    respuestas.set(YO, yo("cliente_editor"));
    const viajeEstado: Viaje = {
      ...primero,
      estado,
      tramos: (primero.tramos ?? []).map((t) => ({
        ...t,
        estado: "pendiente" as const,
        dia_captura: "2026-12-31",
      })),
    };
    respuestas.set(lista(), datos([viajeEstado]));
    montar("/mis-viajes");
    await region(resumen);
    expect(screen.getByRole("link", { name: "Duplicar viaje" })).toBeTruthy();
    if (esperado) {
      expect(screen.getByRole("link", { name: "Agregar tramo" })).toBeTruthy();
      expect(screen.getByRole("link", { name: "Corregir programación" })).toBeTruthy();
    } else {
      expect(screen.queryByRole("link", { name: "Agregar tramo" })).toBeNull();
      expect(screen.queryByRole("link", { name: "Corregir programación" })).toBeNull();
    }
  },
);

it("R3 la miga de varias empresas depende de la sesión aunque haya un solo viaje", async () => {
  respuestas.set(YO, {
    estado: 200,
    cuerpo: {
      usuario: {
        rol: "cliente_editor",
        nombre: "Ana Pérez",
        correo: "ana@example.com",
        clientes: [
          { id: 1, nombre: "Transportes Uno" },
          { id: 2, nombre: "Transportes Dos" },
        ],
      },
    },
  });
  respuestas.set(lista(), datos([primero]));
  montar("/mis-viajes");
  await region(resumen);
  const titulo = screen.getByRole("heading", { name: "Mis viajes", level: 1 });
  expect(titulo.closest("header")?.textContent).toMatch(/PORTAL DEL CLIENTE/i);
});

it("R4 R5 R6 R16 la cola precede al detalle, admite teclado y actualiza las dos regiones sin otra consulta", async () => {
  const usuario = userEvent.setup();
  respuestas.set(lista(hoy + "&q=TN"), datos([primero, segundo]));
  const { router } = montar("/mis-viajes?filtro=hoy&q=TN");
  const empresa = await region(cola);
  const detalle = await region(resumen);
  expect(empresa.compareDocumentPosition(detalle) & Node.DOCUMENT_POSITION_FOLLOWING).toBeTruthy();
  expect(detalle.textContent).toContain(primero.folio);
  expect((await region(tabla)).textContent).toContain("Monterrey");
  const tarjeta = boton(/TN-100/);
  expect(tarjeta.getAttribute("aria-current")).toBe("true");
  for (const texto of [
    "Con retraso",
    "Transportes Uno",
    "31/12/2026",
    "Saltillo → Monterrey",
    "Cita 23:30",
    "AM",
    "Alicia Morales",
    "E-70",
  ]) {
    expect(tarjeta.textContent).toContain(texto);
  }
  expect([...within(empresa).getByRole("list").classList]).toEqual(
    expect.arrayContaining([
      "max-md:flex-row",
      "max-md:overflow-x-auto",
      "motion-reduce:scroll-auto",
    ]),
  );
  const otra = boton(/TN-200/);
  otra.focus();
  await usuario.keyboard("{Enter}");
  await waitFor(() =>
    expect(router.state.location.search).toMatchObject({
      filtro: "hoy",
      q: "TN",
      viaje: segundo.id,
    }),
  );
  expect(router.state.location.pathname).toBe("/mis-viajes");
  expect(boton(/TN-100/).hasAttribute("aria-current")).toBe(false);
  expect(boton(/TN-200/).getAttribute("aria-current")).toBe("true");
  expect([...boton(/TN-200/).classList]).toEqual(
    expect.arrayContaining([
      "bg-fondo",
      "border-2",
      "border-acento",
      "min-h-11",
      "focus-visible:foco",
    ]),
  );
  expect((await region(resumen)).textContent).toContain(segundo.folio);
  expect((await region(tabla)).textContent).toContain("Torreón");
  expect(peticionesPortal()).toEqual([
    YO,
    lista(hoy + "&q=TN"),
    mapaDe(primero.id),
    mapaDe(segundo.id),
  ]);
});

const buscar = () => screen.getByLabelText("Buscar por folio, unidad, operador o ruta");
it("R4 R5 la búsqueda y Todos, Hoy y Próximos se sincronizan con la URL y la fecha de CDMX", async () => {
  const { router } = montar("/mis-viajes");
  await region(resumen);
  expect(boton("Todos").getAttribute("aria-pressed")).toBe("true");
  respuestas.set(lista("q=TN"), datos([primero, segundo]));
  fireEvent.change(buscar(), { target: { value: "TN" } });
  await waitFor(() => expect(peticionesPortal().at(-1)).toBe(lista("q=TN")));
  for (const [nombre, filtro, params] of [
    ["Hoy", "hoy", hoy],
    ["Próximos", "proximos", proximos],
    ["Todos", "todos", ""],
  ] as const) {
    const ruta = lista((params ? params + "&" : "") + "q=TN");
    respuestas.set(ruta, datos([primero, segundo]));
    fireEvent.click(boton(nombre));
    await waitFor(() => expect(boton(nombre).getAttribute("aria-pressed")).toBe("true"));
    await waitFor(() => expect(peticionesPortal().at(-1)).toBe(ruta));
    const url = new URLSearchParams(router.state.location.searchStr);
    expect(url.get("filtro") ?? "todos").toBe(filtro);
    expect(url.get("q")).toBe("TN");
    expect(screen.getByDisplayValue("TN")).toBe(buscar());
  }
});

it("R2 R4 R5 el enlace conserva q numérico sin copiar parámetros de monitoreo al listado", async () => {
  const ruta = lista(proximos + "&q=200");
  respuestas.set(ruta, datos([segundo]));
  montar(
    "/mis-viajes?filtro=proximos&q=200&clientes=1,90&con_retraso=true&con_incidencias=true&solo_activos=true&hasta=2030-01-01",
  );
  expect((await region(resumen)).textContent).toContain(segundo.folio);
  expect(screen.getByDisplayValue("200")).toBe(buscar());
  expect(boton("Próximos").getAttribute("aria-pressed")).toBe("true");
  expect(screen.queryByText(primero.folio)).toBeNull();
  expect(peticionesPortal()).toEqual([YO, ruta, mapaDe(segundo.id)]);
});

it("R2 R6 R7 un viaje de otra página solo aparece al cargarlo con los mismos filtros", async () => {
  const params = hoy + "&q=TN";
  respuestas.set(lista(params), datos([primero], 2));
  respuestas.set(lista(params, 2), datos([segundo], 2));
  montar("/mis-viajes?filtro=hoy&q=TN&viaje=" + segundo.id);
  const mas = await screen.findByRole("button", { name: "Mostrar más" });
  expect(within(await region(cola)).getByLabelText("Total de viajes").textContent).toBe("2 viajes");
  sinDetalle();
  expect(peticionesPortal()).toEqual([YO, lista(params)]);
  fireEvent.click(mas);
  expect((await region(resumen)).textContent).toContain(segundo.folio);
  expect((await region(tabla)).textContent).toContain("Torreón");
  expect(boton(/TN-200/).getAttribute("aria-current")).toBe("true");
  expect(screen.queryByRole("button", { name: "Mostrar más" })).toBeNull();
  expect(peticionesPortal()).toEqual([YO, lista(params), lista(params, 2), mapaDe(segundo.id)]);
});

const mensajeError = "No pudimos cargar tus viajes. Revisa tu conexión o vuelve a intentarlo.";
it("R7 R14 conserva selección y filas al reintentar la segunda página y agrega sin duplicados", async () => {
  const pagina2 = lista("", 2);
  respuestas.set(lista(), datos([primero], 2));
  respuestas.set(pagina2, "red");
  montar("/mis-viajes");
  fireEvent.click(await screen.findByRole("button", { name: "Mostrar más" }));
  expect((await screen.findByRole("alert")).textContent).toContain(mensajeError);
  expect((await region(resumen)).textContent).toContain(primero.folio);
  expect(boton(/TN-100/).getAttribute("aria-current")).toBe("true");
  respuestas.set(pagina2, datos([primero, segundo], 2));
  fireEvent.click(boton("Reintentar"));
  await screen.findByRole("button", { name: /TN-200/ });
  expect(within(await region(cola)).getAllByRole("button", { name: /TN-\d/ })).toHaveLength(2);
  expect(boton(/TN-100/).getAttribute("aria-current")).toBe("true");
  expect(screen.queryByRole("button", { name: "Mostrar más" })).toBeNull();
  expect(screen.queryByRole("alert")).toBeNull();
  expect(peticionesPortal()).toEqual([YO, lista(), mapaDe(primero.id), pagina2, pagina2]);
});

it("R12 reserva por separado cola y detalle mientras llega la primera página", async () => {
  respuestas.set(lista(), "pendiente");
  montar("/mis-viajes");
  await waitFor(() => expect(peticionesPortal()).toEqual([YO, lista()]));
  const empresa = await region(cola);
  const esqueletos = [...document.querySelectorAll('[data-slot="skeleton"]')];
  expect(esqueletos.some((elemento) => empresa.contains(elemento))).toBe(true);
  expect(esqueletos.some((elemento) => !empresa.contains(elemento))).toBe(true);
  sinDetalle();
  expect(screen.queryByRole("alert")).toBeNull();
  expect(screen.queryByText(/No tienes viajes|No hay viajes/)).toBeNull();
});

it.each([
  ["filtro=hoy", hoy],
  ["filtro=proximos", proximos],
  ["q=ZZ", "q=ZZ"],
  ["filtro=hoy&q=ZZ", hoy + "&q=ZZ"],
])(
  "R13 distingue el vacío de %s del vacío de la empresa y limpia la búsqueda",
  async (busqueda, params) => {
    respuestas.set(lista(params), datos([]));
    respuestas.set(lista(), datos([]));
    const { router } = montar("/mis-viajes?" + busqueda);
    await screen.findByText("No hay viajes que coincidan con este filtro.");
    sinDetalle();
    fireEvent.click(boton("Limpiar filtros"));
    const vacio = await screen.findByText(
      "No tienes viajes programados todavía. Cuando se registre uno para tu empresa, aparecerá aquí.",
    );
    expect(vacio.parentElement?.querySelector("svg")).toBeNull();
    expect(screen.queryByRole("button", { name: "Limpiar filtros" })).toBeNull();
    expect(boton("Todos").getAttribute("aria-pressed")).toBe("true");
    expect(screen.getByDisplayValue("")).toBe(buscar());
    expect(router.state.location.searchStr).toBe("");
    expect(peticionesPortal()).toEqual([YO, lista(params), lista()]);
    sinDetalle();
  },
);

it.each(["red", "500"] as const)(
  "R14 el error %s permite reintentar la consulta original conservando q",
  async (causa) => {
    const ruta = lista("q=TN");
    respuestas.set(ruta, causa === "red" ? "red" : error(500, "interno"));
    montar("/mis-viajes?q=TN");
    expect((await screen.findByRole("alert")).textContent).toContain(mensajeError);
    sinDetalle();
    respuestas.set(ruta, datos([segundo]));
    fireEvent.click(boton("Reintentar"));
    expect((await region(resumen)).textContent).toContain(segundo.folio);
    expect(screen.queryByRole("alert")).toBeNull();
    expect(peticionesPortal()).toEqual([YO, ruta, ruta, mapaDe(segundo.id)]);
  },
);

it("R1 R14 un 401 cierra la sesión una vez y vuelve al acceso sin ofrecer reintento", async () => {
  respuestas.set(lista(), error(401, "sin_sesion"));
  const { router } = montar("/mis-viajes");
  await screen.findByText("Formulario de Clerk");
  expect(router.state.location.pathname).toBe("/entrar");
  expect(falso.signOut).toHaveBeenCalledTimes(1);
  expect(screen.queryByRole("button", { name: "Reintentar" })).toBeNull();
  expect(screen.queryByText(mensajeError)).toBeNull();
  expect(peticionesPortal()).toEqual([YO, lista()]);
  sinDetalle();
});

it("R22 R24 R2 una copia nueva retira el viaje que ya no pertenece al cliente sin pedir el detalle", async () => {
  const { router } = montar("/mis-viajes?viaje=" + segundo.id);
  await screen.findByText("Solo lectura. Datos de las 22:27 (hace 3 min).");
  expect((await region(resumen)).textContent).toContain(segundo.folio);
  respuestas.set(fase, copia(ahora));
  respuestas.set(lista(), datos([primero]));
  fireEvent.focus(window);
  await screen.findByText("No encontramos ese viaje en esta lista.");
  sinDetalle();
  expect(document.body.textContent).not.toContain(segundo.folio);
  expect(router.state.location.search.viaje).toBe(segundo.id);
  expect(rutasPedidas().sort()).toEqual(
    [
      YO,
      YO,
      fase,
      fase,
      RUTA_MENSAJES,
      RUTA_MENSAJES,
      RUTA_MENSAJES,
      mensajesDeViaje(segundo.id),
      lista(),
      lista(),
      mapaDe(segundo.id),
    ].sort(),
  );
});

it("R24 R29 una copia con cambio de rol retira monitoreo antes de volver a pedir viajes", async () => {
  respuestas.set(YO, yo("admin"));
  responderPlanificacionesVacias();
  responderMensajesVacios();
  const { router, queryClient } = montar("/despacho");
  await region("Viaje seleccionado");
  await screen.findByText(/Solo lectura. Datos/);
  respuestas.set(YO, yo("cliente_lector"));
  respuestas.set(fase, copia(ahora));
  fireEvent.focus(window);
  await screen.findByText("Esta sección es solo para el centro de monitoreo.");
  expect(document.body.textContent).not.toContain(primero.folio);
  expect(queryClient.getQueriesData({ queryKey: ["viajes"] })).toEqual([]);
  expect(
    rutasPedidas()
      .filter((url) => url !== fase)
      .sort(),
  ).toEqual(
    [
      YO,
      lista(),
      RUTA_CONTADOR_INCIDENCIAS,
      RUTA_PLANIFICACIONES,
      RUTA_PLANIFICACIONES,
      RUTA_MENSAJES,
      RUTA_MENSAJES,
      RUTA_EVENTOS,
      YO,
      mapaDe(primero.id),
    ].sort(),
  );
  await act(() => router.navigate({ to: "/viajes" }));
  await screen.findByText("Esta sección es solo para el centro de monitoreo.");
  expect(rutasPedidas().filter((url) => url === lista())).toHaveLength(1);
});

it("R24 oculta la copia anterior mientras el servidor verifica la sesión", async () => {
  montar("/mis-viajes");
  await region(resumen);
  await screen.findByText(/Solo lectura. Datos/);
  respuestas.set(YO, "pendiente");
  respuestas.set(fase, copia(ahora));
  fireEvent.focus(window);
  await screen.findByText("Cargando tu sesión…");
  expect(document.body.textContent).not.toContain(primero.folio);
  expect(rutasPedidas().filter((url) => url !== fase && url !== RUTA_MENSAJES)).toEqual([
    YO,
    lista(),
    mensajesDeViaje(primero.id),
    mapaDe(primero.id),
    YO,
  ]);
});

it("R24 un cambio de empresa actualiza el encabezado y la lista en ese orden", async () => {
  montar("/mis-viajes");
  await region(resumen);
  await screen.findByText(/Solo lectura. Datos/);
  respuestas.set(YO, {
    estado: 200,
    cuerpo: {
      usuario: {
        nombre: "Luis",
        correo: "luis@example.com",
        rol: "cliente_lector",
        clientes: [{ id: 2, nombre: "Empresa Sur" }],
      },
    },
  });
  respuestas.set(lista(), datos([{ ...segundo, cliente_id: 2, cliente_nombre: "Empresa Sur" }]));
  respuestas.set(fase, copia(ahora));
  fireEvent.focus(window);
  await screen.findByText("Empresa Sur");
  await waitFor(() =>
    expect(screen.getByRole("region", { name: resumen }).textContent).toContain(segundo.folio),
  );
  expect(document.body.textContent).not.toContain("Transportes Uno");
  expect(rutasPedidas().filter((url) => url !== fase && url !== RUTA_MENSAJES)).toEqual([
    YO,
    lista(),
    mensajesDeViaje(primero.id),
    mapaDe(primero.id),
    YO,
    lista(),
    mensajesDeViaje(segundo.id),
    mapaDe(segundo.id),
  ]);
});

it.each([YO, fase, lista()])(
  "R24 R30 un 403 sin_acceso de %s oculta la lista, resumen y caché",
  async (ruta) => {
    const { queryClient } = montar("/mis-viajes");
    await region(resumen);
    await screen.findByText(/Solo lectura. Datos/);
    respuestas.set(fase, copia(ahora));
    respuestas.set(ruta, error(403, "sin_acceso"));
    fireEvent.focus(window);
    await screen.findByText("Tu cuenta no tiene acceso");
    sinDetalle();
    expect(document.body.textContent).not.toContain(primero.folio);
    expect(queryClient.getQueriesData({ queryKey: ["viajes"] })).toEqual([]);
    expect(falso.signOut).not.toHaveBeenCalled();
  },
);
it("R24 un 403 de recurso al paginar retira las filas reservadas al grupo", async () => {
  respuestas.set(lista(), datos([primero], 2));
  respuestas.set(lista("", 2), error(403, "sin_permiso"));
  montar("/mis-viajes");
  await region(resumen);
  fireEvent.click(boton("Mostrar más"));
  await screen.findByRole("alert");
  sinDetalle();
  expect(document.body.textContent).not.toContain(primero.folio);
  respuestas.set(lista(), "red");
  respuestas.set(lista("", 2), "red");
  fireEvent.click(boton("Reintentar"));
  await waitFor(() =>
    expect(rutasPedidas().filter((r) => r.startsWith("/api/v2/viajes"))).toHaveLength(5),
  );
  await screen.findByRole("alert");
  sinDetalle();
  expect(document.body.textContent).not.toContain(primero.folio);
  expect(rutasPedidas().at(-1)).toBe(lista());
  respuestas.set(lista(), datos([segundo]));
  fireEvent.click(boton("Reintentar"));
  expect((await region(resumen)).textContent).toContain(segundo.folio);
});

it("R24 al volver de otra pestaña espera la fase antes de consultar datos protegidos", async () => {
  const { queryClient } = montar("/mis-viajes");
  await region(resumen);
  await screen.findByText(/Solo lectura. Datos/);
  respuestas.set(fase, "pendiente");
  await act(async () => window.dispatchEvent(new Event("visibilitychange")));
  await waitFor(() => expect(rutasPedidas().filter((url) => url === fase)).toHaveLength(2));
  expect(rutasPedidas().filter((url) => url === lista())).toHaveLength(1);
  await queryClient.cancelQueries();
});

it("R24 el 403 de fase también retira los viajes cuando no trae un código conocido", async () => {
  montar("/mis-viajes");
  await region(resumen);
  await screen.findByText(/Solo lectura. Datos/);
  respuestas.set(fase, error(403, "sin_permiso"));
  fireEvent.focus(window);
  await screen.findByText("Tu cuenta no tiene acceso");
  sinDetalle();
});

it("R24 R31 si se exige doble factor al consultar la fase no se conservan los viajes", async () => {
  respuestas.set(YO, yo("admin"));
  montar("/despacho");
  await region("Viaje seleccionado");
  await screen.findByText(/Solo lectura. Datos/);
  respuestas.set(fase, error(403, "doble_factor_requerido"));
  fireEvent.focus(window);
  await screen.findByText("Activa el doble factor");
  expect(document.body.textContent).not.toContain(primero.folio);
  expect(falso.signOut).not.toHaveBeenCalled();
});
