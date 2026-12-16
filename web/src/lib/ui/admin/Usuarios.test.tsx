// @vitest-environment happy-dom
// migracion-administracion (14), R3, R7, R9, R11, R12, R20-R24: catálogo de
// usuarios en Tabla con filas apiladas en móvil, alta, edición de nombre y
// rol, asignación de clientes, baja y reactivación, con diálogos de
// confirmación que nombran a la persona y devuelven el foco.
import { QueryClient, QueryClientProvider } from "@tanstack/react-query";
import { act, cleanup, fireEvent, render, screen, waitFor, within } from "@testing-library/react";
import { afterEach, describe, expect, it, vi } from "vitest";

import type { ClienteApi } from "../../auth/api";
import type { ClienteParaAsignar, CuentaAdmin } from "../../dominio/administracion";
import { VistaUsuariosAdmin } from "./VistaUsuarios";
import { Usuarios, type OperacionesDeUsuarios } from "./Usuarios";

afterEach(cleanup);

const CLIENTES: ClienteParaAsignar[] = [
  { id: 1, nombre: "Alimentos del Bajío", activo: true },
  { id: 2, nombre: "Transportes del Norte, S.A. de C.V.", activo: true },
  { id: 3, nombre: "Cliente Inactivo Viejo", activo: false },
];

function cuenta(parcial: Partial<CuentaAdmin> = {}): CuentaAdmin {
  return {
    id: 11,
    nombre: "María Fernanda Hernández Villalobos",
    correo: "maria@example.com",
    activo: true,
    created_at: "2026-12-16T15:30:00-06:00",
    rol: "cliente_editor",
    origen: "decision",
    motivo: null,
    vinculado: true,
    clientes: [{ id: 1, nombre: "Alimentos del Bajío", activo: true }],
    version: "v11",
    ...parcial,
  };
}

function operaciones(parcial: Partial<OperacionesDeUsuarios> = {}): OperacionesDeUsuarios {
  return {
    alCrear: vi.fn(async () => true),
    alEditar: vi.fn(async () => true),
    alReemplazarClientes: vi.fn(async () => true),
    alCambiarActivo: vi.fn(async () => true),
    ...parcial,
  };
}

function montar(ops = operaciones(), resto: Partial<Parameters<typeof Usuarios>[0]> = {}) {
  render(<Usuarios usuarios={[cuenta()]} clientes={CLIENTES} operaciones={ops} {...resto} />);
  return ops;
}

function filaDe(nombre: string): HTMLElement {
  const fila = screen.getByText(nombre).closest("tr");
  if (!fila) throw new Error(`Sin fila para ${nombre}`);
  return fila;
}

async function abrirDialogo(boton: HTMLElement) {
  fireEvent.click(boton);
  return screen.findByRole("dialog");
}

// Se clica la etiqueta de la casilla: clicar el botón dentro del label
// dispara dos veces en happy-dom.
function alternarCasilla(dialogo: HTMLElement, nombre: RegExp) {
  const casilla = within(dialogo).getByRole("checkbox", { name: nombre });
  const etiqueta = casilla.closest("label");
  if (!etiqueta) throw new Error("Casilla sin etiqueta");
  fireEvent.click(etiqueta);
}

