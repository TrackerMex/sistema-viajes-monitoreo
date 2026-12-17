// @vitest-environment happy-dom
import { QueryClient, QueryClientProvider } from "@tanstack/react-query";
import { cleanup, fireEvent, render, screen, waitFor, within } from "@testing-library/react";
import { afterEach, describe, expect, it, vi } from "vitest";

import { ErrorDeApi, type ClienteApi } from "../../auth/api";
import type { components } from "../../api/tipos";
import { Confirmaciones } from "../Toast";
import { PantallaUnidades } from "./PantallaUnidades";

type UnidadCatalogo = components["schemas"]["Unidad"];
type OperadorCatalogo = components["schemas"]["Operador"];

afterEach(cleanup);

/** Espera a que la fase habilite el botón y lo pulsa. */
async function pulsar(boton: HTMLElement) {
  await waitFor(() => expect((boton as HTMLButtonElement).disabled).toBe(false));
  fireEvent.click(boton);
}

const FASE_OK = {
  escritura_nativa: true,
  solo_lectura: false,
  atrasado: false,
  ultimo_refresco: null,
};

const UNIDAD: UnidadCatalogo = {
  id: 7,
  economico: "101",
  placas: "ABC-123",
  operador_id: 3,
  operador: "Juan Pérez",
  telefonos: "477 111 2233",
  equipos: "GPS",
  version: "v-unidad-7",
};

const OPERADOR: OperadorCatalogo = {
  id: 3,
  nombre: "Juan Pérez",
  telefonos: "477 111 2233",
  version: "v-operador-3",
  created_at: "2026-12-11T10:00:00-06:00",
  updated_at: "2026-12-11T10:00:00-06:00",
};

interface Escenario {
  unidades?: UnidadCatalogo[];
  operadores?: OperadorCatalogo[];
  unidadesPorCliente?: Record<number, UnidadCatalogo[]>;
  clientes?: Array<{ id: number; nombre: string }>;
  /** La carga nunca resuelve: para asertar el Esqueleto (R65). */
  cuelga?: boolean;
  conToasts?: boolean;
  fase?: typeof FASE_OK;
  agentes?: { unidadesFallan?: boolean; operadoresFallan?: boolean };
  alMutar?: (ruta: string, init: RequestInit) => Promise<unknown>;
}

function montar(rol: "cliente_editor" | "cliente_lector", escenario: Escenario = {}) {
  const mutaciones: Array<{ ruta: string; init: RequestInit }> = [];
  const peticion = vi.fn(async (ruta: string, init?: RequestInit) => {
    if (init?.method && init.method !== "GET") {
      mutaciones.push({ ruta, init });
      if (escenario.alMutar) return escenario.alMutar(ruta, init);
      return {};
    }
    if (ruta.startsWith("/api/v2/unidades")) {
      if (escenario.agentes?.unidadesFallan)
        throw new ErrorDeApi(503, "base_no_disponible", "La base no respondió.");
      return { unidades: escenario.unidades ?? [UNIDAD] };
    }
    if (ruta.startsWith("/api/v2/operadores")) {
      if (escenario.agentes?.operadoresFallan)
        throw new ErrorDeApi(503, "base_no_disponible", "La base no respondió.");
      return { operadores: escenario.operadores ?? [OPERADOR], total: 1 };
    }
    throw new Error(`Ruta no simulada: ${ruta}`);
  });
  const api = Object.assign(peticion, {
    GET: async (ruta: string, opciones?: { params?: { query?: { cliente?: number } } }) => {
      if (ruta === "/api/v2/fase") return { data: escenario.fase ?? { ...FASE_OK } };
      if (ruta === "/api/v2/unidades") {
        if (escenario.cuelga) return new Promise<never>(() => {});
        if (escenario.agentes?.unidadesFallan)
          throw new ErrorDeApi(503, "base_no_disponible", "La base no respondió.");
        const porCliente =
          opciones?.params?.query?.cliente !== undefined
            ? escenario.unidadesPorCliente?.[opciones.params.query.cliente]
            : undefined;
        return { data: { unidades: porCliente ?? escenario.unidades ?? [UNIDAD] } };
      }
      if (ruta === "/api/v2/operadores") {
        if (escenario.agentes?.operadoresFallan)
          throw new ErrorDeApi(503, "base_no_disponible", "La base no respondió.");
        return {
          data: { operadores: escenario.operadores ?? [OPERADOR], total: 1 },
        };
      }
      throw new Error(`Ruta no simulada: ${ruta}`);
    },
  }) as unknown as ClienteApi;
  const queryClient = new QueryClient({ defaultOptions: { queries: { retry: false } } });
  const pantalla = (
    <PantallaUnidades
      api={api}
      rol={rol}
      clientes={escenario.clientes ?? [{ id: 1, nombre: "Transportes Uno" }]}
    />
  );
  render(
    <QueryClientProvider client={queryClient}>
      {escenario.conToasts ? <Confirmaciones>{pantalla}</Confirmaciones> : pantalla}
    </QueryClientProvider>,
  );
  return { mutaciones, peticion, queryClient };
}

