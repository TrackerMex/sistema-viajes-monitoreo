// @vitest-environment happy-dom
// migracion-convivencia-lectura, R10: lectura del nonce desde <meta property="csp-nonce">
// y paso a ClerkProvider (con telemetry={false}) y al CSPProvider de Base UI.
import { QueryClient } from "@tanstack/react-query";
import { createMemoryHistory } from "@tanstack/react-router";
import { render } from "@testing-library/react";
import { afterEach, describe, expect, it, vi } from "vitest";

import { crearRouter } from "../router";
import { ConClerk } from "./auth/con-clerk";
import { falso } from "./auth/prueba/clerk-falso";
import { YO, respuestas, usarEntornoDePrueba, yo } from "./auth/prueba/entorno";
import { leerNonce } from "./csp";

vi.mock("@clerk/react", async () => (await import("./auth/prueba/clerk-falso")).moduloFalso);

usarEntornoDePrueba();

afterEach(() => {
  document.head.innerHTML = "";
});

describe("R10: leerNonce", () => {
  it("devuelve undefined cuando no existe <meta property='csp-nonce'>", () => {
    expect(leerNonce()).toBeUndefined();
  });

  it("lee la propiedad .nonce aunque el navegador haya vaciado el atributo", () => {
    const meta = document.createElement("meta");
    meta.setAttribute("property", "csp-nonce");
    meta.nonce = "nonce-prop-123";
    meta.setAttribute("nonce", "");
    document.head.appendChild(meta);

    expect(leerNonce()).toBe("nonce-prop-123");
  });

  it("lee el atributo nonce como respaldo si .nonce está vacío", () => {
    const meta = document.createElement("meta");
    meta.setAttribute("property", "csp-nonce");
    meta.setAttribute("nonce", "nonce-attr-456");
    document.head.appendChild(meta);

    expect(leerNonce()).toBe("nonce-attr-456");
  });
});

describe("R10: ConClerk pasa nonce y telemetry=false", () => {
  it("pasa el nonce del meta y telemetry={false} a ClerkProvider", () => {
    respuestas.set(YO, yo("admin"));
    const meta = document.createElement("meta");
    meta.setAttribute("property", "csp-nonce");
    meta.nonce = "nonce-sesion-789";
    document.head.appendChild(meta);

    const queryClient = new QueryClient();
    const router = crearRouter(queryClient, createMemoryHistory({ initialEntries: ["/inicio"] }));
    render(
      <ConClerk
        clavePublicable="clave-prueba"
        router={router}
        queryClient={queryClient}
        recargar={() => {}}
        limite={Date.now() + 10_000}
      />,
    );

    expect(falso.proveedor).toMatchObject({
      nonce: "nonce-sesion-789",
      telemetry: false,
    });
  });
});
