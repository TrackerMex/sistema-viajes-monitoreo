// @vitest-environment happy-dom
import { QueryClient, QueryClientProvider } from "@tanstack/react-query";
import { cleanup, fireEvent, render, screen, waitFor, within } from "@testing-library/react";
import { afterEach, describe, expect, it, vi } from "vitest";

import { ErrorDeApi, type ClienteApi } from "../../auth/api";
import type { components } from "../../api/tipos";
import { Confirmaciones } from "../Toast";
import { PantallaContactos } from "./PantallaContactos";

type ContactoCatalogo = components["schemas"]["Contacto"];
import { errorCorreo, errorTelefono } from "./validacion";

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

const CONTACTO: ContactoCatalogo = {
  id: 5,
  cliente_id: 1,
  cliente: "Transportes Uno",
  nombre: "María Salas",
  cargo: "Coordinadora",
  area: "Monitoreo",
  prioridad: "Normal",
  // Formatos importados raros: se muestran tal cual aunque no pasen la validación nueva.
  telefonos: ["ext. 123 / (477) 000-0000", "477 555 0101"],
  correos: ["maria@ejemplo"],
  acciones: "Realizar Llamada Telefónica",
  observaciones: "Turno nocturno",
  version: "v-contacto-5",
};

interface Escenario {
  contactos?: ContactoCatalogo[];
  contactosPorCliente?: Record<number, ContactoCatalogo[]>;
  clientes?: Array<{ id: number; nombre: string }>;
  /** La carga nunca resuelve: para asertar el Esqueleto (R67). */
  cuelga?: boolean;
  /** Si se prende tras la carga, la recarga falla y conserva la tabla (R67). */
  contactosFallan?: boolean;
  conToasts?: boolean;
  fase?: typeof FASE_OK;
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
    if (ruta.startsWith("/api/v2/contactos"))
      return { contactos: escenario.contactos ?? [CONTACTO] };
    throw new Error(`Ruta no simulada: ${ruta}`);
  });
  const api = Object.assign(peticion, {
    GET: async (ruta: string, opciones?: { params?: { query?: { cliente?: number } } }) => {
      if (ruta === "/api/v2/fase") return { data: escenario.fase ?? { ...FASE_OK } };
      if (ruta === "/api/v2/contactos") {
        if (escenario.cuelga) return new Promise<never>(() => {});
        if (escenario.contactosFallan)
          throw new ErrorDeApi(503, "base_no_disponible", "La base no respondió.");
        const porCliente =
          opciones?.params?.query?.cliente !== undefined
            ? escenario.contactosPorCliente?.[opciones.params.query.cliente]
            : undefined;
        return { data: { contactos: porCliente ?? escenario.contactos ?? [CONTACTO] } };
      }
      throw new Error(`Ruta no simulada: ${ruta}`);
    },
  }) as unknown as ClienteApi;
  const queryClient = new QueryClient({ defaultOptions: { queries: { retry: false } } });
  const pantalla = (
    <PantallaContactos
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
  return { mutaciones, queryClient };
}