describe("R65: pantalla Unidades", () => {
  it("muestra las tablas de unidades y operadores y, para el editor, las acciones", async () => {
    montar("cliente_editor");
    expect(await screen.findByRole("cell", { name: "101" })).toBeTruthy();
    // El operador se ve en la tabla de unidades y en su propio catálogo.
    expect(screen.getAllByRole("cell", { name: "Juan Pérez" })).toHaveLength(2);
    expect(screen.getByRole("button", { name: "Agregar unidad" })).toBeTruthy();
    expect(screen.getByRole("button", { name: "Editar unidad 101" })).toBeTruthy();
    expect(screen.getByRole("button", { name: "Agregar operador" })).toBeTruthy();
    expect(screen.getByRole("button", { name: "Editar operador Juan Pérez" })).toBeTruthy();
    expect(screen.getByRole("button", { name: "Dar de baja a Juan Pérez" })).toBeTruthy();
  });

  it("para cliente_lector no hay botones de alta, cambio ni baja", async () => {
    montar("cliente_lector");
    expect(await screen.findByRole("cell", { name: "101" })).toBeTruthy();
    expect(screen.queryByRole("button", { name: /Agregar|Editar|Dar de baja/ })).toBeNull();
  });

  it("sin unidades ni operadores invita a agregar la primera unidad", async () => {
    montar("cliente_editor", { unidades: [], operadores: [] });
    expect(await screen.findByText(/Todavía no hay unidades\. Agrega la primera/)).toBeTruthy();
    expect(screen.getByText(/Todavía no hay operadores/)).toBeTruthy();
  });

  it("un error al recargar conserva la tabla ya cargada", async () => {
    const escenario: Escenario = { agentes: { unidadesFallan: false } };
    const { queryClient } = montar("cliente_editor", escenario);
    expect(await screen.findByRole("cell", { name: "101" })).toBeTruthy();
    escenario.agentes!.unidadesFallan = true;
    await waitFor(async () => {
      await queryClient.invalidateQueries({ queryKey: ["portal-unidades", 1] });
    });
    expect(await screen.findByText(/No se pudo actualizar la lista de unidades/)).toBeTruthy();
    expect(screen.getByRole("cell", { name: "101" })).toBeTruthy();
  });

  it("con la fase en solo lectura deshabilita las acciones y lo dice junto a ellas (R59)", async () => {
    montar("cliente_editor", {
      fase: { escritura_nativa: false, solo_lectura: true, atrasado: false, ultimo_refresco: null },
    });
    const agregar = await screen.findByRole("button", { name: "Agregar unidad" });
    await waitFor(() => expect((agregar as HTMLButtonElement).disabled).toBe(true));
    expect(
      screen.getAllByText(
        /No se pueden guardar cambios: la aplicación está en modo de solo lectura\./,
      ).length,
    ).toBeGreaterThanOrEqual(2);
    expect(screen.getByRole("button", { name: "Agregar unidad" })).toBeTruthy();
  });
});

