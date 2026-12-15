// @vitest-environment happy-dom
// migracion-auth-roles, R32: mientras carga la sesión no se ve nada protegido.
import { screen, waitFor } from "@testing-library/react";
import { describe, expect, it, vi } from "vitest";

import { falso } from "./prueba/clerk-falso";
import { YO, montar, respuestas, rutasPedidas, usarEntornoDePrueba } from "./prueba/entorno";

vi.mock("@clerk/react", async () => (await import("./prueba/clerk-falso")).moduloFalso);

usarEntornoDePrueba();

/** El espacio reservado: aria-busy y el texto para lector de pantalla. */
function espacioReservado() {
  return screen.queryByText("Cargando tu sesión…")?.closest('[aria-busy="true"]') ?? null;
}

describe("R32: mientras carga", () => {
  it("R32: mientras Clerk carga solo se ve el espacio reservado con aria-busy", () => {
    falso.poner({ isLoaded: false, isSignedIn: false, sessionId: null, status: "loading" });
    montar("/inicio");
    expect(espacioReservado()).not.toBeNull();
    expect(screen.queryByText("Formulario de Clerk")).toBeNull();
    expect(screen.queryByRole("heading")).toBeNull();
  });

  for (const ruta of ["/", "/inicio", "/mis-viajes"]) {
    it(`R32: mientras GET /api/v2/auth/yo no responde, ${ruta} no muestra nada de la ruta`, async () => {
      respuestas.set(YO, "pendiente");
      montar(ruta);
      await waitFor(() => expect(rutasPedidas()).toEqual([YO]));
      await waitFor(() => expect(espacioReservado()).not.toBeNull());
      expect(screen.queryByRole("heading")).toBeNull();
      expect(screen.queryByRole("link")).toBeNull();
      expect(screen.queryByRole("button")).toBeNull();
    });
  }
});
