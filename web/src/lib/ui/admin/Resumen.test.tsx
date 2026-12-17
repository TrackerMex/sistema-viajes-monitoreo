// @vitest-environment happy-dom
// migracion-administracion, R4, R21 y R24: resumen con totales, recientes
// con estado y fecha, y listas vacías sin perder los conteos.
import { cleanup, screen } from "@testing-library/react";
import { afterEach, describe, expect, it } from "vitest";

import type { ResumenAdmin } from "../../api/administracion";
import { montarConRouter } from "../prueba/router";
import { Resumen } from "./Resumen";

const LARGO = "Transportes y Logística del Bajío Norte, Sociedad Anónima de Capital Variable";

function resumen(parcial: Partial<ResumenAdmin> = {}): ResumenAdmin {
  return {
    clientes_activos: 8,
    usuarios_activos: 21,
    unidades_activas: 64,
    despachos_hoy: 13,
    escritura_nativa: true,
    clientes_recientes: [
      { id: 9, nombre: LARGO, activo: true, created_at: "2026-12-15T08:00:00-06:00" },
      { id: 8, nombre: "Logística Bajío", activo: false, created_at: "2026-12-14T08:00:00-06:00" },
    ],
    usuarios_recientes: [
      {
        id: 4,
        nombre: "María Solís",
        correo: "maria.solís@transportes-del-norte.example.com",
        rol: "cliente_editor",
        activo: true,
        created_at: "2026-12-15T09:00:00-06:00",
      },
      {
        id: 3,
        nombre: "Ana Pérez",
        correo: "ana@example.com",
        rol: null,
        activo: false,
        created_at: "2026-12-13T09:00:00-06:00",
      },
    ],
    ...parcial,
  };
}

afterEach(cleanup);

describe("R4 R24: Resumen de administración", () => {
  it("muestra los cuatro totales y los recientes con estado, correo, rol y fecha", async () => {
    await montarConRouter(() => <Resumen datos={resumen()} />);
    expect(await screen.findByText("Clientes activos")).toBeTruthy();
    expect(screen.getByText("8")).toBeTruthy();
    expect(screen.getByText("Usuarios activos")).toBeTruthy();
    expect(screen.getByText("21")).toBeTruthy();
    expect(screen.getByText("Unidades activas")).toBeTruthy();
    expect(screen.getByText("64")).toBeTruthy();
    expect(screen.getByText("Despachos hoy")).toBeTruthy();
    expect(screen.getByText("13")).toBeTruthy();

    expect(screen.getByText(LARGO)).toBeTruthy();
    expect(screen.getByText("Logística Bajío")).toBeTruthy();
    expect(screen.getAllByText("Activo").length).toBeGreaterThan(0);
    expect(screen.getAllByText("Inactivo").length).toBeGreaterThan(0);
    expect(screen.getByText(/maria\.solís@/)).toBeTruthy();
    expect(screen.getByText("Cliente editor")).toBeTruthy();
    expect(screen.queryByText("Editor de cliente")).toBeNull();
    expect(screen.getByText("Sin rol asignado")).toBeTruthy();
    expect(screen.getAllByText(/15\/12\/2026/).length).toBeGreaterThan(0);
  });

  it("R21: sin registros conserva los conteos y presenta vacías las listas de recientes", async () => {
    await montarConRouter(() => (
      <Resumen
        datos={resumen({
          clientes_activos: 0,
          usuarios_activos: 0,
          unidades_activas: 0,
          despachos_hoy: 0,
          clientes_recientes: [],
          usuarios_recientes: [],
        })}
      />
    ));
    expect(await screen.findByText("Aún no hay clientes recientes.")).toBeTruthy();
    expect(screen.getByText("Aún no hay usuarios recientes.")).toBeTruthy();
    expect(screen.getAllByText("0").length).toBeGreaterThanOrEqual(4);
  });
});
