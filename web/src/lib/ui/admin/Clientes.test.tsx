// @vitest-environment happy-dom
// migracion-administracion, R2, R5, R6, R10, R13, R21, R22 y R23: catálogo
// de clientes, alta, renombrado, baja y reactivación con confirmación y
// alta combinada de cliente y usuario.
import { cleanup, fireEvent, screen, waitFor, within } from "@testing-library/react";
import { afterEach, describe, expect, it, vi } from "vitest";

import type { ClienteAdmin } from "../../api/administracion";
import { montarConRouter } from "../prueba/router";
import { Clientes, type PropsDeClientes } from "./Clientes";

const VERSION = "a".repeat(64);

function cliente(parcial: Partial<ClienteAdmin> = {}): ClienteAdmin {
  return {
    id: 7,
    nombre: "Transportes del Norte",
    slug: "transportes-del-norte",
    activo: true,
    created_at: "2026-12-15T08:00:00-06:00",
    unidades_activas: 12,
    usuarios_asignados: 3,
    version: VERSION,
    ...parcial,
  };
}

function props(parcial: Partial<PropsDeClientes> = {}): PropsDeClientes {
  return {
    clientes: [cliente()],
    soloLectura: false,
    aviso: null,
    guardando: false,
    deshabilitado: false,
    alCrearCliente: vi.fn(async () => true),
    alRenombrarCliente: vi.fn(async () => true),
    alCambiarEstadoCliente: vi.fn(async () => true),
    alCrearClienteUsuario: vi.fn(async () => true),
    ...parcial,
  };
}

afterEach(cleanup);

describe("R2 R13 R21: catálogo de clientes", () => {
  it("muestra nombre, estado con texto, fecha de alta y ambos conteos", async () => {
    await montarConRouter(() => <Clientes {...props()} />);
    const tarjeta = within(await screen.findByRole("article"));
    expect(tarjeta.getByText("Transportes del Norte")).toBeTruthy();
    expect(tarjeta.getByText("Activo")).toBeTruthy();
    expect(tarjeta.getByText(/15\/12\/2026/)).toBeTruthy();
    expect(tarjeta.getByText(/12 unidades activas/)).toBeTruthy();
    expect(tarjeta.getByText(/3 usuarios asignados/)).toBeTruthy();
  });

  it("R21: vacío muestra «Aún no hay clientes» con «Agregar cliente»", async () => {
    await montarConRouter(() => <Clientes {...props({ clientes: [] })} />);
    expect(await screen.findByText("Aún no hay clientes")).toBeTruthy();
    expect(screen.getByRole("button", { name: "Agregar cliente" })).toBeTruthy();
  });

  it("R21: en solo lectura omite las acciones de escritura", async () => {
    await montarConRouter(() => <Clientes {...props({ soloLectura: true })} />);
    expect(await screen.findByText("Transportes del Norte")).toBeTruthy();
    expect(screen.queryByRole("button", { name: "Agregar cliente" })).toBeNull();
    expect(screen.queryByRole("button", { name: "Agregar cliente y usuario" })).toBeNull();
    expect(screen.queryByRole("button", { name: "Renombrar" })).toBeNull();
    expect(screen.queryByRole("button", { name: "Desactivar" })).toBeNull();
  });
});

describe("R5 R6 R22: alta y renombrado de cliente", () => {
  it("valida el nombre junto al campo y guarda el nombre recortado", async () => {
    const alCrearCliente = vi.fn(async () => true);
    await montarConRouter(() => <Clientes {...props({ alCrearCliente })} />);
    fireEvent.click(await screen.findByRole("button", { name: "Agregar cliente" }));
    const dialogo = within(await screen.findByRole("dialog"));
    fireEvent.click(dialogo.getByRole("button", { name: "Guardar cliente" }));
    expect(await dialogo.findByText(/entre 1 y 150 caracteres/)).toBeTruthy();
    expect(alCrearCliente).not.toHaveBeenCalled();

    fireEvent.change(dialogo.getByLabelText(/Nombre del cliente/), {
      target: { value: "  Logística Bajío  " },
    });
    fireEvent.click(dialogo.getByRole("button", { name: "Guardar cliente" }));
    await waitFor(() => expect(alCrearCliente).toHaveBeenCalledWith("Logística Bajío"));
    await waitFor(() => expect(screen.queryByRole("dialog")).toBeNull());
  });

  it("conserva la captura en el diálogo cuando el guardado no se confirma", async () => {
    const alRenombrarCliente = vi.fn(async () => false);
    await montarConRouter(() => <Clientes {...props({ alRenombrarCliente })} />);
    fireEvent.click(await screen.findByRole("button", { name: "Renombrar" }));
    const dialogo = within(await screen.findByRole("dialog"));
    const campo = dialogo.getByLabelText(/Nuevo nombre del cliente/) as HTMLInputElement;
    fireEvent.change(campo, { target: { value: "Transportes del Norte SA" } });
    fireEvent.click(dialogo.getByRole("button", { name: "Guardar cliente" }));
    await waitFor(() => expect(alRenombrarCliente).toHaveBeenCalled());
    expect((dialogo.getByLabelText(/Nuevo nombre del cliente/) as HTMLInputElement).value).toBe(
      "Transportes del Norte SA",
    );
  });
});

