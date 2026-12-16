// @vitest-environment happy-dom
import { QueryClient, QueryClientProvider } from "@tanstack/react-query";
import { act, cleanup, fireEvent, render, screen, waitFor, within } from "@testing-library/react";
import userEvent from "@testing-library/user-event";
import { afterEach, expect, it, vi } from "vitest";
import { useOperacion } from "../api/operacion";
import { crearClienteApi } from "../auth/api";
import { ElegirViajeIncidencia } from "./ElegirViajeIncidencia";

afterEach(() => {
  cleanup();
  vi.unstubAllGlobals();
});

const version = "a".repeat(64);
const viaje = {
  id: 5,
  folio: "LB-0202",
  cliente_nombre: "Logística Bajío",
  economico: "LB-201",
  fecha_inicio: "2026-12-11",
  fecha_fin: "2026-12-12",
  estado: "en_curso",
  tramos: [{ tramo_numero: 2, estado: "en_curso", ruta: "León → Celaya" }],
};
const tramo = { id: 13, viaje_id: 5, tramo_numero: 2, ruta: "León → Celaya", estado: "pendiente" };
const detalle = {
  ...viaje,
  version,
  tramos: [
    { ...tramo, id: 12, tramo_numero: 1, estado: "completado" },
    tramo,
    { ...tramo, id: 14, tramo_numero: 3, estado: "cancelado" },
  ],
};

function montar({ escritura = true, detalles = [Response.json({ viaje: detalle })] } = {}) {
  const peticiones: Request[] = [];
  const altas: Request[] = [];
  const segundo = { ...viaje, id: 8, cliente_nombre: "Transportes Norte", economico: "TN-01" };
  vi.stubGlobal("fetch", async (req: Request) => {
    const url = new URL(req.url);
    peticiones.push(req);
    if (url.pathname === "/api/v2/fase")
      return Response.json({
        escritura_nativa: escritura,
        solo_lectura: !escritura,
        atrasado: false,
        ultimo_refresco: null,
      });
    if (url.pathname === "/api/v2/viajes") {
      const pagina = url.searchParams.get("pagina");
      if (url.searchParams.get("q") === "sin-viajes")
        return Response.json({ viajes: [], total: 0 });
      return Response.json({ viajes: [pagina === "2" ? viaje : segundo], total: 2 });
    }
    if (url.pathname === "/api/v2/viajes/5")
      return detalles.shift() ?? Response.json({ viaje: detalle });
    if (req.method === "POST") {
      altas.push(req.clone());
      return Response.json({ id: 30 }, { status: 201 });
    }
    return new Response(null, { status: 404 });
  });
  const api = crearClienteApi({
    obtenerToken: async () => "sesion-local",
    alPerderLaSesion: vi.fn(),
  });
  const client = new QueryClient({
    defaultOptions: { queries: { retry: false, staleTime: 30_000 } },
  });
  function Herramientas() {
    const { deshabilitado } = useOperacion(api);
    return <ElegirViajeIncidencia api={api} deshabilitado={deshabilitado} />;
  }
  render(
    <QueryClientProvider client={client}>
      <Herramientas />
    </QueryClientProvider>,
  );
  return { usuario: userEvent.setup(), peticiones, altas, client };
}

function boton(name: string | RegExp) {
  return screen.getByRole("button", { name });
}

async function elegir(usuario: ReturnType<typeof userEvent.setup>) {
  await waitFor(() => expect(boton("Nueva incidencia").hasAttribute("disabled")).toBe(false));
  await usuario.click(boton("Nueva incidencia"));
  const buscar = await screen.findByRole("searchbox", { name: /folio/i });
  fireEvent.change(buscar, { target: { value: "LB-0202" } });
  await usuario.click(await screen.findByRole("button", { name: "Cargar más viajes" }));
  expect(boton(/LB-0202.*Transportes Norte.*TN-01/)).toBeTruthy();
  await usuario.click(
    boton(/LB-0202.*Logística Bajío.*LB-201.*11\/12\/2026.*12\/12\/2026.*Tramo 2.*León → Celaya/),
  );
}

