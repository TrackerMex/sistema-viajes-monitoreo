// migracion-administracion, R19: «Administración» solo aparece para admin.
import { describe, expect, it } from "vitest";

import {
  DESTINOS_DE_ADMIN,
  DESTINOS_DE_CLIENTE,
  DESTINOS_DE_MONITOREO,
  destinosDeMonitoreo,
} from "./navegacion";

describe("R19: destino Administración", () => {
  it("solo está en DESTINOS_DE_ADMIN y solo llega al grupo administrador", () => {
    const deAdmin = DESTINOS_DE_ADMIN.flat();
    expect(deAdmin).toContainEqual(
      expect.objectContaining({ nombre: "Administración", a: "/admin" }),
    );
    expect(DESTINOS_DE_MONITOREO.flat()).not.toContainEqual(
      expect.objectContaining({ nombre: "Administración" }),
    );
    expect(DESTINOS_DE_CLIENTE.flat()).not.toContainEqual(
      expect.objectContaining({ nombre: "Administración" }),
    );
    expect(destinosDeMonitoreo(true, undefined).flat()).toContainEqual(
      expect.objectContaining({ nombre: "Administración", a: "/admin" }),
    );
    expect(destinosDeMonitoreo(false, undefined).flat()).not.toContainEqual(
      expect.objectContaining({ nombre: "Administración" }),
    );
  });
});

describe("R9: destino Seguimiento en vivo", () => {
  it("está en DESTINOS_DE_MONITOREO y no en DESTINOS_DE_CLIENTE", () => {
    expect(DESTINOS_DE_MONITOREO.flat()).toContainEqual(
      expect.objectContaining({ nombre: "Seguimiento en vivo", a: "/seguimiento" }),
    );
    expect(DESTINOS_DE_CLIENTE.flat()).not.toContainEqual(
      expect.objectContaining({ nombre: "Seguimiento en vivo" }),
    );
  });
});
