// sistema-de-diseno, R28: con prefers-reduced-motion no hay transiciones ni
// giro: cada transición y cada animación de lib/ui tiene su motion-reduce, y
// no hay animaciones de entrada con desplazamiento (tw-animate-css).
import { readdirSync, readFileSync } from "node:fs";
import { join, relative } from "node:path";

import { describe, expect, it } from "vitest";

import { buttonVariants } from "./shadcn/button";

const UI = import.meta.dirname;

const CADENA = /"[^"]*"|`[^`]*`|'[^']*'/g;
const TRANSICION = /(?:^|[\s"'`:])transition(?:-(?!none)[\w]+)?(?=[\s"'`])/;
const SIN_TRANSICION = /(?:^|[\s"'`])motion-reduce:transition-none(?=[\s"'`])/;
const GIRO = /(?:^|[\s"'`:])animate-(?!none)[\w-]+(?=[\s"'`])/;
const SIN_GIRO = /(?:^|[\s"'`])motion-reduce:animate-none(?=[\s"'`])/;
const ENTRADA =
  /(?:^|[\s"'`:])(animate-in|animate-out|fade-(?:in|out)-\d+|zoom-(?:in|out)-\d+|slide-(?:in|out)-from-[\w-]+)(?=[\s"'`])/g;

function movimientoSinFreno(archivo: string, texto: string): string[] {
  const hallazgos: string[] = [];
  texto.split("\n").forEach((linea, i) => {
    for (const [cadena = ""] of linea.matchAll(CADENA)) {
      const donde = `${archivo}:${i + 1}`;
      if (TRANSICION.test(cadena) && !SIN_TRANSICION.test(cadena)) {
        hallazgos.push(`${donde}: transición sin motion-reduce:transition-none`);
      }
      if (GIRO.test(cadena) && !SIN_GIRO.test(cadena)) {
        hallazgos.push(`${donde}: animación sin motion-reduce:animate-none`);
      }
      for (const [, clase] of cadena.matchAll(ENTRADA)) hallazgos.push(`${donde}: ${clase}`);
    }
  });
  return hallazgos;
}

describe("R28: menos movimiento", () => {
  it("R28: cada transición y animación de lib/ui se detiene con prefers-reduced-motion", () => {
    const archivos = readdirSync(UI, { recursive: true, withFileTypes: true })
      .filter((e) => e.isFile() && /\.tsx?$/.test(e.name) && !/\.test\.tsx?$/.test(e.name))
      .map((e) => join(e.parentPath, e.name));
    const hallazgos = archivos.flatMap((ruta) =>
      movimientoSinFreno(relative(UI, ruta), readFileSync(ruta, "utf8")),
    );
    expect(hallazgos).toEqual([]);
  });

  it("R28: el botón cambia de color con transition-colors, que se quita con motion-reduce", () => {
    const clases = buttonVariants().split(/\s+/);
    expect(clases).toEqual(
      expect.arrayContaining(["transition-colors", "motion-reduce:transition-none"]),
    );
  });

  it("R28: la revisión detecta transiciones, giros y entradas sin freno", () => {
    expect(
      movimientoSinFreno(
        "a.tsx",
        'const a = "transition-all hover:bg-control"; const b = "animate-spin"; const c = "data-open:animate-in data-open:zoom-in-95"',
      ),
    ).toEqual([
      "a.tsx:1: transición sin motion-reduce:transition-none",
      "a.tsx:1: animación sin motion-reduce:animate-none",
      "a.tsx:1: animación sin motion-reduce:animate-none",
      "a.tsx:1: animate-in",
      "a.tsx:1: zoom-in-95",
    ]);
    expect(
      movimientoSinFreno(
        "a.tsx",
        'const a = "transition-opacity motion-reduce:transition-none data-[starting-style]:opacity-0"; const b = "animate-spin motion-reduce:animate-none"',
      ),
    ).toEqual([]);
  });
});
