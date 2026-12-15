// @vitest-environment happy-dom
// migracion-auth-roles, R30: con sesión de Clerk pero sin rol en Tracker.
import { fireEvent, screen, waitFor } from "@testing-library/react";
import { describe, expect, it, vi } from "vitest";

import { falso } from "./prueba/clerk-falso";
import { YO, error, montar, respuestas, usarEntornoDePrueba } from "./prueba/entorno";

vi.mock("@clerk/react", async () => (await import("./prueba/clerk-falso")).moduloFalso);

usarEntornoDePrueba();

describe("R30: sin acceso", () => {
  for (const ruta of ["/", "/inicio", "/mis-viajes"]) {
    it(`R30: con 403 sin_acceso en ${ruta} muestra /sin-acceso con su texto y «Cerrar sesión», sin enlaces`, async () => {
      respuestas.set(YO, error(403, "sin_acceso"));
      const { router } = montar(ruta);
      expect(
        await screen.findByRole("heading", { name: "Tu cuenta no tiene acceso" }),
      ).toBeTruthy();
      expect(router.state.location.pathname).toBe("/sin-acceso");
      expect(
        screen.getByText(
          "Iniciaste sesión, pero tu cuenta todavía no tiene un rol en Tracker. Pide a un administrador de monitoreo que la revise.",
        ),
      ).toBeTruthy();
      expect(screen.queryAllByRole("link")).toHaveLength(0);
      fireEvent.click(screen.getByRole("button", { name: "Cerrar sesión" }));
      await waitFor(() => expect(router.state.location.pathname).toBe("/entrar"));
      expect(falso.signOut).toHaveBeenCalledTimes(1);
    });
  }
});