describe("R67: pantalla Contactos de monitoreo", () => {
  it("muestra el directorio con teléfonos y correos como enlaces, tal cual vinieron", async () => {
    montar("cliente_editor");
    expect(await screen.findByRole("cell", { name: "María Salas" })).toBeTruthy();
    const raro = screen.getByRole("link", { name: "ext. 123 / (477) 000-0000" });
    expect(raro.getAttribute("href")).toContain("tel:");
    const correo = screen.getByRole("link", { name: "maria@ejemplo" });
    expect(correo.getAttribute("href")).toBe("mailto:maria@ejemplo");
    expect(screen.getByRole("button", { name: "Agregar contacto" })).toBeTruthy();
    expect(screen.getByRole("button", { name: "Editar contacto María Salas" })).toBeTruthy();
    expect(screen.getByRole("button", { name: "Quitar contacto María Salas" })).toBeTruthy();
  });

  it("para cliente_lector no hay botones de alta, cambio ni baja", async () => {
    montar("cliente_lector");
    expect(await screen.findByRole("cell", { name: "María Salas" })).toBeTruthy();
    expect(screen.queryByRole("button", { name: /Agregar|Editar|Quitar/ })).toBeNull();
  });

  it("el diálogo muestra los formatos importados y, al guardar sin corregirlos, explica qué corregir", async () => {
    const { mutaciones } = montar("cliente_editor");
    await pulsar(await screen.findByRole("button", { name: "Editar contacto María Salas" }));
    const dialogo = within(await screen.findByRole("dialog"));
    expect((dialogo.getByLabelText(/Teléfono 1/) as HTMLInputElement).value).toBe(
      "ext. 123 / (477) 000-0000",
    );
    expect((dialogo.getByLabelText(/Correo 1/) as HTMLInputElement).value).toBe("maria@ejemplo");
    fireEvent.change(dialogo.getByLabelText(/Cargo/), { target: { value: "Gerente" } });
    fireEvent.click(dialogo.getByRole("button", { name: "Guardar contacto" }));
    expect(await dialogo.findByText(/El teléfono solo puede llevar dígitos/)).toBeTruthy();
    expect(mutaciones).toHaveLength(0);
    expect(screen.getByRole("dialog")).toBeTruthy();
  });

  it("al corregir el teléfono, el PATCH manda solo ese campo cambiado", async () => {
    const { mutaciones } = montar("cliente_editor");
    await pulsar(await screen.findByRole("button", { name: "Editar contacto María Salas" }));
    const dialogo = within(await screen.findByRole("dialog"));
    fireEvent.change(dialogo.getByLabelText(/Teléfono 1/), {
      target: { value: "477 000 0000" },
    });
    fireEvent.change(dialogo.getByLabelText(/Correo 1/), {
      target: { value: "maria@ejemplo.com" },
    });
    fireEvent.click(dialogo.getByRole("button", { name: "Guardar contacto" }));
    await waitFor(() => expect(mutaciones).toHaveLength(1));
    expect(mutaciones[0]?.ruta).toBe("/api/v2/contactos/5");
    expect(JSON.parse(String(mutaciones[0]?.init.body))).toEqual({
      telefonos: ["477 000 0000", "477 555 0101"],
      correos: ["maria@ejemplo.com"],
    });
    const cabeceras = mutaciones[0]?.init.headers as Record<string, string>;
    expect(cabeceras["If-Match"]).toBe('"v-contacto-5"');
    expect(cabeceras["Idempotency-Key"]).toMatch(/^[0-9a-f-]{36}$/);
  });

  it("hallazgo 4: con reintento pendiente los medios se bloquean hasta «Seguir editando»", async () => {
    let fallos = 1;
    montar("cliente_editor", {
      alMutar: async () => {
        if (fallos-- > 0) throw new TypeError("Red caída");
        return {};
      },
    });
    await pulsar(await screen.findByRole("button", { name: "Editar contacto María Salas" }));
    const dialogo = within(await screen.findByRole("dialog"));
    fireEvent.change(dialogo.getByLabelText(/Teléfono 1/), {
      target: { value: "477 000 0000" },
    });
    fireEvent.change(dialogo.getByLabelText(/Correo 1/), {
      target: { value: "maria@ejemplo.com" },
    });
    fireEvent.click(dialogo.getByRole("button", { name: "Guardar contacto" }));
    expect(await dialogo.findByRole("button", { name: "Reintentar" })).toBeTruthy();
    const telefono = dialogo.getByLabelText(/Teléfono 1/) as HTMLInputElement;
    await waitFor(() => expect(telefono.disabled).toBe(true));
    fireEvent.click(dialogo.getByRole("button", { name: "Seguir editando" }));
    await waitFor(() => expect(telefono.disabled).toBe(false));
  });

  it("N2/R66: si el guardado sí llegó, «Seguir editando» adopta el contacto recargado y el siguiente guardado usa su versión", async () => {
    const escenario: Escenario = {
      alMutar: async () => {
        escenario.contactos = [
          {
            ...CONTACTO,
            telefonos: ["477 000 0000", "477 555 0101"],
            correos: ["maria@ejemplo.com"],
            version: "v-c5b",
          },
        ];
        throw new TypeError("Red caída");
      },
    };
    const { mutaciones } = montar("cliente_editor", escenario);
    await pulsar(await screen.findByRole("button", { name: "Editar contacto María Salas" }));
    const dialogo = within(await screen.findByRole("dialog"));
    fireEvent.change(dialogo.getByLabelText(/Teléfono 1/), {
      target: { value: "477 000 0000" },
    });
    fireEvent.change(dialogo.getByLabelText(/Correo 1/), {
      target: { value: "maria@ejemplo.com" },
    });
    fireEvent.click(dialogo.getByRole("button", { name: "Guardar contacto" }));
    expect(await dialogo.findByRole("button", { name: "Reintentar" })).toBeTruthy();
    escenario.alMutar = async () => ({});
    fireEvent.click(dialogo.getByRole("button", { name: "Seguir editando" }));
    const cargo = dialogo.getByLabelText(/Cargo/) as HTMLInputElement;
    await waitFor(() => expect(cargo.disabled).toBe(false));
    fireEvent.change(cargo, { target: { value: "Gerente" } });
    fireEvent.click(dialogo.getByRole("button", { name: "Guardar contacto" }));
    await waitFor(() => expect(mutaciones.length).toBe(2));
    const cabeceras = mutaciones[1]?.init.headers as Record<string, string>;
    expect(cabeceras["If-Match"]).toBe('"v-c5b"');
    expect(JSON.parse(String(mutaciones[1]?.init.body))).toEqual({ cargo: "Gerente" });
  });

  it("sin nombre o sin ningún medio de contacto no envía", async () => {
    const { mutaciones } = montar("cliente_editor");
    await pulsar(await screen.findByRole("button", { name: "Agregar contacto" }));
    const dialogo = within(await screen.findByRole("dialog"));
    fireEvent.click(dialogo.getByRole("button", { name: "Guardar contacto" }));
    expect(await dialogo.findByText(/El nombre es obligatorio/)).toBeTruthy();
    expect(dialogo.getByText(/Agrega al menos un teléfono o un correo/)).toBeTruthy();
    expect(mutaciones).toHaveLength(0);
  });

  it("un 400 de la API se muestra bajo el campo que nombra", async () => {
    montar("cliente_editor", {
      alMutar: async () => {
        throw new ErrorDeApi(400, "datos_invalidos", "Revisa «nombre»: no puede ir vacío.");
      },
    });
    await pulsar(await screen.findByRole("button", { name: "Editar contacto María Salas" }));
    const dialogo = within(await screen.findByRole("dialog"));
    fireEvent.change(dialogo.getByLabelText(/Teléfono 1/), { target: { value: "477 000 0000" } });
    fireEvent.change(dialogo.getByLabelText(/Correo 1/), {
      target: { value: "maria@ejemplo.com" },
    });
    fireEvent.click(dialogo.getByRole("button", { name: "Guardar contacto" }));
    expect(await dialogo.findByText(/no puede ir vacío/)).toBeTruthy();
    expect(screen.getByRole("dialog")).toBeTruthy();
  });

  it("un 400 en «cargo» va a su campo y no a un aviso general", async () => {
    montar("cliente_editor", {
      alMutar: async () => {
        throw new ErrorDeApi(
          400,
          "datos_invalidos",
          "Revisa «cargo»: debe tener como máximo 150 caracteres.",
        );
      },
    });
    await pulsar(await screen.findByRole("button", { name: "Editar contacto María Salas" }));
    const dialogo = within(await screen.findByRole("dialog"));
    fireEvent.change(dialogo.getByLabelText(/Teléfono 1/), {
      target: { value: "477 000 0000" },
    });
    fireEvent.change(dialogo.getByLabelText(/Correo 1/), {
      target: { value: "maria@ejemplo.com" },
    });
    fireEvent.click(dialogo.getByRole("button", { name: "Guardar contacto" }));
    expect(await dialogo.findByText(/debe tener como máximo 150 caracteres/)).toBeTruthy();
    expect(dialogo.getByLabelText(/Cargo/).getAttribute("aria-invalid")).toBe("true");
    expect(screen.getByRole("dialog")).toBeTruthy();
  });

  it("con la fase en solo lectura las acciones se deshabilitan con el texto neutro (R59)", async () => {
    montar("cliente_editor", {
      fase: { escritura_nativa: false, solo_lectura: true, atrasado: false, ultimo_refresco: null },
    });
    const agregar = await screen.findByRole("button", { name: "Agregar contacto" });
    await waitFor(() => expect((agregar as HTMLButtonElement).disabled).toBe(true));
    expect(
      screen.getAllByText(
        /No se pueden guardar cambios: la aplicación está en modo de solo lectura\./,
      ).length,
    ).toBeGreaterThanOrEqual(1);
  });
});

