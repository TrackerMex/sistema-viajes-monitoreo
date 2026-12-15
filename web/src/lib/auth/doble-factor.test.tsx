// @vitest-environment happy-dom
// migracion-auth-roles, R31: monitoreo sin segundo factor.
import { fireEvent, screen, waitFor } from "@testing-library/react";
import { describe, expect, it, vi } from "vitest";

import { falso } from "./prueba/clerk-falso";
import { YO, error, montar, respuestas, usarEntornoDePrueba } from "./prueba/entorno";

vi.mock("@clerk/react", async () => (await import("./prueba/clerk-falso")).moduloFalso);

usarEntornoDePrueba();

describe("R31: doble factor", () => {
  for (const ruta of ["/", "/inicio"]) {
    it(`R31: con 403 doble_factor_requerido en ${ruta} muestra /doble-factor con sus dos botones`, async () => {
      respuestas.set(YO, error(403, "doble_factor_requerido"));
      const { router } = montar(ruta);
      expect(await screen.findByRole("heading", { name: "Activa el doble factor" })).toBeTruthy();
      expect(router.state.location.pathname).toBe("/doble-factor");
      expect(
        screen.getByText(
          "Tu rol ve los viajes de todos los clientes, así que tu cuenta pide un segundo paso al iniciar sesión. Actívalo, cierra sesión y vuelve a entrar.",
        ),
      ).toBeTruthy();

      fireEvent.click(screen.getByRole("button", { name: "Activar doble factor" }));
      expect(falso.openUserProfile).toHaveBeenCalledWith({
        __experimental_startPath: "/security",
      });

      fireEvent.click(screen.getByRole("button", { name: "Volver a entrar" }));
      await waitFor(() => expect(router.state.location.pathname).toBe("/entrar"));
      expect(falso.signOut).toHaveBeenCalledTimes(1);
    });
  }
});