describe("R3: catálogo de usuarios", () => {
  it("muestra nombre completo, correo, rol, estado de acceso, clientes, fecha de alta y acciones", async () => {
    const admin = cuenta({
      id: 12,
      nombre: "Admin General",
      correo: "admin@example.com",
      rol: "admin",
      clientes: [],
    });
    const pendienteRol = cuenta({
      id: 13,
      nombre: "Editor Pendiente",
      correo: "editor@example.com",
      rol: null,
      origen: null,
      motivo: "editor_legacy",
      clientes: [],
    });
    const pendienteVinculo = cuenta({
      id: 14,
      nombre: "Sin Vincular",
      correo: "vinculo@example.com",
      rol: "monitorista",
      vinculado: false,
      clientes: [],
    });
    montar(operaciones(), { usuarios: [cuenta(), admin, pendienteRol, pendienteVinculo] });

    const fila = filaDe("María Fernanda Hernández Villalobos");
    expect(within(fila).getByText("maria@example.com")).toBeTruthy();
    expect(within(fila).getByText("Cliente editor")).toBeTruthy();
    expect(within(fila).getByText("Activo")).toBeTruthy();
    expect(within(fila).getByText(/Alimentos del Bajío/)).toBeTruthy();
    expect(within(fila).getByText(/16\/12\/2026 15:30/)).toBeTruthy();
    expect(within(fila).getByRole("button", { name: "Editar" })).toBeTruthy();
    expect(within(fila).getByRole("button", { name: "Asignar clientes" })).toBeTruthy();
    expect(within(fila).getByRole("button", { name: "Dar de baja" })).toBeTruthy();

    const filaRol = filaDe("Editor Pendiente");
    expect(within(filaRol).getByText("Sin rol asignado")).toBeTruthy();
    expect(within(filaRol).getByText("Pendiente de rol")).toBeTruthy();
    expect(within(filaRol).getByText(/Era editor/i)).toBeTruthy();

    expect(within(filaDe("Sin Vincular")).getByText("Pendiente de vinculación")).toBeTruthy();

    expect(screen.getByText("Admin General")).toBeTruthy();
  });

  it("conserva completo un cliente asignado cuyo nombre lleva coma", () => {
    montar(operaciones(), {
      usuarios: [
        cuenta({
          clientes: [{ id: 2, nombre: "Transportes del Norte, S.A. de C.V.", activo: true }],
        }),
      ],
    });
    expect(filaDe("María Fernanda Hernández Villalobos")).toBeTruthy();
    expect(screen.getByText(/Transportes del Norte, S\.A\. de C\.V\./)).toBeTruthy();
  });

  it("la sección y la tabla tienen nombres de región distintos y útiles (sin landmark duplicado)", () => {
    montar();
    const nombres = screen
      .getAllByRole("region")
      .map((region) => region.getAttribute("aria-label"));
    expect(nombres).toContain("Usuarios");
    expect(nombres).toContain("Tabla de usuarios");
    expect(new Set(nombres).size).toBe(nombres.length);
  });

  it("apila las filas en móvil: la fila y las celdas son bloque bajo md y tabla desde md", () => {
    montar();
    const fila = filaDe("María Fernanda Hernández Villalobos");
    expect(fila.className).toContain("md:table-row");
    const celda = within(fila).getByText("maria@example.com").closest("td");
    expect(celda?.className).toContain("md:table-cell");
    const encabezado = screen.getByRole("table").querySelector("thead");
    expect(encabezado?.className).toContain("max-md:hidden");
  });
});

