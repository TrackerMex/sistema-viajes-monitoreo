// @vitest-environment happy-dom
// migracion-administracion, R19: la guarda de Administración avisa al rol
// sin permiso y ofrece volver al inicio de ese rol.
import { cleanup, screen } from "@testing-library/react";
import { afterEach, describe, expect, it } from "vitest";

import { montarConRouter } from "../prueba/router";
import { SinPermisoAdministracion } from "./Permiso";

afterEach(cleanup);

describe("R19: SinPermisoAdministracion", () => {
  it("al monitorista le dice que su rol no tiene permiso y lo vuelve a Inicio", async () => {
    await montarConRouter(() => <SinPermisoAdministracion rol="monitorista" />);
    expect(await screen.findByText("Tu rol no tiene permiso para esta sección")).toBeTruthy();
    const enlace = screen.getByRole("link", { name: "Volver a Inicio" });
    expect(enlace.getAttribute("href")).toBe("/inicio");
  });

  it("al cliente lo vuelve a Mis viajes", async () => {
    await montarConRouter(() => <SinPermisoAdministracion rol="cliente_editor" />);
    expect(await screen.findByText("Tu rol no tiene permiso para esta sección")).toBeTruthy();
    const enlace = screen.getByRole("link", { name: "Volver a Mis viajes" });
    expect(enlace.getAttribute("href")).toBe("/mis-viajes");
  });
});
