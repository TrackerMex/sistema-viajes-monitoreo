// @vitest-environment happy-dom
// migracion-auth-roles, R34: el nombre, «Mi cuenta» y «Cerrar sesión» en los
// layouts; tras cerrar, volver atrás no muestra datos del usuario anterior.
import { act, fireEvent, screen, waitFor } from "@testing-library/react";
import { describe, expect, it, vi } from "vitest";

import { falso } from "./prueba/clerk-falso";
import { YO, montar, respuestas, usarEntornoDePrueba, yo } from "./prueba/entorno";

vi.mock("@clerk/react", async () => (await import("./prueba/clerk-falso")).moduloFalso);

usarEntornoDePrueba();

describe("R34: cerrar sesión y «Mi cuenta»", () => {
  for (const [rol, ruta, titulo] of [
    ["admin", "/inicio", "Inicio"],
    ["cliente_lector", "/mis-viajes", "Mis viajes"],
  ] as const) {
    it(`R34: el layout de ${rol} muestra el nombre, «Mi cuenta» y «Cerrar sesión»`, async () => {
      respuestas.set(YO, yo(rol, "Ana Pérez"));
      const { router, queryClient } = montar(ruta);
      await screen.findByRole("heading", { name: titulo });
      expect(screen.getByText("Ana Pérez")).toBeTruthy();

      fireEvent.click(screen.getByRole("button", { name: "Mi cuenta" }));
      expect(falso.openUserProfile).toHaveBeenCalledTimes(1);

      fireEvent.click(screen.getByRole("button", { name: "Cerrar sesión" }));
      await waitFor(() => expect(router.state.location.pathname).toBe("/entrar"));
      // La ruta cambia antes de que se pinte /entrar: se espera a que se vea.
      await screen.findByText("Formulario de Clerk");
      expect(falso.signOut).toHaveBeenCalledTimes(1);
      expect(queryClient.getQueryCache().getAll()).toHaveLength(0);
      expect(screen.queryByText("Ana Pérez")).toBeNull();

      act(() => router.history.back());
      await screen.findByText("Formulario de Clerk");
      expect(router.state.location.pathname).toBe("/entrar");
      expect(screen.queryByText("Ana Pérez")).toBeNull();
      expect(screen.queryByRole("heading", { name: titulo })).toBeNull();
    });
  }
});
