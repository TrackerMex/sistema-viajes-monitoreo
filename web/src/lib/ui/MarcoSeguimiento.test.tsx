// @vitest-environment happy-dom
// mapa-en-vivo (20), R11 (hueco de la revisión cruzada, encargo 11): con
// los destinos reales de cada rol, el destino de Seguimiento queda en la
// barra visible en el celular; solo caería bajo «Más» si no cupiera entre
// los primeros cuatro.
import { cleanup, screen, within } from "@testing-library/react";
import userEvent from "@testing-library/user-event";
import { afterEach, describe, expect, it, vi } from "vitest";

import { destinosDeMonitoreo } from "../navegacion";
import { MarcoApp } from "./MarcoApp";
import { montarConRouter } from "./prueba/router";

afterEach(cleanup);

const clases = (elemento: Element | null | undefined) =>
  elemento?.getAttribute("class")?.split(/\s+/) ?? [];

async function montarMarco(administrador: boolean) {
  const destinos = destinosDeMonitoreo(administrador, undefined);
  const router = await montarConRouter(
    () => (
      <MarcoApp
        usuario={{ nombre: "Ana Pérez" }}
        destinos={destinos}
        alAbrirMiCuenta={vi.fn()}
        alCerrarSesion={vi.fn()}
      >
        <h1>Seguimiento en vivo</h1>
      </MarcoApp>
    ),
    "/seguimiento",
  );
  return router;
}

describe("R11: el destino de Seguimiento en el celular con las listas reales", () => {
  it("R11: monitoreo lo tiene visible (no bajo «Más») porque cabe entre los primeros", async () => {
    await montarMarco(false);
    const item = screen.getByRole("link", { name: "Seguimiento en vivo" }).closest("li");
    expect(clases(item).includes("max-md:hidden"), "visible en celular").toBe(false);

    const usuario = userEvent.setup();
    await usuario.click(screen.getByRole("button", { name: "Más" }));
    const menu = await screen.findByRole("menu");
    expect(within(menu).queryByRole("menuitem", { name: "Seguimiento en vivo" })).toBeNull();
  });

  it("R11: administración también lo tiene visible con su lista completa", async () => {
    await montarMarco(true);
    const item = screen.getByRole("link", { name: "Seguimiento en vivo" }).closest("li");
    expect(clases(item).includes("max-md:hidden"), "visible en celular").toBe(false);
  });
});
