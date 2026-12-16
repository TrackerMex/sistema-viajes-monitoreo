// sistema-de-diseno, R38: cn() une clases y resuelve choques con los nombres
// de los tokens de tracker.
import { describe, expect, it } from "vitest";

import { tokensCss } from "../styles/prueba/documento";
import { COLORES, RADIOS, SOMBRAS, TAMANOS_DE_TEXTO } from "./ui/nombres-de-tokens";
import { leerTokens } from "./ui/tokens";
import { cn } from "./utils";

/** Los nombres que define tokens.css con un prefijo, sin los modificadores `--x--y`. */
function nombresConPrefijo(prefijo: string): string[] {
  return Object.keys(leerTokens(tokensCss()))
    .filter((nombre) => nombre.startsWith(prefijo) && !nombre.slice(2).includes("--"))
    .map((nombre) => nombre.slice(prefijo.length))
    .sort();
}

describe("R38: cn() con tailwind-merge configurado con los tokens de tracker", () => {
  it("R38: tamaño y color de texto no chocan", () => {
    expect(cn("text-cuerpo", "text-texto-tenue")).toBe("text-cuerpo text-texto-tenue");
  });

  it("R38: dos tamaños, dos fondos, dos radios o dos sombras: gana el último", () => {
    expect(cn("text-cuerpo", "text-etiqueta")).toBe("text-etiqueta");
    expect(cn("bg-control", "bg-acento")).toBe("bg-acento");
    expect(cn("rounded-campo", "rounded-pildora")).toBe("rounded-pildora");
    expect(cn("shadow-flotante", "shadow-modal")).toBe("shadow-modal");
  });

  it("R38: la variante reemplaza el borde transparente y la búsqueda conserva el fondo del grupo", () => {
    expect(cn("border border-transparent", "border-borde-control")).toBe(
      "border border-borde-control",
    );
    expect(cn("bg-fondo disabled:bg-control", "bg-transparent disabled:bg-transparent")).toBe(
      "bg-transparent disabled:bg-transparent",
    );
  });

  it("R38: une condiciones como clsx", () => {
    const apagado = false;
    expect(cn("p-4", apagado && "p-2", { "gap-2": true, "gap-3": false })).toBe("p-4 gap-2");
  });

  it("R38: los nombres que conoce la configuración son exactamente los de tokens.css", () => {
    expect([...TAMANOS_DE_TEXTO].sort()).toEqual(nombresConPrefijo("--text-"));
    expect([...COLORES].sort()).toEqual(nombresConPrefijo("--color-"));
    expect([...RADIOS].sort()).toEqual(nombresConPrefijo("--radius-"));
    expect([...SOMBRAS].sort()).toEqual(nombresConPrefijo("--shadow-"));
  });
});
