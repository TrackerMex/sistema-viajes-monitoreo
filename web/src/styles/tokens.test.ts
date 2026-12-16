// sistema-de-diseno, R1–R3: tokens.css tiene exactamente los tokens de
// docs/visual-direction.md §3, con sus valores, y reinicia los de Tailwind.
import { describe, expect, it } from "vitest";

import { bloquesDeCss, type BloqueCss } from "../lib/ui/tokens";
import { pares, stylesCss, tablaCon, tokensCss, visualDirection } from "./prueba/documento";

function bloque(css: string, cabecera: string): BloqueCss | undefined {
  return bloquesDeCss(css).find((b) => b.cabecera === cabecera);
}

function declaraciones(css: string, cabecera: string): Map<string, string> {
  return new Map(bloque(css, cabecera)?.declaraciones ?? []);
}

/** Todas las declaraciones de color del archivo, en cualquier bloque. */
function coloresDeclarados(bloques: BloqueCss[], encontrados: string[] = []): string[] {
  for (const b of bloques) {
    for (const [nombre] of b.declaraciones) {
      if (nombre.startsWith("--color-") && !nombre.endsWith("*")) encontrados.push(nombre);
    }
    coloresDeclarados(b.hijos, encontrados);
  }
  return encontrados;
}

const VAR = /^var\((--[a-z0-9-]+)\)$/;

/** R1: los colores y los alias de shadcn de tokens.css contra las tablas. */
function revisarColores(md: string, tokens: string, styles: string): string[] {
  const errores: string[] = [];
  const colores = new Map(pares(tablaCon(md, ["Token", "Valor", "Uso"], "--color-")));
  const alias = new Map(pares(tablaCon(md, ["Variable de shadcn", "Token de tracker"])));
  const theme = declaraciones(tokens, "@theme");
  const inline = declaraciones(tokens, "@theme inline");
  const root = declaraciones(tokens, ":root");

  if (theme.get("--color-*") !== "initial") errores.push("@theme no reinicia --color-*");
  for (const [nombre, valor] of colores) {
    const escrito = theme.get(nombre);
    if (escrito === undefined) errores.push(`falta el token ${nombre}`);
    else if (escrito.toLowerCase() !== valor.toLowerCase()) {
      errores.push(`${nombre} vale ${escrito}, la tabla dice ${valor}`);
    }
  }
  for (const [nombre, token] of alias) {
    const escrito = nombre === "--radius" ? root.get(nombre) : inline.get(nombre);
    if (escrito === undefined) {
      errores.push(`falta el alias ${nombre}`);
      continue;
    }
    const destino = VAR.exec(escrito)?.[1];
    if (destino === undefined)
      errores.push(`el alias ${nombre} tiene un valor literal: ${escrito}`);
    else if (destino !== token)
      errores.push(`el alias ${nombre} apunta a ${destino}, no a ${token}`);
  }
  for (const [nombre, escrito] of inline) {
    if (!nombre.startsWith("--color-")) continue;
    const destino = VAR.exec(escrito)?.[1];
    if (destino === undefined)
      errores.push(`el alias ${nombre} tiene un valor literal: ${escrito}`);
    else if (!colores.has(destino)) {
      errores.push(`el alias ${nombre} apunta a ${destino}, que no está en la tabla «Color»`);
    }
  }
  for (const nombre of coloresDeclarados(bloquesDeCss(tokens))) {
    if (!colores.has(nombre) && !alias.has(nombre)) {
      errores.push(`tokens.css define ${nombre}, que ninguna tabla tiene`);
    }
  }
  for (const [archivo, css] of [
    ["tokens.css", tokens],
    ["styles.css", styles],
  ] as const) {
    if (/(^|[\s,}])\.dark\b/.test(css)) errores.push(`${archivo} tiene un bloque .dark`);
    if (/@custom-variant\s+dark\b/.test(css)) {
      errores.push(`${archivo} tiene una variante dark personalizada`);
    }
  }
  return errores;
}

describe("R1: los colores y los alias de shadcn/ui de tokens.css son los de visual-direction §3", () => {
  it("R1: tokens.css tiene exactamente los tokens de «Color» y los alias de «Alias de shadcn/ui»", () => {
    expect(revisarColores(visualDirection(), tokensCss(), stylesCss())).toEqual([]);
  });

  it("R1: la revisión detecta cada caso prohibido", () => {
    const md = visualDirection();
    const bueno = tokensCss();
    const casos: [string, string, string][] = [
      [
        "falta un token",
        bueno.replace(/--color-acento:[^;]+;/, ""),
        "falta el token --color-acento",
      ],
      [
        "un valor distinto",
        bueno.replace(/--color-acento:[^;]+;/, "--color-acento: #000000;"),
        "--color-acento vale #000000",
      ],
      [
        "un color que ninguna tabla tiene",
        bueno.replace("@theme {", "@theme {\n  --color-marco: #ffffff;"),
        "tokens.css define --color-marco",
      ],
      [
        "un alias con valor literal",
        bueno.replace(/--color-primary:[^;]+;/, "--color-primary: #5b41f2;"),
        "el alias --color-primary tiene un valor literal",
      ],
      [
        "un alias hacia un token que no está",
        bueno.replace(/--color-primary:[^;]+;/, "--color-primary: var(--color-marco);"),
        "el alias --color-primary apunta a --color-marco",
      ],
      ["falta un alias", bueno.replace(/--color-ring:[^;]+;/, ""), "falta el alias --color-ring"],
      [
        "un bloque .dark",
        `${bueno}\n.dark { --color-fondo: #000; }`,
        "tokens.css tiene un bloque .dark",
      ],
      [
        "una variante dark",
        `${bueno}\n@custom-variant dark (&:is(.dark *));`,
        "tokens.css tiene una variante dark personalizada",
      ],
    ];
    for (const [caso, tokens, mensaje] of casos) {
      const errores = revisarColores(md, tokens, stylesCss());
      expect(errores.join("\n"), caso).toContain(mensaje);
    }
    expect(revisarColores(md, bueno, `${stylesCss()}\n.dark {}`)).toContain(
      "styles.css tiene un bloque .dark",
    );
  });

  it("R1: --radius es el alias de --radius-campo en :root", () => {
    expect(declaraciones(tokensCss(), ":root").get("--radius")).toBe("var(--radius-campo)");
  });
});
