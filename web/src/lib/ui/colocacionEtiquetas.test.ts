// mapa-en-vivo (20, 4h/1): la etiqueta completa, sin tocar obstáculos.
import { describe, expect, it } from "vitest";

import { elegirLado, type LadoEtiqueta, type Rect } from "./colocacionEtiquetas";

const lienzo: Rect = { x: 0, y: 0, width: 400, height: 300 };
const r = (x: number, y: number, width: number, height: number): Rect => ({ x, y, width, height });

describe("elegirLado", () => {
  it("prefiere la derecha cuando cabe y no toca nada", () => {
    const candidatos = new Map<LadoEtiqueta, Rect>([
      ["derecha", r(120, 90, 80, 24)],
      ["izquierda", r(0, 90, 80, 24)],
    ]);
    expect(elegirLado(candidatos, lienzo, [])).toBe("derecha");
  });

  it("salta a la izquierda si la derecha se sale por el borde", () => {
    const candidatos = new Map<LadoEtiqueta, Rect>([
      ["derecha", r(350, 90, 80, 24)],
      ["izquierda", r(260, 90, 80, 24)],
      ["abajo", r(340, 110, 80, 24)],
    ]);
    expect(elegirLado(candidatos, lienzo, [])).toBe("izquierda");
  });

  it("salta a la izquierda si a la derecha toca el marcador", () => {
    const candidatos = new Map<LadoEtiqueta, Rect>([
      ["derecha", r(140, 90, 80, 24)],
      ["izquierda", r(20, 90, 80, 24)],
    ]);
    expect(elegirLado(candidatos, lienzo, [r(160, 84, 44, 44)])).toBe("izquierda");
  });

  it("baja o sube cuando los lados chocan con obstáculos", () => {
    const candidatos = new Map<LadoEtiqueta, Rect>([
      ["derecha", r(140, 90, 80, 24)],
      ["izquierda", r(20, 90, 80, 24)],
      ["abajo", r(60, 120, 80, 24)],
      ["arriba", r(60, 60, 80, 24)],
    ]);
    expect(elegirLado(candidatos, lienzo, [r(150, 84, 44, 44), r(10, 84, 44, 44)])).toBe("abajo");
  });

  it("si ninguno cumple todo, gana el primero que no se corte", () => {
    const candidatos = new Map<LadoEtiqueta, Rect>([
      ["derecha", r(350, 90, 80, 24)],
      ["izquierda", r(260, 90, 80, 24)],
      ["abajo", r(340, 110, 80, 24)],
    ]);
    // Todos tocan el obstáculo, pero solo la izquierda cabe entera.
    expect(elegirLado(candidatos, lienzo, [r(260, 0, 200, 300)])).toBe("izquierda");
  });

  it("si ninguno cabe, la derecha por omisión", () => {
    const candidatos = new Map<LadoEtiqueta, Rect>([["derecha", r(390, 90, 80, 24)]]);
    expect(elegirLado(candidatos, lienzo, [])).toBe("derecha");
  });
});
