// sistema-de-diseno, R8: ningún componente de lib/ui (incluido lib/ui/shadcn/)
// quita el contorno sin poner el foco visible.
import { readdirSync, readFileSync } from "node:fs";
import { join, relative } from "node:path";

import { describe, expect, it } from "vitest";

const UI = import.meta.dirname;

/** Cadenas de clases con outline-none y sin foco (focus-visible:foco o foco-dentro). */
function contornosSinFoco(archivo: string, texto: string): string[] {
  const hallazgos: string[] = [];
  texto.split("\n").forEach((linea, i) => {
    for (const [cadena = ""] of linea.matchAll(/"[^"]*"|`[^`]*`|'[^']*'/g)) {
      const quita = /(?:^|[\s"'`:])outline-none(?=[\s"'`])/.test(cadena);
      // El foco lo puede poner el contenedor: has-[…:focus-visible]:foco.
      const pone = /(?:^|[\s"'`])(?:\S*:)?foco(?:-dentro)?(?=[\s"'`])/.test(cadena);
      if (quita && !pone) {
        hallazgos.push(`${archivo}:${i + 1}: outline-none sin foco visible`);
      }
    }
  });
  return hallazgos;
}

describe("R8: foco visible en todo lib/ui", () => {
  it("R8: ningún archivo de lib/ui quita el contorno sin poner focus-visible:foco", () => {
    const archivos = readdirSync(UI, { recursive: true, withFileTypes: true })
      .filter((e) => e.isFile() && /\.tsx?$/.test(e.name) && !/\.test\.tsx?$/.test(e.name))
      .map((e) => join(e.parentPath, e.name));
    expect(archivos.length).toBeGreaterThan(0);
    const hallazgos = archivos.flatMap((ruta) =>
      contornosSinFoco(relative(UI, ruta), readFileSync(ruta, "utf8")),
    );
    expect(hallazgos).toEqual([]);
  });

  it("R8: la revisión detecta outline-none sin foco y deja pasar el que lo pone", () => {
    expect(
      contornosSinFoco("a.tsx", 'const c = "rounded-campo outline-none focus-visible:ring-2"'),
    ).toEqual(["a.tsx:1: outline-none sin foco visible"]);
    expect(contornosSinFoco("a.tsx", 'const c = "outline-none focus-visible:foco"')).toEqual([]);
    expect(
      contornosSinFoco("a.tsx", "const c = 'outline-none data-highlighted:foco-dentro'"),
    ).toEqual([]);
    expect(
      contornosSinFoco(
        "a.tsx",
        'const c = "[&_input]:focus-visible:outline-none has-[input:focus-visible]:foco"',
      ),
    ).toEqual([]);
    expect(contornosSinFoco("a.tsx", 'const c = "focus-visible:outline-none"')).toEqual([
      "a.tsx:1: outline-none sin foco visible",
    ]);
  });
});