it("R31 R18: busca por folio, pagina, desambigua y guarda en el tramo abierto con la versión del detalle", async () => {
  const { usuario, peticiones, altas, client } = montar();
  client.setQueryData(["viaje", 5], { ...detalle, version: "b".repeat(64) });
  await elegir(usuario);
  const selector = await screen.findByRole("combobox", { name: "Tramo" });
  const paginas = peticiones
    .map((r) => new URL(r.url))
    .filter((u) => u.searchParams.get("q") === "LB-0202");
  expect(paginas.map((u) => u.searchParams.get("pagina"))).toEqual(["1", "2"]);
  expect(paginas.every((u) => u.searchParams.get("solo_activos") === "true")).toBe(true);
  expect(screen.queryByRole("option", { name: /Tramo [13]/ })).toBeNull();
  expect(screen.queryByRole("button", { name: "Registrar incidencia" })).toBeNull();
  await usuario.selectOptions(selector, "13");
  await usuario.click(boton("Registrar incidencia"));
  const formulario = within(await screen.findByRole("dialog", { name: "Registrar incidencia" }));
  expect(formulario.getByText(/LB-0202.*León → Celaya.*Tramo 2/)).toBeTruthy();
  await usuario.type(formulario.getByLabelText(/Tipo de incidencia/), "Demora");
  await usuario.type(formulario.getByLabelText(/Fecha del hecho/), "2026-12-11");
  await usuario.type(formulario.getByLabelText(/Hora del hecho/), "0952");
  await usuario.click(formulario.getByRole("button", { name: "Guardar incidencia" }));
  await screen.findByText("Incidencia registrada en el viaje LB-0202.");
  expect(altas).toHaveLength(1);
  const alta = altas[0]!;
  expect(new URL(alta.url).pathname).toBe("/api/v2/viajes/5/tramos/13/incidencias");
  expect(alta.headers.get("If-Match")).toBe(JSON.stringify(version));
  expect(alta.headers.get("Idempotency-Key")).toBeTruthy();
  expect(await alta.json()).toEqual({
    tipo: "Demora",
    fecha: "2026-12-11T09:52:00-06:00",
    severidad: "media",
  });
});

it("R31 R34: la fase de solo lectura impide abrir el alta y consultar viajes", async () => {
  const { usuario, peticiones, client } = montar({ escritura: false });
  await waitFor(() => expect(client.getQueryData(["fase"])).toBeDefined());
  await usuario.click(boton("Nueva incidencia"));
  expect(screen.queryByRole("dialog")).toBeNull();
  expect(peticiones.map((r) => new URL(r.url).pathname)).toEqual(["/api/v2/fase"]);
});

it("R31 R34 R42: Escape vuelve al tramo y perder la escritura impide guardar una captura abierta", async () => {
  const { usuario, client, altas } = montar();
  await elegir(usuario);
  const selector = await screen.findByRole("combobox", { name: "Tramo" });
  await usuario.selectOptions(selector, "13");
  const registrar = boton("Registrar incidencia");
  registrar.focus();
  await usuario.keyboard("{Enter}");
  await screen.findByLabelText(/Tipo de incidencia/);
  await usuario.keyboard("{Escape}");
  await waitFor(() => expect(document.activeElement).toBe(registrar));
  await usuario.keyboard("{Enter}");
  await usuario.type(await screen.findByLabelText(/Tipo de incidencia/), "Demora");
  act(() => {
    client.setQueryData(["fase"], {
      escritura_nativa: false,
      solo_lectura: true,
      atrasado: false,
      ultimo_refresco: null,
    });
  });
  await waitFor(() => expect(boton("Guardar incidencia").hasAttribute("disabled")).toBe(true));
  expect(altas).toHaveLength(0);
});

it("R31 R37 R42: reintenta el detalle, cambia la búsqueda y devuelve el foco con Escape", async () => {
  const { usuario, altas } = montar({ detalles: [new Response(null, { status: 500 })] });
  await elegir(usuario);
  await usuario.click(await screen.findByRole("button", { name: "Reintentar" }));
  await usuario.selectOptions(await screen.findByRole("combobox", { name: "Tramo" }), "13");
  await usuario.click(boton("Cambiar viaje"));
  const buscar = await screen.findByRole("searchbox", { name: /folio/i });
  fireEvent.change(buscar, { target: { value: "sin-viajes" } });
  await screen.findByText(/No hay viajes/);
  expect(screen.queryByRole("button", { name: "Registrar incidencia" })).toBeNull();
  await usuario.keyboard("{Escape}");
  await waitFor(() => expect(document.activeElement).toBe(boton("Nueva incidencia")));
  expect(altas).toHaveLength(0);
});

it.each([
  { ...detalle, tramos: [{ ...tramo, viaje_id: 8 }] },
  { ...detalle, estado: "cancelado" },
  { ...detalle, tramos: [{ ...tramo, estado: "completado" }] },
  { ...detalle, version: undefined },
  { ...detalle, id: 8 },
])(
  "R31: no habilita el registro con un viaje ajeno a la selección, sin versión o cerrado %#",
  async (viaje) => {
    const { usuario, altas } = montar({ detalles: [Response.json({ viaje })] });
    await elegir(usuario);
    await screen.findByText(/No hay tramos abiertos|No se pudo cargar el viaje/);
    expect(screen.queryByRole("combobox", { name: "Tramo" })).toBeNull();
    expect(screen.queryByRole("button", { name: "Registrar incidencia" })).toBeNull();
    expect(altas).toHaveLength(0);
  },
);