describe("R65/R67: faltantes de trazabilidad (Esqueleto, vacío, recarga, cliente, opciones y Toast)", () => {
  it("R67: al cargar se ve el Esqueleto «Cargando contactos»", async () => {
    montar("cliente_editor", { cuelga: true });
    expect(await screen.findByText("Cargando contactos")).toBeTruthy();
    expect(screen.queryByRole("cell", { name: "María Salas" })).toBeNull();
  });

  it("R67: sin contactos, el Vacio invita a agregar el primero", async () => {
    montar("cliente_editor", { contactos: [] });
    expect(
      await screen.findByText(
        "Todavía no hay contactos. Agrega el primero para el directorio de monitoreo.",
      ),
    ).toBeTruthy();
  });

  it("R67: un error al recargar conserva la tabla y ofrece Reintentar", async () => {
    const escenario: Escenario = {};
    const { queryClient } = montar("cliente_editor", escenario);
    expect(await screen.findByRole("cell", { name: "María Salas" })).toBeTruthy();
    escenario.contactosFallan = true;
    await waitFor(async () => {
      await queryClient.invalidateQueries({ queryKey: ["portal-contactos", 1] });
    });
    expect(await screen.findByText(/No se pudo actualizar la lista de contactos/)).toBeTruthy();
    expect(screen.getByRole("cell", { name: "María Salas" })).toBeTruthy();
    expect(screen.getByRole("button", { name: "Reintentar" })).toBeTruthy();
  });

  it("R67: con más de un cliente, el selector «Cliente» cambia los contactos mostrados", async () => {
    montar("cliente_editor", {
      clientes: [
        { id: 1, nombre: "Transportes Uno" },
        { id: 2, nombre: "Transportes Dos" },
      ],
      contactosPorCliente: {
        1: [CONTACTO],
        2: [{ ...CONTACTO, id: 6, nombre: "Otro Nombre" }],
      },
    });
    expect(await screen.findByRole("cell", { name: "María Salas" })).toBeTruthy();
    const selector = screen.getByLabelText(/^Cliente/) as HTMLSelectElement;
    expect(selector.value).toBe("1");
    fireEvent.change(selector, { target: { value: "2" } });
    expect(await screen.findByRole("cell", { name: "Otro Nombre" })).toBeTruthy();
    expect(screen.queryByRole("cell", { name: "María Salas" })).toBeNull();
  });

  it("R67: el diálogo ofrece las opciones del PHP de área, prioridad y acciones", async () => {
    montar("cliente_editor");
    await pulsar(await screen.findByRole("button", { name: "Editar contacto María Salas" }));
    const dialogo = within(await screen.findByRole("dialog"));
    const area = dialogo.getByLabelText(/Área/) as HTMLSelectElement;
    expect([...area.options].map((opcion) => opcion.textContent)).toEqual([
      "Sin área",
      "Monitoreo",
      "Seguridad",
      "Emergencias",
      "Mantenimiento",
    ]);
    for (const etiqueta of ["Crítica", "Relevante", "Ordinaria"])
      expect(dialogo.getAllByLabelText(etiqueta).length).toBeGreaterThanOrEqual(1);
    for (const etiqueta of ["Realizar Llamada Telefónica", "Enviar Correo", "Generar Informe"])
      expect(dialogo.getAllByLabelText(etiqueta).length).toBeGreaterThanOrEqual(1);
  });

  it("R66: guardar un contacto muestra el Toast «Contacto María Salas guardado»", async () => {
    montar("cliente_editor", { conToasts: true });
    await pulsar(await screen.findByRole("button", { name: "Editar contacto María Salas" }));
    const dialogo = within(await screen.findByRole("dialog"));
    fireEvent.change(dialogo.getByLabelText(/Teléfono 1/), { target: { value: "477 000 0000" } });
    fireEvent.change(dialogo.getByLabelText(/Correo 1/), {
      target: { value: "maria@ejemplo.com" },
    });
    fireEvent.click(dialogo.getByRole("button", { name: "Guardar contacto" }));
    const aviso = await screen.findByRole("status");
    expect(aviso.textContent).toContain("Contacto María Salas guardado");
  });

  it("R67: si la carga inicial falla, el Aviso ofrece «Reintentar» y al pulsar recarga", async () => {
    const escenario: Escenario = { contactosFallan: true };
    montar("cliente_editor", escenario);
    expect(await screen.findByText("No se pudieron cargar los contactos.")).toBeTruthy();
    escenario.contactosFallan = false;
    fireEvent.click(screen.getByRole("button", { name: "Reintentar" }));
    expect(await screen.findByRole("cell", { name: "María Salas" })).toBeTruthy();
  });

  it("R67: tras un 409, «Recargar datos» conserva lo escrito y refresca solo lo que no se tocó", async () => {
    const baseLimpia: ContactoCatalogo = {
      ...CONTACTO,
      telefonos: ["477 123 4567"],
      correos: ["maria@ejemplo.com"],
    };
    const escenario: Escenario = {
      contactosPorCliente: { 1: [baseLimpia] },
      alMutar: async () => {
        throw new ErrorDeApi(409, "conflicto", "Alguien cambió estos datos mientras los editabas.");
      },
    };
    const { mutaciones } = montar("cliente_editor", escenario);
    await pulsar(await screen.findByRole("button", { name: "Editar contacto María Salas" }));
    const dialogo = within(await screen.findByRole("dialog"));
    const cargo = dialogo.getByLabelText(/Cargo/) as HTMLInputElement;
    fireEvent.change(cargo, { target: { value: "Directora de Tráfico" } });
    fireEvent.click(dialogo.getByRole("button", { name: "Guardar contacto" }));
    expect(await dialogo.findByText(/Alguien cambió estos datos/)).toBeTruthy();

    escenario.contactosPorCliente = {
      1: [{ ...baseLimpia, observaciones: "Turno nocturno", version: "v-c9" }],
    };
    fireEvent.click(dialogo.getByRole("button", { name: "Recargar datos" }));
    await waitFor(() => expect(dialogo.queryByText(/Alguien cambió estos datos/)).toBeNull());
    expect((dialogo.getByLabelText(/Cargo/) as HTMLInputElement).value).toBe(
      "Directora de Tráfico",
    );
    expect((dialogo.getByLabelText(/Observaciones/) as HTMLTextAreaElement).value).toBe(
      "Turno nocturno",
    );

    escenario.alMutar = async () => ({});
    fireEvent.click(dialogo.getByRole("button", { name: "Guardar contacto" }));
    await waitFor(() => expect(mutaciones.length).toBe(2));
    const cabeceras = mutaciones[1]?.init.headers as Record<string, string>;
    expect(cabeceras["If-Match"]).toBe('"v-c9"');
    expect(JSON.parse(String(mutaciones[1]?.init.body))).toEqual({
      cargo: "Directora de Tráfico",
    });
  });
});

describe("R39: validación de teléfonos y correos de contacto", () => {
  it("acepta los formatos del diseño y rechaza los importados raros explicando la corrección", () => {
    expect(errorTelefono("477 123 4567")).toBeUndefined();
    expect(errorTelefono("+52 (477) 123-4567")).toBeUndefined();
    expect(errorTelefono("")).toBeUndefined();
    expect(errorTelefono("ext. 123") ?? "").toMatch(/solo puede llevar dígitos/);
    expect(errorTelefono("123") ?? "").toMatch(/entre 7 y 20 caracteres/);
    expect(errorTelefono("477-ABC-4567") ?? "").toMatch(/solo puede llevar dígitos/);
    expect(errorCorreo("maria@ejemplo.com")).toBeUndefined();
    expect(errorCorreo("maria@ejemplo") ?? "").toMatch(/punto en el dominio/);
    expect(errorCorreo("maria@@ejemplo.com") ?? "").toMatch(/una sola @/);
    expect(errorCorreo("con espacios@ejemplo.com") ?? "").toMatch(/sin espacios/);
  });
});
