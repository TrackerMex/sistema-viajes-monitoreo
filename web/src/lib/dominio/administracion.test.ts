// migracion-administracion (14), R3, R7, R9, R15: textos puros de rol y de
// estado de acceso, motivos de revisión legibles y validación de nombre y
// correo de las fichas de usuario.
import { describe, expect, it } from "vitest";

import {
  estadoDeAcceso,
  esDeOperador,
  textoRol,
  validarCorreo,
  validarNombre,
  type CuentaAdmin,
} from "./administracion";

function cuenta(parcial: Partial<CuentaAdmin> = {}): CuentaAdmin {
  return {
    id: 7,
    nombre: "María Fernanda Hernández",
    correo: "maria@example.com",
    activo: true,
    created_at: "2026-12-16T15:30:00-06:00",
    rol: "monitorista",
    origen: "decision",
    motivo: null,
    vinculado: true,
    clientes: [],
    version: "v7",
    ...parcial,
  };
}

describe("R3: textoRol", () => {
  it("nombra los cuatro roles y la ausencia de rol", () => {
    expect(textoRol("admin")).toBe("Administrador");
    expect(textoRol("monitorista")).toBe("Monitorista");
    expect(textoRol("cliente_editor")).toBe("Cliente editor");
    expect(textoRol("cliente_lector")).toBe("Cliente lector");
    expect(textoRol(null)).toBe("Sin rol asignado");
  });
});

describe("R3: estadoDeAcceso", () => {
  it("distingue activo, inactivo, pendiente de vinculación y pendiente de rol", () => {
    expect(estadoDeAcceso(cuenta()).texto).toBe("Activo");

    expect(estadoDeAcceso(cuenta({ activo: false })).texto).toBe("Inactivo");

    const sinVinculo = estadoDeAcceso(cuenta({ vinculado: false }));
    expect(sinVinculo.texto).toBe("Pendiente de vinculación");

    const sinRol = estadoDeAcceso(cuenta({ rol: null, origen: null, motivo: "editor_legacy" }));
    expect(sinRol.texto).toBe("Pendiente de rol");
    expect(sinRol.detalle).toMatch(/editor/i);
  });

  it("la inactividad manda sobre las demás pendientes", () => {
    const estado = estadoDeAcceso(
      cuenta({ activo: false, vinculado: false, rol: null, motivo: "admin_legacy" }),
    );
    expect(estado.texto).toBe("Inactivo");
  });

  it("sin rol manda el pendiente de rol aunque falte el vínculo, y su detalle explica el motivo", () => {
    const motivos: [CuentaAdmin["motivo"], RegExp][] = [
      ["admin_legacy", /administrador/i],
      ["editor_legacy", /editor/i],
      ["lector_sin_clientes", /lector.*clientes|clientes/i],
      ["rol_legacy_cambio", /cambi[oó]|decisi[oó]n/i],
      [null, /decisi[oó]n de rol/i],
    ];
    for (const [motivo, detalle] of motivos) {
      const estado = estadoDeAcceso(cuenta({ rol: null, origen: null, motivo, vinculado: false }));
      expect(estado.texto, `motivo ${motivo}`).toBe("Pendiente de rol");
      expect(estado.detalle, `motivo ${motivo}`).toMatch(detalle);
    }
  });
});

describe("R15: validarNombre y validarCorreo", () => {
  it("el nombre admite de 1 a 150 caracteres tras recortar espacios", () => {
    expect(validarNombre("  Ana María  ")).toBeUndefined();
    expect(validarNombre("x".repeat(150))).toBeUndefined();
    expect(validarNombre("")).toMatch(/nombre/i);
    expect(validarNombre("   ")).toMatch(/nombre/i);
    expect(validarNombre("x".repeat(151))).toMatch(/150/);
  });

  it("el correo admite hasta 190 caracteres con formato básico, recortado", () => {
    expect(validarCorreo("ana@example.com")).toBeUndefined();
    expect(validarCorreo("  ana@example.com  ")).toBeUndefined();
    expect(validarCorreo(`${"a".repeat(178)}@example.com`)).toBeUndefined();
    expect(validarCorreo("")).toMatch(/correo/i);
    expect(validarCorreo("anaexample.com")).toMatch(/correo/i);
    expect(validarCorreo("ana@ejemplo")).toMatch(/correo/i);
    expect(validarCorreo("ana@@example.com")).toMatch(/correo/i);
    expect(validarCorreo(`${"a".repeat(179)}@example.com`)).toMatch(/190/);
  });
});

describe("R9: esDeOperador (cuenta admin o propia)", () => {
  it("reservada si es admin o si coincide el correo del actor, sin importar mayúsculas", () => {
    expect(esDeOperador(cuenta({ rol: "admin" }), undefined)).toBe(true);
    expect(esDeOperador(cuenta(), { correo: "MARIA@example.com" })).toBe(true);
    expect(esDeOperador(cuenta(), { correo: "otra@example.com" })).toBe(false);
    expect(esDeOperador(cuenta(), undefined)).toBe(false);
    expect(esDeOperador(cuenta(), { id: 7 })).toBe(true);
    expect(esDeOperador(cuenta(), { id: 8 })).toBe(false);
  });
});