describe("R7: alta de usuario", () => {
  it("captura nombre, correo y rol; con rol cliente pide clientes y envía los ids; sin contraseñas", async () => {
    const ops = montar();
    const dialogo = await abrirDialogo(screen.getByRole("button", { name: "Agregar usuario" }));
    expect(within(dialogo).queryByLabelText(/contraseña/i)).toBeNull();

    fireEvent.change(within(dialogo).getByLabelText(/Nombre/), {
      target: { value: "  Nuevo Usuario  " },
    });
    fireEvent.change(within(dialogo).getByLabelText(/Correo/), {
      target: { value: "nuevo@example.com" },
    });
    fireEvent.change(within(dialogo).getByLabelText(/Rol/), {
      target: { value: "cliente_editor" },
    });
    alternarCasilla(dialogo, /Alimentos del Bajío/);
    alternarCasilla(dialogo, /Transportes del Norte/);
    // El cliente inactivo no se puede añadir.
    const inactivo = within(dialogo).getByRole("checkbox", { name: /Cliente Inactivo Viejo/ });
    expect(inactivo.getAttribute("aria-disabled")).toBe("true");

    fireEvent.click(within(dialogo).getByRole("button", { name: "Confirmar" }));

    await waitFor(() =>
      expect(ops.alCrear).toHaveBeenCalledWith({
        nombre: "Nuevo Usuario",
        correo: "nuevo@example.com",
        rol: "cliente_editor",
        cliente_ids: [1, 2],
      }),
    );
    await waitFor(() => expect(screen.queryByRole("dialog")).toBeNull());
  });

  it("con rol monitorista no pide clientes y envía la lista vacía", async () => {
    const ops = montar();
    const dialogo = await abrirDialogo(screen.getByRole("button", { name: "Agregar usuario" }));
    fireEvent.change(within(dialogo).getByLabelText(/Nombre/), {
      target: { value: "Monitorista Nuevo" },
    });
    fireEvent.change(within(dialogo).getByLabelText(/Correo/), {
      target: { value: "moni@example.com" },
    });
    fireEvent.change(within(dialogo).getByLabelText(/Rol/), {
      target: { value: "monitorista" },
    });
    expect(within(dialogo).queryAllByRole("checkbox")).toHaveLength(0);
    expect(within(dialogo).getByText(/alcance es global/i)).toBeTruthy();

    fireEvent.click(within(dialogo).getByRole("button", { name: "Confirmar" }));
    await waitFor(() =>
      expect(ops.alCrear).toHaveBeenCalledWith({
        nombre: "Monitorista Nuevo",
        correo: "moni@example.com",
        rol: "monitorista",
        cliente_ids: [],
      }),
    );
  });

  it("valida nombre, correo, rol y al menos un cliente activo antes de enviar", async () => {
    const ops = montar();
    const dialogo = await abrirDialogo(screen.getByRole("button", { name: "Agregar usuario" }));

    fireEvent.click(within(dialogo).getByRole("button", { name: "Confirmar" }));
    expect(within(dialogo).getByText(/Escribe el nombre/i)).toBeTruthy();
    expect(ops.alCrear).not.toHaveBeenCalled();

    fireEvent.change(within(dialogo).getByLabelText(/Nombre/), {
      target: { value: "Ana Usuario" },
    });
    fireEvent.change(within(dialogo).getByLabelText(/Correo/), {
      target: { value: "correo-sin-arroba" },
    });
    fireEvent.click(within(dialogo).getByRole("button", { name: "Confirmar" }));
    expect(within(dialogo).getByText(/correo válido/i)).toBeTruthy();
    expect(ops.alCrear).not.toHaveBeenCalled();

    fireEvent.change(within(dialogo).getByLabelText(/Correo/), {
      target: { value: "ana@example.com" },
    });
    fireEvent.change(within(dialogo).getByLabelText(/Rol/), {
      target: { value: "cliente_lector" },
    });
    fireEvent.click(within(dialogo).getByRole("button", { name: "Confirmar" }));
    expect(within(dialogo).getByText(/al menos un cliente activo/i)).toBeTruthy();
    expect(ops.alCrear).not.toHaveBeenCalled();
  });

  it("mientras el hook guarda (guardando), Confirmar no reenvía", async () => {
    let resolver!: (valor: boolean) => void;
    const ops = operaciones({
      alCrear: vi.fn(
        () =>
          new Promise<boolean>((resolve) => {
            resolver = resolve;
          }),
      ),
    });
    const vista = (guardando: boolean) => (
      <Usuarios usuarios={[cuenta()]} clientes={CLIENTES} operaciones={ops} guardando={guardando} />
    );
    const { rerender } = render(vista(false));
    const dialogo = await abrirDialogo(screen.getByRole("button", { name: "Agregar usuario" }));
    fireEvent.change(within(dialogo).getByLabelText(/Nombre/), {
      target: { value: "Ana Usuario" },
    });
    fireEvent.change(within(dialogo).getByLabelText(/Correo/), {
      target: { value: "ana@example.com" },
    });
    fireEvent.change(within(dialogo).getByLabelText(/Rol/), {
      target: { value: "monitorista" },
    });
    fireEvent.click(within(dialogo).getByRole("button", { name: "Confirmar" }));
    expect(ops.alCrear).toHaveBeenCalledTimes(1);
    rerender(vista(true));
    fireEvent.click(within(dialogo).getByRole("button", { name: "Confirmar" }));
    expect(ops.alCrear).toHaveBeenCalledTimes(1);
    resolver(true);
    await waitFor(() => expect(screen.queryByRole("dialog")).toBeNull());
  });
});