describe("R22: los diálogos con campos se envían con Enter (formulario)", () => {
  it("el alta guarda al enviar el formulario y su botón es type=submit", async () => {
    const alCrearCliente = vi.fn(async () => true);
    await montarConRouter(() => <Clientes {...props({ alCrearCliente })} />);
    fireEvent.click(await screen.findByRole("button", { name: "Agregar cliente" }));
    const dialogoEl = await screen.findByRole("dialog");
    const dialogo = within(dialogoEl);
    fireEvent.change(dialogo.getByLabelText(/Nombre del cliente/), {
      target: { value: "Logística Bajío" },
    });
    const boton = dialogo.getByRole("button", { name: "Guardar cliente" }) as HTMLButtonElement;
    expect(boton.type).toBe("submit");
    const formulario = dialogoEl.querySelector("form");
    expect(formulario).toBeTruthy();
    fireEvent.submit(formulario!);
    await waitFor(() => expect(alCrearCliente).toHaveBeenCalledWith("Logística Bajío"));
  });

  it("renombrar y la alta combinada también se envían con el formulario", async () => {
    const alRenombrarCliente = vi.fn(async () => true);
    const alCrearClienteUsuario = vi.fn(async () => true);
    await montarConRouter(() => (
      <Clientes {...props({ alRenombrarCliente, alCrearClienteUsuario })} />
    ));
    fireEvent.click(await screen.findByRole("button", { name: "Renombrar" }));
    let dialogoEl = await screen.findByRole("dialog");
    const dialogoRenombrar = within(dialogoEl);
    fireEvent.change(dialogoRenombrar.getByLabelText(/Nuevo nombre del cliente/), {
      target: { value: "Transportes del Norte SA" },
    });
    expect(
      (dialogoRenombrar.getByRole("button", { name: "Guardar cliente" }) as HTMLButtonElement).type,
    ).toBe("submit");
    fireEvent.submit(dialogoEl.querySelector("form")!);
    await waitFor(() => expect(alRenombrarCliente).toHaveBeenCalled());
    await waitFor(() => expect(screen.queryByRole("dialog")).toBeNull());

    fireEvent.click(screen.getByRole("button", { name: "Agregar cliente y usuario" }));
    dialogoEl = await screen.findByRole("dialog");
    const dialogoCombinada = within(dialogoEl);
    fireEvent.change(dialogoCombinada.getByLabelText(/Nombre del cliente/), {
      target: { value: "Alimentos del Centro" },
    });
    fireEvent.change(dialogoCombinada.getByLabelText(/Nombre del usuario/), {
      target: { value: "María Solís" },
    });
    fireEvent.change(dialogoCombinada.getByLabelText(/Correo del usuario/), {
      target: { value: "maria@example.com" },
    });
    expect(
      (
        dialogoCombinada.getByRole("button", {
          name: "Guardar cliente y usuario",
        }) as HTMLButtonElement
      ).type,
    ).toBe("submit");
    fireEvent.submit(dialogoEl.querySelector("form")!);
    await waitFor(() =>
      expect(alCrearClienteUsuario).toHaveBeenCalledWith({
        cliente_nombre: "Alimentos del Centro",
        nombre: "María Solís",
        correo: "maria@example.com",
        rol: "cliente_editor",
      }),
    );
  });
});

describe("R13 R23: baja y reactivación con confirmación", () => {
  it("desactivar nombra al cliente, explica el efecto y pide Cancelar o Confirmar", async () => {
    const alCambiarEstadoCliente = vi.fn(async () => true);
    await montarConRouter(() => <Clientes {...props({ alCambiarEstadoCliente })} />);
    fireEvent.click(await screen.findByRole("button", { name: "Desactivar" }));
    const dialogo = within(await screen.findByRole("dialog"));
    expect(dialogo.getByText(/Transportes del Norte/)).toBeTruthy();
    expect(dialogo.getByText(/perderán acceso a sus datos/)).toBeTruthy();

    fireEvent.click(dialogo.getByRole("button", { name: "Cancelar" }));
    await waitFor(() => expect(screen.queryByRole("dialog")).toBeNull());
    expect(alCambiarEstadoCliente).not.toHaveBeenCalled();

    fireEvent.click(screen.getByRole("button", { name: "Desactivar" }));
    const dialogo2 = within(await screen.findByRole("dialog"));
    fireEvent.click(dialogo2.getByRole("button", { name: "Confirmar" }));
    await waitFor(() =>
      expect(alCambiarEstadoCliente).toHaveBeenCalledWith(
        expect.objectContaining({ id: 7 }),
        false,
      ),
    );
  });

  it("reactivar un cliente inactivo conserva su ficha y pide confirmación", async () => {
    const alCambiarEstadoCliente = vi.fn(async () => true);
    const inactivo = cliente({ activo: false, nombre: "Logística Bajío" });
    await montarConRouter(() => (
      <Clientes {...props({ clientes: [inactivo], alCambiarEstadoCliente })} />
    ));
    const tarjeta = within(await screen.findByRole("article"));
    expect(tarjeta.getByText("Inactivo")).toBeTruthy();
    fireEvent.click(tarjeta.getByRole("button", { name: "Reactivar" }));
    const dialogo = within(await screen.findByRole("dialog"));
    expect(dialogo.getByText(/recuperarán.*acceso|recuperará.*acceso/)).toBeTruthy();
    fireEvent.click(dialogo.getByRole("button", { name: "Confirmar" }));
    await waitFor(() => expect(alCambiarEstadoCliente).toHaveBeenCalledWith(inactivo, true));
  });
});

