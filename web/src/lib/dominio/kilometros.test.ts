// mapa-en-vivo (20, 4b/1): en México el decimal es punto y miles con coma.
import { describe, expect, it } from "vitest";

import { kilometros } from "./kilometros";

describe("kilometros", () => {
  it("184.2 sin coma decimal y 1,234.5 con coma de miles", () => {
    expect(kilometros(184.2)).toBe("184.2");
    expect(kilometros(1234.5)).toBe("1,234.5");
    expect(kilometros(0)).toBe("0.0");
  });
});