describe("R9: edición de usuario", () => {
  it("edita nombre y rol sin campo de correo y sin opción de administrador", async () => {
    const ops = montar();
    const dialogo = await abrirDialogo(
      within(filaDe("María Fernanda Hernández Villalobos")).getByRole("button", {
        name: "Editar",
      }),
    );
    expect(within(dialogo).queryByLabelText(/Correo/)).toBeNull();
    expect(within(dialogo).queryByLabelText(/contraseña/i)).toBeNull();
    const rol = within(dialogo).getByLabelText(/Rol/);
    expect(within(rol as HTMLElement).queryByText("Administrador")).toBeNull();

    fireEvent.change(within(dialogo).getByLabelText(/Nombre/), {
      target: { value: "María Fernanda Hernández" },
    });
    fireEvent.change(rol, { target: { value: "cliente_lector" } });
    fireEvent.click(within(dialogo).getByRole("button", { name: "Confirmar" }));

    await waitFor(() =>
      expect(ops.alEditar).toHaveBeenCalledWith(expect.objectContaining({ id: 11 }), {
        nombre: "María Fernanda Hernández",
        rol: "cliente_lector",
      }),
    );
  });

  it("en cuentas admin y en la propia solo edita el nombre y el resto lo hace el operador", async () => {
    const ops = montar(operaciones(), {
      usuarios: [
        cuenta({ id: 12, nombre: "Admin General", correo: "admin@example.com", rol: "admin" }),
        cuenta({ id: 15, nombre: "Yo Mismo", correo: "yo@example.com", rol: "monitorista" }),
      ],
      actor: { correo: "yo@example.com" },
    });

    for (const nombre of ["Admin General", "Yo Mismo"]) {
      const fila = filaDe(nombre);
      expect(within(fila).queryByRole("button", { name: "Asignar clientes" })).toBeNull();
      expect(within(fila).queryByRole("button", { name: /baja|Reactivar/ })).toBeNull();
      expect(within(fila).getByText(/operador/i)).toBeTruthy();

      const dialogo = await abrirDialogo(within(fila).getByRole("button", { name: "Editar" }));
      expect(within(dialogo).queryByLabelText(/Rol/)).toBeNull();
      expect(within(dialogo).getByText(/operador/i)).toBeTruthy();
      fireEvent.change(within(dialogo).getByLabelText(/Nombre/), {
        target: { value: `${nombre} Editado` },
      });
      fireEvent.click(within(dialogo).getByRole("button", { name: "Confirmar" }));
      await waitFor(() => expect(screen.queryByRole("dialog")).toBeNull());
    }

    expect(ops.alEditar).toHaveBeenCalledTimes(2);
    const primera = (ops.alEditar as ReturnType<typeof vi.fn>).mock.calls[0] as [
      CuentaAdmin,
      Record<string, unknown>,
    ];
    expect(primera[1]).toEqual({ nombre: "Admin General Editado" });
    expect(primera[1]).not.toHaveProperty("rol");
  });

  it("en una cuenta inactiva solo edita el nombre: el rol exige cuenta activa", async () => {
    const ops = montar(operaciones(), {
      usuarios: [cuenta({ activo: false, nombre: "Inactivo Uno" })],
    });
    const dialogo = await abrirDialogo(
      within(filaDe("Inactivo Uno")).getByRole("button", { name: "Editar" }),
    );
    expect(within(dialogo).queryByLabelText(/Rol/)).toBeNull();
    expect(within(dialogo).getByText(/inactiva/i)).toBeTruthy();
    fireEvent.change(within(dialogo).getByLabelText(/Nombre/), {
      target: { value: "Inactivo Renombrado" },
    });
    fireEvent.click(within(dialogo).getByRole("button", { name: "Confirmar" }));
    await waitFor(() =>
      expect(ops.alEditar).toHaveBeenCalledWith(expect.objectContaining({ id: 11 }), {
        nombre: "Inactivo Renombrado",
      }),
    );
  });

  it("al cambiar solo el rol envía solo el rol; sin cambios cierra sin llamar a la API", async () => {
    const ops = montar();
    const dialogo = await abrirDialogo(
      within(filaDe("María Fernanda Hernández Villalobos")).getByRole("button", {
        name: "Editar",
      }),
    );
    fireEvent.change(within(dialogo).getByLabelText(/Rol/), {
      target: { value: "cliente_lector" },
    });
    fireEvent.click(within(dialogo).getByRole("button", { name: "Confirmar" }));
    await waitFor(() =>
      expect(ops.alEditar).toHaveBeenCalledWith(expect.objectContaining({ id: 11 }), {
        rol: "cliente_lector",
      }),
    );
    const segunda = (ops.alEditar as ReturnType<typeof vi.fn>).mock.calls[0] as [
      CuentaAdmin,
      Record<string, unknown>,
    ];
    expect(segunda[1]).not.toHaveProperty("nombre");

    const dialogo2 = await abrirDialogo(
      within(filaDe("María Fernanda Hernández Villalobos")).getByRole("button", {
        name: "Editar",
      }),
    );
    fireEvent.click(within(dialogo2).getByRole("button", { name: "Confirmar" }));
    await waitFor(() => expect(screen.queryByRole("dialog")).toBeNull());
    expect(ops.alEditar).toHaveBeenCalledTimes(1);
  });
});

