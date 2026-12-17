// @vitest-environment happy-dom
// R21, R32. El número de la navegación es el de todas las activas de viaje.
import { act, screen, waitFor } from "@testing-library/react";
import { describe, expect, it, vi } from "vitest";
import { YO, montar, respuestas, rutasPedidas, usarEntornoDePrueba, yo } from "./prueba/entorno";

vi.mock("@clerk/react", async () => (await import("./prueba/clerk-falso")).moduloFalso);
usarEntornoDePrueba();

const contador = "/api/v2/incidencias?origen=viaje&limite=1";
const peticiones = () => rutasPedidas().filter((ruta) => ruta.startsWith("/api/v2/incidencias"));
function activas(cantidad: number) {
  respuestas.set(contador, {
    estado: 200,
    cuerpo: { incidencias: [], activas: cantidad, total: cantidad, pagina: 1, limite: 1 },
  });
}

describe("R21 R32: navegación de incidencias", () => {
  it.each(["monitorista", "admin"] as const)(
    "R32: %s ve 99+ y el nombre accesible conserva el total",
    async (rol) => {
      respuestas.set(YO, yo(rol));
      activas(114);
      const { queryClient } = montar("/inicio");
      const enlace = await screen.findByRole("link", { name: "Incidencias, 114 activas" });
      expect(enlace.getAttribute("href")).toBe("/incidencias");
      expect(enlace.textContent).toBe("99+");
      expect(enlace.querySelector('[data-slot="badge"]')?.getAttribute("aria-hidden")).toBe("true");
      expect(peticiones()).toEqual([contador]);
      activas(1);
      await act(async () => {
        await queryClient.invalidateQueries({ queryKey: ["incidencias"] });
      });
      expect((await screen.findByRole("link", { name: "Incidencias, 1 activa" })).textContent).toBe(
        "1",
      );
      activas(0);
      await act(async () => {
        await queryClient.invalidateQueries({ queryKey: ["incidencias"] });
      });
      // Con cero no hay insignia visible (4e/6), aunque el nombre conserva el total.
      expect(
        (await screen.findByRole("link", { name: "Incidencias, 0 activas" })).textContent,
      ).toBe("");
    },
  );

  it.each(["cliente_editor", "cliente_lector"] as const)(
    "R2: %s no pide ni recibe el contador",
    async (rol) => {
      respuestas.set(YO, yo(rol));
      activas(9);
      montar("/mis-viajes");
      await screen.findByRole("heading", { name: "Mis viajes" });
      expect(screen.queryByRole("link", { name: /Incidencias/ })).toBeNull();
      expect(peticiones()).toEqual([]);
    },
  );

  it("R32: si falla el conteo conserva la navegación sin inventar un cero", async () => {
    respuestas.set(YO, yo("monitorista"));
    respuestas.set(contador, "red");
    montar("/inicio");
    await waitFor(() => expect(peticiones()).toEqual([contador]));
    const enlace = await screen.findByRole("link", { name: "Incidencias" });
    expect(enlace.querySelector('[data-slot="badge"]')).toBeNull();
  });
});
