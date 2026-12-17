// @vitest-environment happy-dom
// R42, R50 y R51: la ruta /planificar por rol, con la fase compartida.
import { screen, within } from "@testing-library/react";
import { describe, expect, it, vi } from "vitest";

import {
  YO,
  montar,
  respuestas,
  rutasPedidas,
  usarEntornoDePrueba,
  yo,
} from "../../../lib/auth/prueba/entorno";

vi.mock(
  "@clerk/react",
  async () => (await import("../../../lib/auth/prueba/clerk-falso")).moduloFalso,
);

usarEntornoDePrueba();

const FASE = "/api/v2/fase";
const faseEscritura = {
  estado: 200,
  cuerpo: {
    escritura_nativa: true,
    solo_lectura: false,
    ultimo_refresco: "2026-12-16T10:00:00-06:00",
    atrasado: false,
  },
};

describe("R50: /planificar por rol", () => {
  it("R50: cliente_lector ve «Sin permiso» y no consulta unidades, operadores ni viajes", async () => {
    respuestas.set(YO, yo("cliente_lector"));
    respuestas.set(FASE, faseEscritura);
    montar("/planificar");
    expect(
      await screen.findByText(
        "Tu usuario solo puede consultar viajes. Pide a un usuario editor de tu empresa que programe el viaje.",
      ),
    ).toBeTruthy();
    expect(screen.getByText("Sin permiso")).toBeTruthy();
    expect(screen.getByRole("link", { name: "Ir a Mis viajes" }).getAttribute("href")).toBe(
      "/mis-viajes",
    );
    const consultadas = rutasPedidas().join(" ");
    expect(consultadas).not.toMatch(/unidades|operadores|empalmes|rutas-frecuentes/);
    expect(consultadas).not.toMatch(/\/viajes(\?|$)/);
    // R50/R65/R67: el lector sí ve Unidades y Contactos (consulta); nunca Planificar.
    const nav = within(screen.getByRole("navigation", { name: "Navegación principal" }));
    expect(nav.getByRole("link", { name: "Unidades" }).getAttribute("href")).toBe("/unidades");
    expect(nav.getByRole("link", { name: "Contactos" }).getAttribute("href")).toBe("/contactos");
    expect(nav.queryByRole("link", { name: "Planificar viaje" })).toBeNull();
    expect(screen.queryByRole("link", { name: "Planificar viaje" })).toBeNull();
  });

  it("R51/R42: cliente_editor ve el encabezado y el formulario con la escritura encendida", async () => {
    respuestas.set(YO, yo("cliente_editor"));
    respuestas.set(FASE, faseEscritura);
    respuestas.set("/api/v2/unidades?cliente=1", {
      estado: 200,
      cuerpo: { unidades: [{ id: 11, economico: "101", placas: "ABC-1", operador_id: 5 }] },
    });
    respuestas.set("/api/v2/operadores?cliente=1", {
      estado: 200,
      cuerpo: { operadores: [{ id: 5, nombre: "Juan Pérez" }], total: 1 },
    });
    montar("/planificar");
    expect(await screen.findByRole("heading", { name: "Planificar viaje" })).toBeTruthy();
    expect(await screen.findByRole("option", { name: "101 · ABC-1" })).toBeTruthy();
    expect(screen.getByRole("link", { name: "Volver a Mis viajes" }).getAttribute("href")).toBe(
      "/mis-viajes",
    );
    expect(screen.queryByText("Sin permiso")).toBeNull();
    expect(screen.queryByText(/Guardar borrador|Vista cliente/)).toBeNull();
    // R50: el editor ve «Planificar viaje» en la navegación y en ningún lado el lector.
    const nav = within(screen.getByRole("navigation", { name: "Navegación principal" }));
    expect(nav.getByRole("link", { name: "Planificar viaje" }).getAttribute("href")).toBe(
      "/planificar",
    );
    expect(nav.getByRole("link", { name: "Unidades" })).toBeTruthy();
    expect(nav.getByRole("link", { name: "Contactos" })).toBeTruthy();
  });

  it("R58: si el viaje pedido ya no existe, lo dice y no ofrece reintentar", async () => {
    respuestas.set(YO, yo("cliente_editor"));
    respuestas.set(FASE, faseEscritura);
    respuestas.set("/api/v2/viajes/201", {
      estado: 404,
      cuerpo: { error: { code: "no_encontrado", message: "No encontramos ese viaje." } },
    });
    montar("/planificar?viaje=201&modo=corregir");
    expect(await screen.findByText("No encontramos ese viaje.")).toBeTruthy();
    expect(screen.queryByRole("button", { name: "Reintentar" })).toBeNull();
    expect(screen.queryByText(/Revisa tu conexión/)).toBeNull();
    expect(screen.getByRole("link", { name: "Ir a Mis viajes" })).toBeTruthy();
  });
});