describe("R11: asignación de clientes", () => {
  it("exige al menos un cliente activo y confirma antes de retirar asignaciones", async () => {
    const ops = montar();
    const dialogo = await abrirDialogo(
      within(filaDe("María Fernanda Hernández Villalobos")).getByRole("button", {
        name: "Asignar clientes",
      }),
    );
    expect(within(dialogo).getByText(/María Fernanda Hernández Villalobos/)).toBeTruthy();

    // Quitar el único cliente activo de una cuenta activa no se guarda.
    alternarCasilla(dialogo, /Alimentos del Bajío/);
    fireEvent.click(within(dialogo).getByRole("button", { name: "Confirmar" }));
    expect(within(dialogo).getByText(/al menos un cliente activo/i)).toBeTruthy();
    expect(ops.alReemplazarClientes).not.toHaveBeenCalled();

    // Cambiarlo por otro: primero pide confirmación nombrando a la persona.
    alternarCasilla(dialogo, /Transportes del Norte/);
    fireEvent.click(within(dialogo).getByRole("button", { name: "Confirmar" }));
    expect(
      within(dialogo).getAllByText(/María Fernanda Hernández Villalobos/).length,
    ).toBeGreaterThan(0);
    expect(within(dialogo).getByText(/Alimentos del Bajío/)).toBeTruthy();
    expect(ops.alReemplazarClientes).not.toHaveBeenCalled();

    // Cancelar la confirmación vuelve al formulario conservando la captura.
    fireEvent.click(within(dialogo).getByRole("button", { name: "Cancelar" }));
    expect(within(dialogo).getByRole("checkbox", { name: /Transportes del Norte/ })).toBeTruthy();

    fireEvent.click(within(dialogo).getByRole("button", { name: "Confirmar" }));
    fireEvent.click(within(dialogo).getByRole("button", { name: "Confirmar" }));
    await waitFor(() =>
      expect(ops.alReemplazarClientes).toHaveBeenCalledWith(
        expect.objectContaining({ id: 11 }),
        [2],
      ),
    );
    await waitFor(() => expect(screen.queryByRole("dialog")).toBeNull());
  });

  it("un monitorista sí puede preparar clientes para un futuro rol de cliente, con conjunto vacío", async () => {
    const ops = montar(operaciones(), {
      usuarios: [cuenta({ rol: "monitorista", nombre: "Monitorista Uno", clientes: [] })],
    });
    const fila = filaDe("Monitorista Uno");
    expect(within(fila).getByText(/Alcance global/i)).toBeTruthy();
    const dialogo = await abrirDialogo(
      within(fila).getByRole("button", { name: "Asignar clientes" }),
    );
    expect(
      within(dialogo).getByText(
        "Su alcance es global mientras sea monitorista. Estos clientes se usarán si cambia a un rol de cliente.",
      ),
    ).toBeTruthy();
    fireEvent.click(within(dialogo).getByRole("button", { name: "Confirmar" }));
    await waitFor(() =>
      expect(ops.alReemplazarClientes).toHaveBeenCalledWith(
        expect.objectContaining({ id: 11 }),
        [],
      ),
    );
    await waitFor(() => expect(screen.queryByRole("dialog")).toBeNull());
  });

  it("si otra persona añade un cliente mientras asignas, al guardar pide confirmación y lo nombra", async () => {
    const ops = operaciones();
    const lista = (conSegundo: boolean) => (
      <Usuarios
        usuarios={[
          cuenta({
            version: conSegundo ? "v12" : "v11",
            clientes: conSegundo
              ? [
                  { id: 1, nombre: "Alimentos del Bajío", activo: true },
                  { id: 2, nombre: "Transportes del Norte, S.A. de C.V.", activo: true },
                ]
              : [{ id: 1, nombre: "Alimentos del Bajío", activo: true }],
          }),
        ]}
        clientes={CLIENTES}
        operaciones={ops}
      />
    );
    const { rerender } = render(lista(false));
    const dialogo = await abrirDialogo(
      within(filaDe("María Fernanda Hernández Villalobos")).getByRole("button", {
        name: "Asignar clientes",
      }),
    );
    // Otra persona asignó además «Transportes del Norte» (la ficha se recargó).
    rerender(lista(true));
    fireEvent.click(within(dialogo).getByRole("button", { name: "Confirmar" }));
    expect(within(dialogo).getByText(/Transportes del Norte/)).toBeTruthy();
    expect(ops.alReemplazarClientes).not.toHaveBeenCalled();
  });
});