describe("R10: alta combinada de cliente y usuario", () => {
  it("con cliente nuevo envía cliente_nombre, usuario y rol cliente", async () => {
    const alCrearClienteUsuario = vi.fn(async () => true);
    await montarConRouter(() => <Clientes {...props({ alCrearClienteUsuario })} />);
    fireEvent.click(await screen.findByRole("button", { name: "Agregar cliente y usuario" }));
    const dialogo = within(await screen.findByRole("dialog"));
    fireEvent.change(dialogo.getByLabelText(/Nombre del cliente/), {
      target: { value: "Alimentos del Centro" },
    });
    fireEvent.change(dialogo.getByLabelText(/Nombre del usuario/), {
      target: { value: "María Solís" },
    });
    fireEvent.change(dialogo.getByLabelText(/Correo del usuario/), {
      target: { value: "maria@example.com" },
    });
    // Los nombres de rol salen de ROLES_ASIGNABLES, como en Usuarios.
    expect(dialogo.getByRole("option", { name: "Cliente editor" })).toBeTruthy();
    expect(dialogo.getByRole("option", { name: "Cliente lector" })).toBeTruthy();
    expect(dialogo.queryByRole("option", { name: "Editor de cliente" })).toBeNull();
    expect(dialogo.queryByRole("option", { name: "Monitorista" })).toBeNull();
    fireEvent.change(dialogo.getByLabelText(/Rol/), { target: { value: "cliente_lector" } });
    fireEvent.click(dialogo.getByRole("button", { name: "Guardar cliente y usuario" }));
    await waitFor(() =>
      expect(alCrearClienteUsuario).toHaveBeenCalledWith({
        cliente_nombre: "Alimentos del Centro",
        nombre: "María Solís",
        correo: "maria@example.com",
        rol: "cliente_lector",
      }),
    );
  });

  it("con cliente existente lo envía por id y no pide el nombre del cliente", async () => {
    const alCrearClienteUsuario = vi.fn(async () => true);
    await montarConRouter(() => <Clientes {...props({ alCrearClienteUsuario })} />);
    fireEvent.click(await screen.findByRole("button", { name: "Agregar cliente y usuario" }));
    const dialogo = within(await screen.findByRole("dialog"));
    fireEvent.change(dialogo.getByLabelText(/Cliente/), { target: { value: "7" } });
    expect(dialogo.queryByLabelText(/Nombre del cliente/)).toBeNull();
    fireEvent.change(dialogo.getByLabelText(/Nombre del usuario/), {
      target: { value: "Ana Pérez" },
    });
    fireEvent.change(dialogo.getByLabelText(/Correo del usuario/), {
      target: { value: "ana@example.com" },
    });
    fireEvent.click(dialogo.getByRole("button", { name: "Guardar cliente y usuario" }));
    await waitFor(() =>
      expect(alCrearClienteUsuario).toHaveBeenCalledWith({
        cliente_id: 7,
        nombre: "Ana Pérez",
        correo: "ana@example.com",
        rol: "cliente_editor",
      }),
    );
  });

  it("valida correo y nombres junto a cada campo antes de guardar", async () => {
    const alCrearClienteUsuario = vi.fn(async () => true);
    await montarConRouter(() => <Clientes {...props({ alCrearClienteUsuario })} />);
    fireEvent.click(await screen.findByRole("button", { name: "Agregar cliente y usuario" }));
    const dialogo = within(await screen.findByRole("dialog"));
    fireEvent.change(dialogo.getByLabelText(/Nombre del usuario/), {
      target: { value: "Ana Pérez" },
    });
    fireEvent.change(dialogo.getByLabelText(/Correo del usuario/), {
      target: { value: "no-es-correo" },
    });
    fireEvent.click(dialogo.getByRole("button", { name: "Guardar cliente y usuario" }));
    expect(await dialogo.findByText(/correo válido/i)).toBeTruthy();
    expect(alCrearClienteUsuario).not.toHaveBeenCalled();
  });
});
