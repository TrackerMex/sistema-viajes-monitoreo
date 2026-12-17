// R50, R65 y R67: destinos del portal por rol. El lector sí ve «Unidades» y
// «Contactos» en modo consulta; lo único que nunca ve es «Planificar viaje».
import { describe, expect, it } from "vitest";

import {
  DESTINOS_DE_ADMIN,
  DESTINOS_DE_CLIENTE,
  DESTINOS_DE_MONITOREO,
  destinosDeCliente,
  destinosDeMonitoreo,
} from "./navegacion";

const nombres = (esEditor: boolean) =>
  destinosDeCliente(esEditor)
    .flat()
    .map((destino) => destino.nombre);

describe("R50: destinosDeCliente", () => {
  it("R50: cliente_lector ve Mis viajes, Mis solicitudes, Unidades y Contactos, sin Planificar viaje", () => {
    expect(nombres(false)).toEqual([
      "Mis viajes",
      "Mis solicitudes",
      "Unidades",
      "Contactos",
      "Mis informes",
    ]);
    expect(nombres(false)).not.toContain("Planificar viaje");
  });

  it("R50: cliente_editor ve además Planificar viaje, en este orden", () => {
    expect(nombres(true)).toEqual([
      "Mis viajes",
      "Planificar viaje",
      "Mis solicitudes",
      "Unidades",
      "Contactos",
      "Mis informes",
    ]);
  });
});

// migracion-administracion, R19: «Administración» solo aparece para admin.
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
