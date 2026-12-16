// @vitest-environment happy-dom
// migracion-auth-roles, R28: / lleva según el rol de GET /api/v2/auth/yo.
import { screen, waitFor } from "@testing-library/react";
import { describe, expect, it, vi } from "vitest";

import { YO, montar, respuestas, usarEntornoDePrueba, yo } from "./prueba/entorno";

vi.mock("@clerk/react", async () => (await import("./prueba/clerk-falso")).moduloFalso);

usarEntornoDePrueba();

describe("R28: / lleva según el rol de GET /api/v2/auth/yo", () => {
  for (const [rol, destino, titulo] of [
    ["admin", "/inicio", /^(Buenos días|Buenas tardes|Buenas noches), Ana Pérez$/],
    ["monitorista", "/inicio", /^(Buenos días|Buenas tardes|Buenas noches), Ana Pérez$/],
    ["cliente_editor", "/mis-viajes", "Mis viajes"],
    ["cliente_lector", "/mis-viajes", "Mis viajes"],
  ] as const) {
    // El Clerk falso dice «admin» en sus claims: no debe contar.
    it(`R28: ${rol} va a ${destino}`, async () => {
      respuestas.set(YO, yo(rol));
      const { router } = montar("/");
      await waitFor(() => expect(router.state.location.pathname).toBe(destino));
      expect(await screen.findByRole("heading", { name: titulo })).toBeTruthy();
    });
  }
});