describe("R12: baja y reactivación", () => {
  it("la baja confirma nombrando a la persona y el efecto en el acceso; cancelar no guarda", async () => {
    const ops = montar();
    const fila = filaDe("María Fernanda Hernández Villalobos");
    const dialogo = await abrirDialogo(within(fila).getByRole("button", { name: "Dar de baja" }));
    expect(within(dialogo).getByText(/María Fernanda Hernández Villalobos/)).toBeTruthy();
    expect(within(dialogo).getByText(/maria@example\.com/)).toBeTruthy();
    expect(within(dialogo).getByText(/perderá el acceso/i)).toBeTruthy();
    expect(within(dialogo).getByText(/conserva/i)).toBeTruthy();

    fireEvent.click(within(dialogo).getByRole("button", { name: "Cancelar" }));
    await waitFor(() => expect(screen.queryByRole("dialog")).toBeNull());
    expect(ops.alCambiarActivo).not.toHaveBeenCalled();

    const dialogo2 = await abrirDialogo(
      within(filaDe("María Fernanda Hernández Villalobos")).getByRole("button", {
        name: "Dar de baja",
      }),
    );
    fireEvent.click(within(dialogo2).getByRole("button", { name: "Confirmar" }));
    await waitFor(() =>
      expect(ops.alCambiarActivo).toHaveBeenCalledWith(expect.objectContaining({ id: 11 }), false),
    );
  });

  it("reactivar a un inactivo confirma el efecto y llama con activo en true", async () => {
    const ops = montar(operaciones(), {
      usuarios: [cuenta({ activo: false, nombre: "Inactivo Uno" })],
    });
    const dialogo = await abrirDialogo(
      within(filaDe("Inactivo Uno")).getByRole("button", { name: "Reactivar" }),
    );
    expect(within(dialogo).getByText(/Inactivo Uno/)).toBeTruthy();
    fireEvent.click(within(dialogo).getByRole("button", { name: "Confirmar" }));
    await waitFor(() =>
      expect(ops.alCambiarActivo).toHaveBeenCalledWith(expect.objectContaining({ id: 11 }), true),
    );
  });
});