describe("R66: diálogos de unidad y operador", () => {
  it("si el catálogo de operadores falla, el diálogo lo dice y ofrece Reintentar", async () => {
    montar("cliente_editor", { agentes: { operadoresFallan: true } });
    await pulsar(await screen.findByRole("button", { name: "Agregar unidad" }));
    const dialogo = within(await screen.findByRole("dialog"));
    expect(await dialogo.findByText(/No se pudieron cargar los operadores/)).toBeTruthy();
    expect(dialogo.getByRole("button", { name: "Reintentar" })).toBeTruthy();
    expect(screen.getByRole("dialog").textContent ?? "").not.toMatch(/no hay operadores/i);
  });

  it("guardar una unidad manda solo los campos que cambiaron, con ambas cabeceras", async () => {
    const { mutaciones } = montar("cliente_editor");
    await pulsar(await screen.findByRole("button", { name: "Editar unidad 101" }));
    const dialogo = within(await screen.findByRole("dialog"));
    fireEvent.change(dialogo.getByLabelText(/Placas/), { target: { value: "XYZ-900" } });
    fireEvent.click(dialogo.getByRole("button", { name: "Guardar unidad" }));
    await waitFor(() => expect(mutaciones).toHaveLength(1));
    expect(mutaciones[0]?.ruta).toBe("/api/v2/unidades/7");
    expect(mutaciones[0]?.init.method).toBe("PATCH");
    expect(JSON.parse(String(mutaciones[0]?.init.body))).toEqual({ placas: "XYZ-900" });
    const cabeceras = mutaciones[0]?.init.headers as Record<string, string>;
    expect(cabeceras["If-Match"]).toBe('"v-unidad-7"');
    expect(cabeceras["Idempotency-Key"]).toMatch(/^[0-9a-f-]{36}$/);
    await waitFor(() => expect(screen.queryByRole("dialog")).toBeNull());
  });

  it("quitar el operador manda operador_id nulo, y solo ese campo", async () => {
    const { mutaciones } = montar("cliente_editor");
    await pulsar(await screen.findByRole("button", { name: "Editar unidad 101" }));
    const dialogo = within(await screen.findByRole("dialog"));
    fireEvent.change(dialogo.getByLabelText(/Operador/), { target: { value: "" } });
    fireEvent.click(dialogo.getByRole("button", { name: "Guardar unidad" }));
    await waitFor(() => expect(mutaciones).toHaveLength(1));
    expect(JSON.parse(String(mutaciones[0]?.init.body))).toEqual({ operador_id: null });
  });

  it("un 409 operador_repetido se muestra bajo Nombre y el diálogo se queda abierto", async () => {
    montar("cliente_editor", {
      alMutar: async () => {
        throw new ErrorDeApi(409, "operador_repetido", "Ya hay un operador con ese nombre.");
      },
    });
    await pulsar(await screen.findByRole("button", { name: "Agregar operador" }));
    const dialogo = within(await screen.findByRole("dialog"));
    fireEvent.change(dialogo.getByLabelText(/Nombre/), { target: { value: "Juan Pérez" } });
    fireEvent.click(dialogo.getByRole("button", { name: "Guardar operador" }));
    expect(await dialogo.findByText("Ya hay un operador con ese nombre.")).toBeTruthy();
    expect(screen.getByRole("dialog")).toBeTruthy();
  });

  it("un 409 operador_requerido al quitar el operador se muestra bajo Operador", async () => {
    montar("cliente_editor", {
      alMutar: async () => {
        throw new ErrorDeApi(
          409,
          "operador_requerido",
          "La unidad tiene viajes activos: asígnale otro operador en vez de quitarlo.",
        );
      },
    });
    await pulsar(await screen.findByRole("button", { name: "Editar unidad 101" }));
    const dialogo = within(await screen.findByRole("dialog"));
    fireEvent.change(dialogo.getByLabelText(/Operador/), { target: { value: "" } });
    fireEvent.click(dialogo.getByRole("button", { name: "Guardar unidad" }));
    expect(await dialogo.findByText(/La unidad tiene viajes activos/)).toBeTruthy();
    expect(screen.getByRole("dialog")).toBeTruthy();
  });

  it("un 409 empalme al cambiar el operador se muestra bajo Operador", async () => {
    montar("cliente_editor", {
      operadores: [
        OPERADOR,
        {
          id: 4,
          nombre: "Lucía Ramírez",
          telefonos: "477 222 3344",
          version: "v-operador-4",
          created_at: "2026-12-11T10:00:00-06:00",
          updated_at: "2026-12-11T10:00:00-06:00",
        },
      ],
      alMutar: async () => {
        throw new ErrorDeApi(
          409,
          "empalme",
          "El operador Lucía Ramírez ya tiene el viaje TN-1 en ese horario.",
        );
      },
    });
    await pulsar(await screen.findByRole("button", { name: "Editar unidad 101" }));
    const dialogo = within(await screen.findByRole("dialog"));
    fireEvent.change(dialogo.getByLabelText(/Operador/), { target: { value: "4" } });
    fireEvent.click(dialogo.getByRole("button", { name: "Guardar unidad" }));
    expect(await dialogo.findByText(/ya tiene el viaje TN-1/)).toBeTruthy();
    expect(screen.getByRole("dialog")).toBeTruthy();
  });

  it("Enter guarda: el botón de envío es type=submit dentro de un form", async () => {
    montar("cliente_editor");
    await pulsar(await screen.findByRole("button", { name: "Agregar operador" }));
    const dialogo = await screen.findByRole("dialog");
    const boton = within(dialogo).getByRole("button", { name: "Guardar operador" });
    expect((boton as HTMLButtonElement).type).toBe("submit");
    expect(dialogo.querySelector("form")).toBeTruthy();
  });

  it("un 409 unidad_repetida se muestra bajo Económico y el diálogo se queda abierto", async () => {
    montar("cliente_editor", {
      alMutar: async () => {
        throw new ErrorDeApi(409, "unidad_repetida", "Ya hay una unidad con ese económico.");
      },
    });
    await pulsar(await screen.findByRole("button", { name: "Editar unidad 101" }));
    const dialogo = within(await screen.findByRole("dialog"));
    fireEvent.change(dialogo.getByLabelText(/Económico/), { target: { value: "202" } });
    fireEvent.click(dialogo.getByRole("button", { name: "Guardar unidad" }));
    expect(await dialogo.findByText("Ya hay una unidad con ese económico.")).toBeTruthy();
    expect(screen.getByRole("dialog")).toBeTruthy();
  });

  it("con la red caída el diálogo se puede cancelar y no queda girando", async () => {
    montar("cliente_editor", {
      alMutar: (_ruta, init) =>
        new Promise((_resolver, rechazar) => {
          init.signal?.addEventListener("abort", () =>
            rechazar(new DOMException("Abortado", "AbortError")),
          );
        }),
    });
    await pulsar(await screen.findByRole("button", { name: "Editar unidad 101" }));
    const dialogo = within(await screen.findByRole("dialog"));
    fireEvent.change(dialogo.getByLabelText(/Placas/), { target: { value: "SIN-RED" } });
    fireEvent.click(dialogo.getByRole("button", { name: "Guardar unidad" }));
    const cancelar = await dialogo.findByRole("button", { name: "Cancelar" });
    expect((cancelar as HTMLButtonElement).disabled).toBe(false);
    fireEvent.click(cancelar);
    await waitFor(() => expect(screen.queryByRole("dialog")).toBeNull());
  });

  it("hallazgo 4: con reintento pendiente los campos se bloquean; «Seguir editando» recarga y guarda lo editado con clave nueva", async () => {
    let fallos = 1;
    const { mutaciones } = montar("cliente_editor", {
      alMutar: async () => {
        if (fallos-- > 0) throw new TypeError("Red caída");
        return {};
      },
    });
    await pulsar(await screen.findByRole("button", { name: "Editar unidad 101" }));
    const dialogo = within(await screen.findByRole("dialog"));
    const placas = dialogo.getByLabelText(/Placas/) as HTMLInputElement;
    fireEvent.change(placas, { target: { value: "PRIMERO" } });
    fireEvent.click(dialogo.getByRole("button", { name: "Guardar unidad" }));
    expect(await dialogo.findByRole("button", { name: "Reintentar" })).toBeTruthy();
    await waitFor(() => expect(placas.disabled).toBe(true));

    fireEvent.click(dialogo.getByRole("button", { name: "Seguir editando" }));
    await waitFor(() => expect(placas.disabled).toBe(false));
    fireEvent.change(placas, { target: { value: "EDITADO-DESPUES" } });
    fireEvent.click(dialogo.getByRole("button", { name: "Guardar unidad" }));
    await waitFor(() => expect(mutaciones).toHaveLength(2));
    expect(JSON.parse(String(mutaciones[1]?.init.body))).toEqual({ placas: "EDITADO-DESPUES" });
    const cabeceras = (indice: number) =>
      mutaciones[indice]?.init.headers as Record<string, string>;
    expect(cabeceras(0)["Idempotency-Key"]).not.toBe(cabeceras(1)["Idempotency-Key"]);
    await waitFor(() => expect(screen.queryByRole("dialog")).toBeNull());
  });

  it("N2/R66: si el guardado sí llegó, «Seguir editando» adopta la fila recargada y el siguiente guardado usa su versión", async () => {
    const escenario: Escenario = {
      alMutar: async () => {
        escenario.unidades = [{ ...UNIDAD, placas: "PRIMERO", version: "v-u7b" }];
        throw new TypeError("Red caída");
      },
    };
    const { mutaciones } = montar("cliente_editor", escenario);
    void mutaciones;
    await pulsar(await screen.findByRole("button", { name: "Editar unidad 101" }));
    const dialogo = within(await screen.findByRole("dialog"));
    const placas = dialogo.getByLabelText(/Placas/) as HTMLInputElement;
    fireEvent.change(placas, { target: { value: "PRIMERO" } });
    fireEvent.click(dialogo.getByRole("button", { name: "Guardar unidad" }));
    expect(await dialogo.findByRole("button", { name: "Reintentar" })).toBeTruthy();
    escenario.alMutar = async () => ({});
    fireEvent.click(dialogo.getByRole("button", { name: "Seguir editando" }));
    await waitFor(() => expect(placas.disabled).toBe(false));
    expect(placas.value).toBe("PRIMERO");
    fireEvent.change(placas, { target: { value: "DESPUES" } });
    fireEvent.click(dialogo.getByRole("button", { name: "Guardar unidad" }));
    await waitFor(() => expect(mutaciones.length).toBe(2));
    const cabeceras = mutaciones[1]?.init.headers as Record<string, string>;
    expect(cabeceras["If-Match"]).toBe('"v-u7b"');
    expect(JSON.parse(String(mutaciones[1]?.init.body))).toEqual({ placas: "DESPUES" });
    await waitFor(() => expect(screen.queryByRole("dialog")).toBeNull());
  });

  it("N2/R66: si la fila cambió a otra cosa, no se adopta en silencio: conflicto con «Recargar datos»", async () => {
    const escenario: Escenario = {
      alMutar: async () => {
        escenario.unidades = [{ ...UNIDAD, placas: "DE-OTRO", version: "v-u7b" }];
        throw new TypeError("Red caída");
      },
    };
    montar("cliente_editor", escenario);
    await pulsar(await screen.findByRole("button", { name: "Editar unidad 101" }));
    const dialogo = within(await screen.findByRole("dialog"));
    const placas = dialogo.getByLabelText(/Placas/) as HTMLInputElement;
    fireEvent.change(placas, { target: { value: "PRIMERO" } });
    fireEvent.click(dialogo.getByRole("button", { name: "Guardar unidad" }));
    expect(await dialogo.findByRole("button", { name: "Reintentar" })).toBeTruthy();
    fireEvent.click(dialogo.getByRole("button", { name: "Seguir editando" }));
    expect(await dialogo.findByText(/Alguien cambió estos datos/)).toBeTruthy();
    expect((dialogo.getByLabelText(/Placas/) as HTMLInputElement).value).toBe("PRIMERO");
    escenario.unidades = [
      { ...UNIDAD, placas: "DE-OTRO", telefonos: "477 888 9999", version: "v-u7b" },
    ];
    fireEvent.click(dialogo.getByRole("button", { name: "Recargar datos" }));
    await waitFor(() => expect(dialogo.queryByText(/Alguien cambió estos datos/)).toBeNull());
    expect((dialogo.getByLabelText(/Placas/) as HTMLInputElement).value).toBe("PRIMERO");
    expect((dialogo.getByLabelText(/Teléfonos/) as HTMLInputElement).value).toBe("477 888 9999");
  });

  it("N2/R66: el operador adopta su fila recargada tras «Seguir editando»", async () => {
    const escenario: Escenario = {
      alMutar: async () => {
        escenario.operadores = [{ ...OPERADOR, nombre: "Juan P. Pérez", version: "v-o3b" }];
        throw new TypeError("Red caída");
      },
    };
    const { mutaciones } = montar("cliente_editor", escenario);
    await pulsar(await screen.findByRole("button", { name: "Editar operador Juan Pérez" }));
    const dialogo = within(await screen.findByRole("dialog"));
    const nombre = dialogo.getByLabelText(/Nombre/) as HTMLInputElement;
    fireEvent.change(nombre, { target: { value: "Juan P. Pérez" } });
    fireEvent.click(dialogo.getByRole("button", { name: "Guardar operador" }));
    expect(await dialogo.findByRole("button", { name: "Reintentar" })).toBeTruthy();
    escenario.alMutar = async () => ({});
    fireEvent.click(dialogo.getByRole("button", { name: "Seguir editando" }));
    await waitFor(() => expect(nombre.disabled).toBe(false));
    expect(nombre.value).toBe("Juan P. Pérez");
    const telefonos = dialogo.getByLabelText(/Teléfonos/) as HTMLInputElement;
    fireEvent.change(telefonos, { target: { value: "477 999 8877" } });
    fireEvent.click(dialogo.getByRole("button", { name: "Guardar operador" }));
    await waitFor(() => expect(mutaciones.length).toBe(2));
    const cabeceras = mutaciones[1]?.init.headers as Record<string, string>;
    expect(cabeceras["If-Match"]).toBe('"v-o3b"');
    expect(JSON.parse(String(mutaciones[1]?.init.body))).toEqual({
      telefonos: "477 999 8877",
    });
  });

  it("un conflicto ofrece recargar; si la recarga falla, conserva lo capturado", async () => {
    const escenario: Escenario = {
      alMutar: async () => {
        throw new ErrorDeApi(409, "conflicto", "Alguien cambió estos datos mientras los editabas.");
      },
    };
    montar("cliente_editor", escenario);
    await pulsar(await screen.findByRole("button", { name: "Editar unidad 101" }));
    const dialogo = within(await screen.findByRole("dialog"));
    const placas = dialogo.getByLabelText(/Placas/) as HTMLInputElement;
    fireEvent.change(placas, { target: { value: "CAPTURADO" } });
    fireEvent.click(dialogo.getByRole("button", { name: "Guardar unidad" }));
    expect(await dialogo.findByText(/Alguien cambió estos datos/)).toBeTruthy();

    escenario.agentes = { unidadesFallan: true };
    fireEvent.click(dialogo.getByRole("button", { name: "Recargar datos" }));
    expect(
      await dialogo.findByText(/No se pudieron recargar los datos\. Tu captura se conserva\./),
    ).toBeTruthy();
    expect((dialogo.getByLabelText(/Placas/) as HTMLInputElement).value).toBe("CAPTURADO");

    escenario.agentes = { unidadesFallan: false };
    escenario.unidades = [{ ...UNIDAD, telefonos: "477 000 1111", version: "v-u9" }];
    fireEvent.click(dialogo.getByRole("button", { name: "Recargar datos" }));
    await waitFor(() => {
      expect(dialogo.queryByText(/Alguien cambió estos datos/)).toBeNull();
      expect((dialogo.getByLabelText(/Placas/) as HTMLInputElement).value).toBe("CAPTURADO");
      expect((dialogo.getByLabelText(/Teléfonos/) as HTMLInputElement).value).toBe("477 000 1111");
    });
  });

  it("R66: tras un 409, «Recargar datos» del operador conserva lo escrito, trae lo demás y guarda con la versión nueva", async () => {
    const escenario: Escenario = {
      alMutar: async () => {
        escenario.operadores = [{ ...OPERADOR, telefonos: "477 888 9999", version: "v-o3b" }];
        throw new ErrorDeApi(409, "conflicto", "Alguien cambió estos datos mientras los editabas.");
      },
    };
    const { mutaciones } = montar("cliente_editor", escenario);
    await pulsar(await screen.findByRole("button", { name: "Editar operador Juan Pérez" }));
    const dialogo = within(await screen.findByRole("dialog"));
    const nombre = dialogo.getByLabelText(/Nombre/) as HTMLInputElement;
    const telefonos = dialogo.getByLabelText(/Teléfonos/) as HTMLInputElement;
    fireEvent.change(nombre, { target: { value: "Juan P. Pérez" } });
    fireEvent.click(dialogo.getByRole("button", { name: "Guardar operador" }));
    expect(await dialogo.findByText(/Alguien cambió estos datos/)).toBeTruthy();

    escenario.alMutar = async () => ({});
    fireEvent.click(dialogo.getByRole("button", { name: "Recargar datos" }));
    await waitFor(() => expect(telefonos.value).toBe("477 888 9999"));
    expect(nombre.value).toBe("Juan P. Pérez");
    expect(dialogo.queryByText(/Alguien cambió estos datos/)).toBeNull();

    fireEvent.click(dialogo.getByRole("button", { name: "Guardar operador" }));
    await waitFor(() => expect(mutaciones).toHaveLength(2));
    const cabeceras = mutaciones[1]?.init.headers as Record<string, string>;
    expect(cabeceras["If-Match"]).toBe('"v-o3b"');
    expect(JSON.parse(String(mutaciones[1]?.init.body))).toEqual({ nombre: "Juan P. Pérez" });
    await waitFor(() => expect(screen.queryByRole("dialog")).toBeNull());
  });

  it("dar de baja un operador asignado muestra el 409 y no cierra el diálogo", async () => {
    montar("cliente_editor", {
      alMutar: async () => {
        throw new ErrorDeApi(
          409,
          "operador_asignado",
          "El operador está asignado a la unidad 101. Asígnale otro operador a la unidad antes de darlo de baja.",
        );
      },
    });
    await pulsar(await screen.findByRole("button", { name: "Dar de baja a Juan Pérez" }));
    const dialogo = within(await screen.findByRole("dialog"));
    fireEvent.click(dialogo.getByRole("button", { name: "Dar de baja" }));
    expect(await dialogo.findByText(/El operador está asignado a la unidad 101/)).toBeTruthy();
    expect(screen.getByRole("dialog")).toBeTruthy();
  });

  it("R65: al cargar se ve el Esqueleto de unidades y de operadores", async () => {
    montar("cliente_editor", { cuelga: true });
    expect(await screen.findByText("Cargando unidades")).toBeTruthy();
    expect(screen.getByText("Cargando operadores")).toBeTruthy();
    expect(screen.queryByRole("cell", { name: "101" })).toBeNull();
  });

  it("R65: con más de un cliente, el selector «Cliente» cambia las unidades mostradas", async () => {
    montar("cliente_editor", {
      clientes: [
        { id: 1, nombre: "Transportes Uno" },
        { id: 2, nombre: "Transportes Dos" },
      ],
      unidadesPorCliente: {
        1: [UNIDAD],
        2: [{ ...UNIDAD, id: 8, economico: "202", version: "v-unidad-8" }],
      },
    });
    expect(await screen.findByRole("cell", { name: "101" })).toBeTruthy();
    const selector = screen.getByLabelText(/^Cliente/) as HTMLSelectElement;
    expect(selector.value).toBe("1");
    fireEvent.change(selector, { target: { value: "2" } });
    expect(await screen.findByRole("cell", { name: "202" })).toBeTruthy();
    expect(screen.queryByRole("cell", { name: "101" })).toBeNull();
  });

  it("R66: guardar una unidad muestra el Toast «Unidad 101 guardada»", async () => {
    montar("cliente_editor", { conToasts: true });
    await pulsar(await screen.findByRole("button", { name: "Editar unidad 101" }));
    const dialogo = within(await screen.findByRole("dialog"));
    fireEvent.change(dialogo.getByLabelText(/Placas/), { target: { value: "XYZ-900" } });
    fireEvent.click(dialogo.getByRole("button", { name: "Guardar unidad" }));
    const aviso = await screen.findByRole("status");
    expect(aviso.textContent).toContain("Unidad 101 guardada");
  });

  it("R66: dar de baja a un operador muestra el Toast «Operador Juan Pérez dado de baja»", async () => {
    montar("cliente_editor", { conToasts: true });
    await pulsar(await screen.findByRole("button", { name: "Dar de baja a Juan Pérez" }));
    const dialogo = within(await screen.findByRole("dialog"));
    fireEvent.click(dialogo.getByRole("button", { name: "Dar de baja" }));
    const aviso = await screen.findByRole("status");
    expect(aviso.textContent).toContain("Operador Juan Pérez dado de baja");
  });

  it("R65: si la carga inicial falla, el Aviso ofrece «Reintentar» y al pulsar recarga", async () => {
    const escenario: Escenario = { agentes: { unidadesFallan: true } };
    montar("cliente_editor", escenario);
    expect(await screen.findByText("No se pudieron cargar las unidades.")).toBeTruthy();
    escenario.agentes!.unidadesFallan = false;
    fireEvent.click(screen.getByRole("button", { name: "Reintentar" }));
    expect(await screen.findByRole("cell", { name: "101" })).toBeTruthy();
  });
});
