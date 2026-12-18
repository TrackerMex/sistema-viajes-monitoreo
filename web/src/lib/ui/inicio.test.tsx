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
import { falso } from "../auth/prueba/clerk-falso";
import type { KpisDeHoy, Tramo, Viaje } from "../dominio/viajes";
import { montarConRouter } from "./prueba/router";
import { TarjetaViajeDestacado } from "./TarjetaViajeDestacado";
import { CronogramaOperadores } from "./CronogramaOperadores";
import {
  RUTA_CONTADOR_INCIDENCIAS as contador,
  RUTA_FASE,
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

const fecha = "2026-12-15";
const ahora = "2026-12-15T17:58:00Z";
const kpis = "/api/v2/kpis/hoy";
const lista = "/api/v2/viajes?desde=" + fecha + "&hasta=" + fecha + "&";
const retraso = lista + "con_retraso=true&orden=salida_asc&limite=1&con_tramos=true";
const activo = retraso.replace("con_retraso", "solo_activos");
const cronograma = lista + "orden=salida_asc&limite=3&con_tramos=true";
const vivo = "/api/v2/seguimiento-vivo";
const cuerpoVivo = {
  unidades: [
    {
      unidad_id: 2,
      economico: "TN-104",
      viaje_id: 7,
      folio: "F-123",
      cliente_id: 10,
      cliente: "Transportes Uno",
      operador: "Luis Ríos",
      estado_viaje: "en_curso",
      con_retraso: true,
      gps: {
        lat: 21.1236,
        lng: -101.6821,
        velocidad: 72.5,
        rumbo: 135,
        detenido: true,
        ts: "2026-12-15T17:55:00Z",
      },
      eta: "2026-12-15T19:10:00Z",
      km_restantes: 184.2,
      avance_pct: 64,
    },
  ],
  actualizado_at: "2026-12-15T17:58:00Z",
};
const resumen: KpisDeHoy = {
  fecha,
  tramos_en_curso: 4,
  incidencias: { total: 2, alta: 1, baja: 1, media: 0 },
  viajes: {
    activos: 6,
    activos_con_incidencias: 1,
    cancelados: 0,
    completados: 3,
    completados_con_retraso: 2,
    en_curso: 4,
    en_curso_con_retraso: 1,
    planificados: 2,
    total: 9,
  },
};
const tramo: Tramo = {
  id: 2,
  viaje_id: 7,
  tramo_numero: 2,
  estado: "en_curso",
  con_retraso: true,
  origen: "León",
  destino: "Puebla",
  created_at: ahora,
  updated_at: ahora,
  es_favorito: false,
  es_ruta_frecuente: false,
  veces_usada: 0,
  incidencias: [],
  requiere_regreso_origen: false,
  salida_patio: "2026-12-15T15:00:00Z",
  salida_patio_real: "2026-12-15T15:52:00Z",
  cita_carga: "2026-12-15T16:00:00Z",
  cita_carga_real: "2026-12-15T15:57:00Z",
  salida_carga: ahora,
  salida_carga_real: ahora,
  descarga_programada: "2026-12-15T18:30:00Z",
  gps_timestamp: "2026-12-15T17:16:00Z",
  gps_estado: "En ruta",
};
const viaje: Viaje = {
  id: 7,
  cliente_id: 10,
  unidad_id: 2,
  economico: "TN-104",
  cliente_nombre: "Transportes Uno",
  operador: "Luis Ríos",
  con_retraso: true,
  con_incidencias: true,
  created_at: ahora,
  updated_at: ahora,
  es_multi_dia: false,
  estado: "en_curso",
  fecha_inicio: fecha,
  folio: "F-123",
  total_tramos: 2,
  tramos_completados: 1,
  tramos: [{ ...tramo, id: 1, tramo_numero: 1, estado: "completado", origen: "Cancún" }, tramo],
};
function listado(...viajes: Viaje[]) {
  return { estado: 200, cuerpo: { total: viajes.length, viajes } };
}
beforeEach(() => {
  vi.setSystemTime(new Date(ahora));
  respuestas.set(YO, yo("monitorista"));
  respuestas.set(RUTA_FASE, {
    estado: 200,
    cuerpo: { escritura_nativa: false, solo_lectura: true, ultimo_refresco: null, atrasado: false },
  });
  responderPlanificacionesVacias();
  responderMensajesVacios();
  respuestas.set(vivo, { estado: 200, cuerpo: cuerpoVivo });
  respuestas.set(kpis, { estado: 200, cuerpo: resumen });
  respuestas.set(retraso, listado(viaje));
  respuestas.set(
    cronograma,
    listado(viaje, { ...viaje, id: 8, folio: "F-444" }, { ...viaje, id: 9, folio: "F-555" }),
  );
});
const region = (name: string) => screen.findByRole("region", { name });
it("R2 R4 R9 R10 R11 R21 muestra datos de hoy con sesión y evita cifras o controles ajenos", async () => {
  montar("/inicio");
  expect(
    await screen.findByRole("heading", { name: "Buenos días, Ana Pérez" }, { timeout: 4000 }),
  ).toBeTruthy();
  expect(screen.getByText("MARTES, 15 DE DICIEMBRE · 11:58 H · CDMX")).toBeTruthy();
  const fila = within(await region("Indicadores de hoy"));
  expect(fila.getAllByRole("button")).toHaveLength(6);
  for (const [nombre, cantidad] of [
    ["Viajes activos", 6],
    ["En ruta", 4],
    ["Completados", 3],
    ["Con retraso", 1],
    // Motor de reglas (18, R16): en convivencia no hay motor y el KPI va en 0.
    ["En riesgo", 0],
    ["Incidencias", 2],
  ]) {
    expect(
      fila.getByRole("button", { name: new RegExp("^" + nombre + ": " + cantidad) }),
    ).toBeTruthy();
  }
  // El panel del motor (18, R20) reemplaza al «Resumen de hoy» provisional:
  // en solo lectura muestra el mismo aviso que traía aquel.
  const panel = await region("Acciones propuestas del motor");
  expect(panel.textContent).toContain("Las acciones propuestas llegan con el motor de reglas.");
  const turnos = within(await region("Cronograma de viajes"));
  for (const texto of ["06:00", "18:00", "ahora", "F-123", "F-444", "F-555"])
    expect(turnos.getByText(texto)).toBeTruthy();
  expect(turnos.getByRole("link", { name: "Abrir despacho" }).getAttribute("href")).toBe(
    "/despacho",
  );
  expect(document.body.textContent).not.toMatch(
    // Ni el mapa (ETA/km/h/Detenido/Red en vivo) ni el motor («En riesgo»)
    // se prohíben ya: son las funciones 20 y 18. Quedan los inventos ajenos.
    /Nuevo viaje|Planificar viaje|Desvío sugerido|vs\./,
  );
  expect(rutasPedidas().sort()).toEqual(
    [
      YO,
      contador,
      RUTA_FASE,
      RUTA_PLANIFICACIONES,
      RUTA_MENSAJES,
      RUTA_EVENTOS,
      retraso,
      kpis,
      cronograma,
      vivo,
    ].sort(),
  );
  for (const [, init] of fetchFalso.mock.calls)
    expect(new Headers(init?.headers).get("Authorization")).toBe("Bearer token-de-prueba-1");
});

it("R12: Inicio muestra «Red en vivo» con leyenda y ETA/velocidad/km/detenido en destacado y cronograma", async () => {
  montar("/inicio");
  const red = within(await screen.findByRole("region", { name: "Red en vivo" }, { timeout: 4000 }));
  expect(await red.findByText("En tiempo")).toBeTruthy();
  expect(red.getByText(/TN-104/)).toBeTruthy();
  const destacado = within(await region("Viaje destacado"));
  expect(await destacado.findByText(/ETA/)).toBeTruthy();
  expect(await destacado.findByText(/73 km\/h/)).toBeTruthy();
  expect(await destacado.findByText(/184.2 km restantes/)).toBeTruthy();
  expect(await destacado.findByText("Detenido")).toBeTruthy();
  const turnos = within(await region("Cronograma de viajes"));
  expect(await turnos.findByText(/ETA/)).toBeTruthy();
});

it("R12 (4b/3): con la posición de hace más de 30 minutos el destacado dice «Sin GPS» y el último reporte, sin ETA ni velocidad", async () => {
  respuestas.set(vivo, {
    estado: 200,
    cuerpo: {
      ...cuerpoVivo,
      unidades: [
        {
          ...cuerpoVivo.unidades[0]!,
          gps: { ...cuerpoVivo.unidades[0]!.gps, ts: "2026-12-15T15:00:00Z", detenido: true },
        },
      ],
    },
  });
  montar("/inicio");
  const destacado = within(await region("Viaje destacado"));
  expect(await destacado.findByText("Sin GPS")).toBeTruthy();
  expect(await destacado.findByText(/Último reporte/)).toBeTruthy();
  expect(destacado.queryByText(/km\/h/)).toBeNull();
  expect(screen.getByText(/Sin GPS · Último reporte/)).toBeTruthy();
});

it.each([
  ["Viajes activos", "solo_activos=true"],
  ["En ruta", "estado=en_curso"],
  ["Completados", "estado=completado"],
  ["Con retraso", "estado=en_curso&con_retraso=true"],
  ["Incidencias", "con_incidencias=true"],
])("R5 %s lleva a Despacho con el filtro y el día de hoy", async (nombre, filtro) => {
  const { router } = montar("/inicio");
  const boton = within(await region("Indicadores de hoy")).getByRole("button", {
    name: new RegExp("^" + nombre),
  });
  fireEvent.click(boton);
  await waitFor(() => expect(router.state.location.pathname).toBe("/despacho"));
  expect(new URLSearchParams(router.state.location.searchStr)).toEqual(
    new URLSearchParams("desde=" + fecha + "&hasta=" + fecha + "&" + filtro),
  );
});
it("R6 R7 R8 R17 prioriza el retrasado, muestra hitos reales y distingue la validación manual", async () => {
  montar("/inicio");
  const tarjeta = within(await region("Viaje destacado"));
  expect(tarjeta.getByRole("link", { name: "F-123 · Ver viaje" }).getAttribute("href")).toBe(
    "/viajes/7",
  );
  expect(
    tarjeta
      .getByRole("button", { name: "Ver ficha de la unidad TN-104" })
      .querySelector("img")
      ?.getAttribute("alt"),
  ).toBe("");
  for (const texto of [
    "León → Puebla",
    "Transportes Uno · Tramo 2 de 2",
    "Cita",
    "12:30",
    "Luis Ríos",
    "Salida de patio · real 09:52",
    "+52 min",
    "−3 min",
    "a tiempo",
    "Descarga · programada 12:30",
  ])
    expect(tarjeta.getByText(texto)).toBeTruthy();
  expect(tarjeta.getByText(/hace 42 min/).textContent).toMatch(/validación/i);
  expect(tarjeta.getByText(/En ruta/)).toBeTruthy();
  expect(rutasPedidas()).not.toContain(activo);
});
it("R6 R16 R17 al faltar retrasos destaca el primer activo y omite la antigüedad sin GPS", async () => {
  respuestas.set(retraso, listado());
  const largo = "Largo".repeat(50);
  respuestas.set(
    activo,
    listado({
      ...viaje,
      con_retraso: false,
      cliente_nombre: largo,
      tramos: [{ ...tramo, gps_estado: null, gps_timestamp: null }],
    }),
  );
  montar("/inicio");
  const tarjeta = await region("Viaje destacado");
  expect(tarjeta.textContent).toContain(largo);
  expect(tarjeta.textContent).toContain("Sin GPS");
  expect(tarjeta.textContent).toContain("Sin validación GPS");
  expect(tarjeta.textContent).not.toMatch(/hace |00:00/);
});
it.each(["en_curso", "completado"] as const)(
  "R41 separa la validación manual del GPS en vivo sin exponer el JSON del tramo %s",
  async (estado) => {
    const gps_estado = JSON.stringify(
      [
        "desactivar_puerta",
        "paro_motor",
        "boton_panico",
        "motor_puerta",
        "camara",
        "ubicacion_correcta",
      ].map((key) => ({ key, status: "ok", ok: true })),
    );
    const destacado = { ...viaje, estado, tramos: [{ ...tramo, estado, gps_estado }] };
    await montarConRouter(() => (
      <TarjetaViajeDestacado
        viaje={destacado}
        ahora={new Date(ahora)}
        folioComoEnlace={estado === "en_curso"}
      />
    ));
    const tarjeta = await region("Viaje destacado");
    expect(tarjeta.textContent).not.toMatch(/desactivar_puerta|ubicacion_correcta|status/);
    expect(within(tarjeta).getByText("Sin GPS")).toBeTruthy();
    expect(tarjeta.textContent).toMatch(
      /Última validación manual.*15\/12\/2026 11:16.*hace 42 min/,
    );
  },
);

it("R41 avisa si el registro GPS anterior no tiene hora y omite el JSON histórico", async () => {
  respuestas.set(
    retraso,
    listado({
      ...viaje,
      tramos: [{ ...tramo, gps_estado: '{"camara":"ok"}', gps_timestamp: null }],
    }),
  );
  montar("/inicio");
  const tarjeta = await region("Viaje destacado");
  expect(tarjeta.textContent).toMatch(/validación.*sin hora registrada/i);
  expect(tarjeta.textContent).not.toMatch(/camara|hace |00:00/);
});

it("R6 R12 si no hay viajes ofrece un solo vacío con enlace", async () => {
  for (const ruta of [retraso, activo, cronograma]) respuestas.set(ruta, listado());
  montar("/inicio");
  expect(
    await screen.findByText(
      "No hay viajes programados para hoy. Cuando un cliente registre uno, aparecerá aquí.",
    ),
  ).toBeTruthy();
  expect(rutasPedidas()).toContain(activo);
  expect(screen.queryByRole("region", { name: "Viaje destacado" })).toBeNull();
});
it("R13 reserva los bloques sin datos inventados", async () => {
  for (const ruta of [retraso, kpis, cronograma]) respuestas.set(ruta, "pendiente");
  montar("/inicio");
  await screen.findByRole("heading", { name: /Buenos días/ });
  expect(document.querySelectorAll('[data-slot="skeleton"]').length).toBeGreaterThanOrEqual(3);
  expect(screen.queryByText("F-123")).toBeNull();
});
it("R14 Reintentar repite solo la consulta que falló", async () => {
  respuestas.set(cronograma, "red");
  montar("/inicio");
  expect((await screen.findByRole("alert")).textContent).toContain(
    "No se pudieron cargar los viajes de hoy. Vuelve a intentarlo.",
  );
  await region("Viaje destacado");
  respuestas.set(cronograma, listado(viaje));
  fireEvent.click(screen.getByRole("button", { name: "Reintentar" }));
  await region("Cronograma de viajes");
  expect(rutasPedidas().filter((x) => x === cronograma)).toHaveLength(2);
  expect(rutasPedidas().filter((x) => x === retraso)).toHaveLength(1);
});
it("R15 R21 tres respuestas 401 cierran una sola vez y ofrecen volver a entrar", async () => {
  for (const ruta of [kpis, cronograma, retraso]) respuestas.set(ruta, error(401, "sin_sesion"));
  montar("/inicio");
  await screen.findByText("Formulario de Clerk");
  expect(falso.signOut).toHaveBeenCalledTimes(1);
  expect(screen.getByText(/Tu sesión no es válida/)).toBeTruthy();
});
it("R15 el 403 conserva la sesión y ofrece un camino de regreso", async () => {
  respuestas.set(retraso, error(403, "sin_permiso"));
  montar("/inicio");
  await screen.findByText("Sin permiso");
  expect(falso.signOut).not.toHaveBeenCalled();
  expect(screen.getByRole("link", { name: "Volver a Inicio" })).toBeTruthy();
});
it("R3 R19 Ctrl K y ⌘K abren la búsqueda y q devuelve el tramo en curso o el vacío", async () => {
  respuestas.set("/api/v2/viajes?q=buscar&limite=10&con_tramos=true", listado(viaje));
  respuestas.set("/api/v2/viajes?q=nada&limite=10&con_tramos=true", listado());
  montar("/inicio");
  const abrir = await screen.findByRole("button", { name: /Buscar viaje/ });
  for (const tecla of [{ ctrlKey: true }, { metaKey: true }]) {
    fireEvent.keyDown(document, { key: "k", ...tecla });
    const dialogo = within(await screen.findByRole("dialog"));
    const campo = dialogo.getByRole("searchbox");
    fireEvent.change(campo, { target: { value: " buscar " } });
    const enlace = await dialogo.findByRole("link", { name: /F-123/ });
    expect(enlace.textContent).toContain("León → Puebla");
    expect(enlace.textContent).not.toContain("Cancún");
    fireEvent.change(campo, { target: { value: "nada" } });
    await dialogo.findByText("No se encontraron viajes.");
    fireEvent.keyDown(campo, { key: "Escape" });
    await waitFor(() => expect(screen.queryByRole("dialog")).toBeNull());
    await waitFor(() => expect(document.activeElement).toBe(abrir));
  }
});

it("R5 dos incidencias en un viaje conservan el filtro de cliente y las fechas", async () => {
  respuestas.set(kpis + "?clientes=10", { estado: 200, cuerpo: resumen });
  const { router } = montar("/inicio?clientes=10");
  const fila = within(await region("Indicadores de hoy"));
  fireEvent.click(fila.getByRole("button", { name: /Incidencias: 2/ }));
  await waitFor(() => expect(router.state.location.pathname).toBe("/despacho"));
  const params = new URLSearchParams(router.state.location.searchStr);
  expect(Object.fromEntries(params)).toEqual({
    clientes: "10",
    desde: fecha,
    hasta: fecha,
    con_incidencias: "true",
  });
});

it("R7 R10 reutiliza la ficha sin enlace al folio y el cronograma con otra acción", async () => {
  const fecha = new Date(ahora);
  await montarConRouter(() => (
    <>
      <TarjetaViajeDestacado viaje={viaje} ahora={fecha} folioComoEnlace={false} />
      <CronogramaOperadores
        viajes={[viaje]}
        ahora={fecha}
        titulo="Turno de operadores"
        enlace={{ a: "/viajes", texto: "Ver viajes" }}
      />
    </>
  ));
  const tarjeta = within(await region("Viaje destacado"));
  expect(tarjeta.getByText(viaje.folio)).toBeTruthy();
  expect(tarjeta.queryByRole("link")).toBeNull();
  expect(
    within(await region("Turno de operadores"))
      .getByRole("link", { name: "Ver viajes" })
      .getAttribute("href"),
  ).toBe("/viajes");
  fireEvent.click(tarjeta.getByRole("button", { name: /Ver ficha de la unidad/ }));
  const dialogo = await screen.findByRole("dialog", { name: "Unidad TN-104" });
  expect(dialogo.textContent).toContain("Luis Ríos");
  fireEvent.click(within(dialogo).getByRole("button", { name: "Cerrar" }));
  await waitFor(() => expect(screen.queryByRole("dialog")).toBeNull());
});

it("R4 con cero altas la fila dice de hoy", async () => {
  respuestas.set(kpis, {
    estado: 200,
    cuerpo: { ...resumen, incidencias: { ...resumen.incidencias, alta: 0 } },
  });
  montar("/inicio");
  const fila = within(await region("Indicadores de hoy"));
  expect(fila.getByRole("button", { name: /Incidencias/ }).textContent).toContain("de hoy");
});

it("R6 R12 conserva el cronograma cuando solo hay viajes completados sin retraso", async () => {
  respuestas.set(retraso, listado());
  respuestas.set(activo, listado());
  respuestas.set(cronograma, listado({ ...viaje, estado: "completado", con_retraso: false }));
  montar("/inicio");
  await region("Cronograma de viajes");
  expect(await screen.findByText("No hay viajes activos para destacar.")).toBeTruthy();
  expect(screen.queryByText(/No hay viajes programados/)).toBeNull();
});

it.each(["0", "1,2,x", "1,9223372036854775808", "1&clientes=2", Array(101).fill("10").join(",")])(
  "R5 C8 descarta el filtro inválido de clientes %s",
  async (clientes) => {
    montar("/inicio?clientes=" + clientes);
    await region("Indicadores de hoy");
    await region("Viaje destacado");
    await region("Cronograma de viajes");
    expect(rutasPedidas().sort()).toEqual(
      [
        YO,
        contador,
        RUTA_FASE,
        RUTA_PLANIFICACIONES,
        RUTA_MENSAJES,
        RUTA_EVENTOS,
        kpis,
        retraso,
        cronograma,
        vivo,
      ].sort(),
    );
  },
);
it("R3 C8 una búsqueda vacía, con controles o demasiado larga no sale del navegador", async () => {
  montar("/inicio");
  await region("Cronograma de viajes");
  fireEvent.click(screen.getByRole("button", { name: /Buscar viaje/ }));
  const campo = await screen.findByRole("searchbox");
  for (const value of ["   ", "a\tb", "x".repeat(101)]) {
    fireEvent.change(campo, { target: { value } });
    await Promise.resolve();
    expect(rutasPedidas().some((r) => r.includes("q="))).toBe(false);
  }
});