describe("R20-R23: carga, vacío, error, solo lectura y conflicto", () => {
  it("cargando muestra «Cargando administración…» con la región ocupada y sin vacío anticipado", () => {
    montar(operaciones(), { usuarios: [], cargando: true });
    const region = document.querySelector('[aria-busy="true"]');
    expect(region?.textContent).toContain("Cargando administración…");
    expect(screen.queryByText(/Aún no hay usuarios/)).toBeNull();
  });

  it("vacío muestra «Aún no hay usuarios» con agregar; el error ofrece Reintentar", async () => {
    const alReintentar = vi.fn();
    const { rerender } = render(
      <Usuarios
        usuarios={[]}
        clientes={CLIENTES}
        operaciones={operaciones()}
        alReintentar={alReintentar}
      />,
    );
    expect(screen.getByText(/Aún no hay usuarios/)).toBeTruthy();
    expect(screen.getByRole("button", { name: "Agregar usuario" })).toBeTruthy();

    rerender(
      <Usuarios
        usuarios={[]}
        clientes={CLIENTES}
        operaciones={operaciones()}
        errorDeConsulta="No se pudo cargar la lista de usuarios."
        alReintentar={alReintentar}
      />,
    );
    expect(screen.getByText(/No se pudo cargar la lista de usuarios/)).toBeTruthy();
    fireEvent.click(screen.getByRole("button", { name: "Reintentar" }));
    expect(alReintentar).toHaveBeenCalledTimes(1);
  });

  it("en solo lectura omite las acciones de escritura (el aviso lo pone el layout)", () => {
    montar(operaciones(), { soloLectura: true });
    expect(screen.queryByRole("button", { name: "Agregar usuario" })).toBeNull();
    const fila = filaDe("María Fernanda Hernández Villalobos");
    expect(within(fila).queryByRole("button", { name: "Editar" })).toBeNull();
    expect(within(fila).queryByRole("button", { name: "Dar de baja" })).toBeNull();
  });

  it("un guardado rechazado conserva el diálogo y la captura, con el aviso junto al formulario", async () => {
    let resolver!: (confirmada: boolean) => void;
    const promesa = new Promise<boolean>((resolve) => {
      resolver = resolve;
    });
    const ops = montar(operaciones({ alCrear: vi.fn(() => promesa) }), {
      aviso: <p role="alert">Esta ficha cambió. Vuelve a cargarla antes de guardar.</p>,
    });
    const dialogo = await abrirDialogo(screen.getByRole("button", { name: "Agregar usuario" }));
    fireEvent.change(within(dialogo).getByLabelText(/Nombre/), {
      target: { value: "Ana Usuario" },
    });
    fireEvent.change(within(dialogo).getByLabelText(/Correo/), {
      target: { value: "ana@example.com" },
    });
    fireEvent.change(within(dialogo).getByLabelText(/Rol/), {
      target: { value: "monitorista" },
    });
    fireEvent.click(within(dialogo).getByRole("button", { name: "Confirmar" }));
    await waitFor(() => expect(ops.alCrear).toHaveBeenCalledTimes(1));
    // Se espera a que la petición termine de verdad antes de comprobar: si
    // el alta cerrara el diálogo al fallar, el cierre ya habría ocurrido.
    resolver(false);
    await act(async () => {
      await promesa;
    });
    expect(screen.getByRole("dialog")).toBeTruthy();
    expect(within(dialogo).getByLabelText(/Nombre/)).toBeTruthy();
    expect((within(dialogo).getByLabelText(/Nombre/) as HTMLInputElement).value).toBe(
      "Ana Usuario",
    );
    expect(within(dialogo).getByRole("alert").textContent).toContain("Esta ficha cambió");
  });

  it("R24: el error de «Clientes asignados» se anuncia en el grupo (alta)", async () => {
    montar(operaciones());
    const dialogo = await abrirDialogo(screen.getByRole("button", { name: "Agregar usuario" }));
    fireEvent.change(within(dialogo).getByLabelText(/Rol/), {
      target: { value: "cliente_editor" },
    });
    fireEvent.click(within(dialogo).getByRole("button", { name: "Confirmar" }));
    const grupo = within(dialogo).getByRole("group", { name: "Clientes asignados" });
    const descrito = grupo.getAttribute("aria-describedby");
    expect(descrito).toBeTruthy();
    const error = document.getElementById(descrito ?? "");
    expect(error?.textContent).toContain("Selecciona al menos un cliente activo");
    expect(error?.querySelector("svg")).toBeTruthy();
  });

  it("R24: el error de «Clientes asignados» se anuncia en el grupo (asignar clientes)", async () => {
    montar(operaciones());
    const dialogo = await abrirDialogo(
      within(filaDe("María Fernanda Hernández Villalobos")).getByRole("button", {
        name: "Asignar clientes",
      }),
    );
    alternarCasilla(dialogo, /Alimentos del Bajío/);
    fireEvent.click(within(dialogo).getByRole("button", { name: "Confirmar" }));
    const grupo = within(dialogo).getByRole("group", { name: "Clientes asignados" });
    const descrito = grupo.getAttribute("aria-describedby");
    expect(descrito).toBeTruthy();
    const error = document.getElementById(descrito ?? "");
    expect(error?.textContent).toContain(
      "Una cuenta activa de cliente necesita al menos un cliente activo",
    );
    expect(error?.querySelector("svg")).toBeTruthy();
  });

  it("con datos ya cargados, un error al recargar conserva tabla y diálogo y muestra el error aparte", async () => {
    const ops = operaciones();
    const vista = (error: boolean) => (
      <Usuarios
        usuarios={[cuenta()]}
        clientes={CLIENTES}
        operaciones={ops}
        {...(error
          ? { errorDeConsulta: "No se pudo cargar el catálogo de usuarios.", alReintentar: vi.fn() }
          : {})}
      />
    );
    const { rerender } = render(vista(false));
    const dialogo = await abrirDialogo(
      within(filaDe("María Fernanda Hernández Villalobos")).getByRole("button", {
        name: "Editar",
      }),
    );
    fireEvent.change(within(dialogo).getByLabelText(/Nombre/), {
      target: { value: "Captura Conservada" },
    });
    rerender(vista(true));
    expect(screen.getByText(/No se pudo cargar el catálogo de usuarios/)).toBeTruthy();
    expect(filaDe("María Fernanda Hernández Villalobos")).toBeTruthy();
    const dialogoActual = screen.getByRole("dialog");
    expect((within(dialogoActual).getByLabelText(/Nombre/) as HTMLInputElement).value).toBe(
      "Captura Conservada",
    );
  });
});

