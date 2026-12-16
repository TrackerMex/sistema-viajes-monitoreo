// sistema-de-diseno, R42: las iniciales del Avatar.
import { describe, expect, it } from "vitest";

import { iniciales } from "./iniciales";

describe("R42: iniciales", () => {
  it("R42: primera letra de las dos primeras palabras, en mayúsculas", () => {
    expect(iniciales("Ana Pérez")).toBe("AP");
    expect(iniciales("ángel  óscar ruiz")).toBe("ÁÓ");
    expect(iniciales("Rosa")).toBe("R");
    expect(iniciales("  maría   de la luz  ")).toBe("MD");
    expect(iniciales("ñoño")).toBe("Ñ");
  });

  it("R42: vacío o solo espacios da vacío", () => {
    expect(iniciales("")).toBe("");
    expect(iniciales("   ")).toBe("");
  });
});
