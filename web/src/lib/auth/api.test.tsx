// @vitest-environment happy-dom
// migracion-auth-roles, R27: el token de Clerk viaja en la cabecera; un 401
// cierra la sesión una sola vez.
import { act, screen } from "@testing-library/react";
import { describe, expect, it, vi } from "vitest";

import { falso } from "./prueba/clerk-falso";
import {
  YO,
  error,
  fetchFalso,
  montar,
  respuestas,
  rutasPedidas,
  usarEntornoDePrueba,
  yo,
} from "./prueba/entorno";

vi.mock("@clerk/react", async () => (await import("./prueba/clerk-falso")).moduloFalso);

usarEntornoDePrueba();

describe("R27: el token viaja en la cabecera", () => {
  it("R27: cada petición a /api/v2 lleva Authorization: Bearer con el token de getToken()", async () => {
    respuestas.set(YO, yo("admin"));
    montar("/inicio");
    await screen.findByRole("heading", { name: "Inicio" });
    expect(rutasPedidas()).toContain(YO);
    for (const [ruta, init] of fetchFalso.mock.calls as unknown as [string, RequestInit][]) {
      expect(ruta.startsWith("/api/v2/")).toBe(true);
      expect(new Headers(init.headers).get("Authorization")).toBe("Bearer token-de-prueba-1");
    }
    expect(falso.getToken).toHaveBeenCalled();
  });

  it("R27: con 401 cierra la sesión, vacía la caché y lleva a /entrar con el aviso, sin ciclo", async () => {
    respuestas.set(YO, error(401, "sin_sesion"));
    const { router, queryClient } = montar("/inicio");
    expect(
      await screen.findByText("Tu sesión no es válida o ya venció. Vuelve a iniciar sesión."),
    ).toBeTruthy();
    expect(router.state.location.pathname).toBe("/entrar");
    expect(falso.signOut).toHaveBeenCalledTimes(1);
    expect(queryClient.getQueryCache().getAll()).toHaveLength(0);
    await act(() => new Promise((listo) => setTimeout(listo, 100)));
    expect(rutasPedidas()).toEqual([YO]);
    expect(falso.signOut).toHaveBeenCalledTimes(1);
  });
});
