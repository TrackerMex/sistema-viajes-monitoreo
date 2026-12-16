// @vitest-environment happy-dom
// sistema-de-diseno, R29: la apariencia de Clerk sale de los tokens de
// tokens.css; localization sigue en es-MX y la fuente es la de la página.
import { esMX } from "@clerk/localizations";
import { screen } from "@testing-library/react";
import { describe, expect, it, vi } from "vitest";

import { tokensCss } from "../../styles/prueba/documento";
import { leerTokens, valorDeToken } from "../ui/tokens";
import { falso } from "./prueba/clerk-falso";
import { montar, usarEntornoDePrueba } from "./prueba/entorno";

vi.mock("@clerk/react", async () => (await import("./prueba/clerk-falso")).moduloFalso);

usarEntornoDePrueba();

/** La tabla «Variables de Clerk» del diseño: variable → token. */
const TABLA: [string, string][] = [
  ["colorPrimary", "--color-acento"],
  ["colorPrimaryForeground", "--color-blanco"],
  ["colorDanger", "--color-retraso"],
  ["colorSuccess", "--color-ok"],
  ["colorWarning", "--color-riesgo"],
  ["colorForeground", "--color-texto"],
  ["colorMutedForeground", "--color-texto-tenue"],
  ["colorMuted", "--color-control"],
  ["colorBackground", "--color-fondo"],
  ["colorInput", "--color-fondo"],
  ["colorInputForeground", "--color-texto"],
  ["colorRing", "--color-acento"],
  ["colorNeutral", "--color-texto"],
  ["borderRadius", "--radius-campo"],
];

async function proveedorDeClerk() {
  falso.poner({ isSignedIn: false, sessionId: null });
  montar("/entrar");
  await screen.findByText("Formulario de Clerk");
  return falso.proveedor as { appearance: { variables: Record<string, string> } };
}

describe("R29: la apariencia de Clerk sale de los tokens", () => {
  it("R29: appearance.variables tiene el valor de tokens.css de cada token de la tabla", async () => {
    const { appearance } = await proveedorDeClerk();
    const tokens = leerTokens(tokensCss());
    expect(Object.keys(appearance.variables).sort()).toEqual(TABLA.map(([v]) => v).sort());
    for (const [variable, token] of TABLA) {
      const enCss = tokens[token];
      expect(enCss, token).toBeDefined();
      expect(appearance.variables[variable]?.toLowerCase(), variable).toBe(enCss?.toLowerCase());
    }
    expect(appearance.variables["colorPrimary"]).toBe("#5B41F2");
    expect(appearance.variables["colorDanger"]).toBe(valorDeToken("--color-retraso"));
  });

  it("R29: localization sigue en es-MX y Clerk hereda la fuente de la página", async () => {
    const proveedor = (await proveedorDeClerk()) as unknown as Record<string, unknown> & {
      appearance: { variables: Record<string, string> };
    };
    expect(proveedor["localization"]).toBe(esMX);
    expect(proveedor.appearance.variables).not.toHaveProperty("fontFamily");
  });

  it("R29: valorDeToken lanza un error si el token no existe", () => {
    expect(() => valorDeToken("--color-marco")).toThrow("--color-marco");
  });
});
