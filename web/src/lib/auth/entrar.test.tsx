// @vitest-environment happy-dom
// migracion-auth-roles, R26: sin sesión de Clerk, todo lleva a /entrar.
import { esMX } from "@clerk/localizations";
import { act, cleanup, screen } from "@testing-library/react";
import { describe, expect, it, vi } from "vitest";

import { falso } from "./prueba/clerk-falso";
import { YO, montar, respuestas, rutasPedidas, usarEntornoDePrueba, yo } from "./prueba/entorno";

vi.mock("@clerk/react", async () => (await import("./prueba/clerk-falso")).moduloFalso);

usarEntornoDePrueba();

describe("R26: sin sesión de Clerk", () => {
  it("R26: cualquier ruta salvo /entrar lleva a /entrar?redirect=<ruta pedida>", async () => {
    falso.poner({ isSignedIn: false, sessionId: null });
    for (const ruta of ["/inicio", "/mis-viajes?viaje=7", "/", "/no-existe", "/sin-acceso"]) {
      const { router } = montar(ruta);
      await screen.findByText("Formulario de Clerk");
      expect(router.state.location.pathname).toBe("/entrar");
      expect(router.state.location.search).toEqual({ redirect: ruta });
      expect(falso.signIn?.["forceRedirectUrl"]).toBe(ruta);
      cleanup();
    }
    expect(rutasPedidas()).toEqual([]);
  });

  it("R26: el inicio de sesión de Clerk usa es-MX y el acento #5B41F2", async () => {
    falso.poner({ isSignedIn: false, sessionId: null });
    montar("/entrar");
    await screen.findByText("Formulario de Clerk");
    expect(falso.proveedor?.["publishableKey"]).toBe("clave-publicable-de-prueba");
    expect(falso.proveedor?.["localization"]).toBe(esMX);
    expect(falso.proveedor?.["appearance"]).toMatchObject({
      variables: { colorPrimary: "#5B41F2" },
    });
  });

  it("R26: un redirect que no es una ruta de la web se ignora", async () => {
    falso.poner({ isSignedIn: false, sessionId: null });
    for (const malo of ["https://malo.example/x", "//malo.example/x", "/\\malo.example", "x"]) {
      montar(`/entrar?redirect=${encodeURIComponent(malo)}`);
      await screen.findByText("Formulario de Clerk");
      expect(falso.signIn?.["forceRedirectUrl"]).toBe("/");
      cleanup();
    }
  });

  it("R26: al iniciar sesión vuelve a la ruta pedida", async () => {
    falso.poner({ isSignedIn: false, sessionId: null });
    respuestas.set(YO, yo("cliente_lector"));
    const { router } = montar("/mis-viajes");
    await screen.findByText("Formulario de Clerk");
    act(() => falso.poner({ isSignedIn: true, sessionId: "sess_prueba_2" }));
    expect(await screen.findByRole("heading", { name: "Mis viajes" })).toBeTruthy();
    expect(router.state.location.pathname).toBe("/mis-viajes");
  });
});
