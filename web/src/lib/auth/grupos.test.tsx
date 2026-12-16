// @vitest-environment happy-dom
// migracion-auth-roles, R29: una ruta del otro grupo muestra un aviso en vez
// de su contenido, sin pedir sus datos.
import { fireEvent, screen } from "@testing-library/react";
import { describe, expect, it, vi } from "vitest";

import { YO, montar, respuestas, rutasPedidas, usarEntornoDePrueba, yo } from "./prueba/entorno";

vi.mock("@clerk/react", async () => (await import("./prueba/clerk-falso")).moduloFalso);

usarEntornoDePrueba();

describe("R29: ruta del otro grupo", () => {
  it.each(["cliente_editor", "cliente_lector"] as const)(
    "R1, R29: %s en una ruta de monitoreo ve el aviso y no pide sus datos",
    async (rol) => {
      respuestas.set(YO, yo(rol));
      montar("/inicio");
      expect(
        await screen.findByText("Esta sección es solo para el centro de monitoreo."),
      ).toBeTruthy();
      const enlace = screen.getByRole("link", { name: "Ir a Mis viajes" });
      expect(enlace.getAttribute("href")).toBe("/mis-viajes");
      expect(screen.queryByRole("link", { name: "Inicio" })).toBeNull();
      expect(screen.getByText("Sin permiso")).toBeTruthy();
      expect(rutasPedidas()).toEqual([YO]);
      fireEvent.click(enlace);
      expect(await screen.findByRole("heading", { name: "Mis viajes" })).toBeTruthy();
    },
  );

  it("R29: monitoreo en una ruta de cliente ve el aviso con «Ir a Inicio»", async () => {
    respuestas.set(YO, yo("monitorista"));
    montar("/mis-viajes");
    expect(await screen.findByText("Esta sección es solo para clientes.")).toBeTruthy();
    const enlace = screen.getByRole("link", { name: "Ir a Inicio" });
    expect(enlace.getAttribute("href")).toBe("/inicio");
    expect(screen.queryByRole("heading", { name: "Mis viajes" })).toBeNull();
    expect(rutasPedidas()).toEqual([YO]);
  });
});
