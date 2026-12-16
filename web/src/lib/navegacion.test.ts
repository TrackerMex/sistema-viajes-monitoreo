// R50, R65 y R67: destinos del portal por rol. El lector sí ve «Unidades» y
// «Contactos» en modo consulta; lo único que nunca ve es «Planificar viaje».
import { describe, expect, it } from "vitest";

import { destinosDeCliente } from "./navegacion";

const nombres = (esEditor: boolean) =>
  destinosDeCliente(esEditor)
    .flat()
    .map((destino) => destino.nombre);

describe("R50: destinosDeCliente", () => {
  it("R50: cliente_lector ve Mis viajes, Mis solicitudes, Unidades y Contactos, sin Planificar viaje", () => {
    expect(nombres(false)).toEqual(["Mis viajes", "Mis solicitudes", "Unidades", "Contactos"]);
    expect(nombres(false)).not.toContain("Planificar viaje");
  });

  it("R50: cliente_editor ve además Planificar viaje, en este orden", () => {
    expect(nombres(true)).toEqual([
      "Mis viajes",
      "Planificar viaje",
      "Mis solicitudes",
      "Unidades",
      "Contactos",
    ]);
  });
});