describe("R20, R22: catálogo de clientes caído", () => {
  it("mientras carga el catálogo de clientes, el alta dice que carga y no que no hay clientes", async () => {
    montar(operaciones(), { clientes: [], clientesCargando: true });
    const dialogo = await abrirDialogo(screen.getByRole("button", { name: "Agregar usuario" }));
    fireEvent.change(within(dialogo).getByLabelText(/Rol/), {
      target: { value: "cliente_editor" },
    });
    expect(within(dialogo).getByText(/Cargando clientes/)).toBeTruthy();
    expect(within(dialogo).queryByText(/Aún no hay clientes para asignar/)).toBeNull();
  });

  it("si el catálogo de clientes falla, el alta y las asignaciones muestran el error con Reintentar", async () => {
    const alReintentarClientes = vi.fn();
    montar(operaciones(), {
      clientes: [],
      errorCatalogoClientes: "No se pudo cargar el catálogo de clientes.",
      alReintentarClientes,
    });
    const dialogo = await abrirDialogo(screen.getByRole("button", { name: "Agregar usuario" }));
    fireEvent.change(within(dialogo).getByLabelText(/Rol/), {
      target: { value: "cliente_editor" },
    });
    expect(within(dialogo).getByText(/No se pudo cargar el catálogo de clientes/)).toBeTruthy();
    expect(within(dialogo).queryByText(/Aún no hay clientes para asignar/)).toBeNull();
    fireEvent.click(within(dialogo).getByRole("button", { name: "Reintentar" }));
    expect(alReintentarClientes).toHaveBeenCalledTimes(1);
    fireEvent.click(within(dialogo).getByRole("button", { name: "Cancelar" }));
    await waitFor(() => expect(screen.queryByRole("dialog")).toBeNull());

    const dialogo2 = await abrirDialogo(
      within(filaDe("María Fernanda Hernández Villalobos")).getByRole("button", {
        name: "Asignar clientes",
      }),
    );
    expect(within(dialogo2).getByText(/No se pudo cargar el catálogo de clientes/)).toBeTruthy();
    fireEvent.click(within(dialogo2).getByRole("button", { name: "Reintentar" }));
    expect(alReintentarClientes).toHaveBeenCalledTimes(2);
  });
});

describe("R22: diálogo con salida cuando la red falla (hook real)", () => {
  it("con la API rechazando, se puede cancelar el alta y no hay envío doble", async () => {
    const datosDe = (ruta: string) => {
      if (ruta === "/api/v2/fase") {
        return {
          escritura_nativa: true,
          solo_lectura: false,
          ultimo_refresco: null,
          atrasado: false,
        };
      }
      if (ruta === "/api/v2/admin/clientes") {
        return {
          clientes: CLIENTES.map((c) => ({
            ...c,
            slug: c.nombre.toLowerCase(),
            created_at: "2026-12-16T15:30:00-06:00",
            unidades_activas: 0,
            usuarios_asignados: 0,
            version: "v1",
          })),
          escritura_nativa: true,
        };
      }
      return { usuarios: [cuenta()], escritura_nativa: true };
    };
    // La ruta lee los catálogos con la forma invocable y la fase con GET;
    // solo las mutaciones (POST/PATCH/PUT) se quedan sin red.
    const pedir = vi.fn(async (ruta: string, init?: RequestInit) => {
      if (init?.method && init.method !== "GET") throw new Error("Sin red");
      return datosDe(ruta);
    });
    const obtener = vi.fn(async (ruta: string) => ({ data: datosDe(ruta) }));
    const api = Object.assign(pedir, { GET: obtener }) as unknown as ClienteApi;
    const clienteConsultas = new QueryClient({
      defaultOptions: { queries: { retry: false } },
    });
    render(
      <QueryClientProvider client={clienteConsultas}>
        <VistaUsuariosAdmin api={api} correoActor="admin@example.com" />
      </QueryClientProvider>,
    );
    const fila = await screen.findByText("María Fernanda Hernández Villalobos");
    expect(fila).toBeTruthy();
    const dialogo = await abrirDialogo(screen.getByRole("button", { name: "Agregar usuario" }));
    fireEvent.change(within(dialogo).getByLabelText(/Nombre/), {
      target: { value: "Ana Usuario" },
    });
    fireEvent.change(within(dialogo).getByLabelText(/Correo/), {
      target: { value: "ana@example.com" },
    });
    fireEvent.change(within(dialogo).getByLabelText(/Rol/), {
      target: { value: "monitorista" },
    });
    const confirmar = within(dialogo).getByRole("button", { name: "Confirmar" });
    fireEvent.click(confirmar);
    fireEvent.click(confirmar);
    // El hook deja la operación pendiente de reintento con el aviso en el diálogo.
    await screen.findByRole("button", { name: "Reintentar" });
    const envios = pedir.mock.calls.filter(([, init]) => init?.method === "POST");
    expect(envios).toHaveLength(1);
    const cancelar = within(dialogo).getByRole("button", { name: "Cancelar" });
    expect((cancelar as HTMLButtonElement).disabled).toBe(false);
    fireEvent.click(cancelar);
    await waitFor(() => expect(screen.queryByRole("dialog")).toBeNull());
  });
});
