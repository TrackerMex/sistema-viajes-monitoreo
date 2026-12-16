// sistema-de-diseno, R1–R3: tokens.css tiene exactamente los tokens de
// docs/visual-direction.md §3, con sus valores, y reinicia los de Tailwind.
import { describe, expect, it } from "vitest";

import { bloquesDeCss, type BloqueCss } from "../lib/ui/tokens";
import {
  codigos,
  leer,
  pares,
  stylesCss,
  tablaCon,
  tokensCss,
  visualDirection,
} from "./prueba/documento";

function bloque(css: string, cabecera: string): BloqueCss | undefined {
  return bloquesDeCss(css).find((b) => b.cabecera === cabecera);
}

function declaraciones(css: string, cabecera: string): Map<string, string> {
  return new Map(bloque(css, cabecera)?.declaraciones ?? []);
}

/** Todas las declaraciones de unos bloques y sus anidados: [propiedad, valor]. */
function todas(bloques: BloqueCss[], encontradas: [string, string][] = []): [string, string][] {
  for (const b of bloques) {
    encontradas.push(...b.declaraciones);
    todas(b.hijos, encontradas);
  }
  return encontradas;
}

/** Todas las declaraciones de color del archivo, en cualquier bloque. */
function coloresDeclarados(bloques: BloqueCss[]): string[] {
  return todas(bloques)
    .map(([nombre]) => nombre)
    .filter((nombre) => nombre.startsWith("--color-") && !nombre.endsWith("*"));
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

/** La familia que declara el CSS del eje de peso de @fontsource-variable/inter. */
function familiaDeInter(): string {
  const css = leer("web/node_modules/@fontsource-variable/inter/wght.css");
  const familia = /font-family:\s*'([^']+)'/.exec(css)?.[1];
  if (!familia) throw new Error("wght.css de Inter no declara font-family");
  return familia;
}

const GENERICAS = new Set([
  "serif",
  "sans-serif",
  "monospace",
  "cursive",
  "fantasy",
  "system-ui",
  "ui-serif",
  "ui-sans-serif",
  "ui-monospace",
  "ui-rounded",
  "emoji",
  "math",
  "fangsong",
]);

/** El primer valor de una celda («2.5rem (40 px)» → 2.5rem) con el signo menos ASCII. */
function valorDeCelda(celda: string): string {
  return (celda.split("(")[0] ?? "").trim().replaceAll("−", "-");
}

/** R2: la tipografía de tokens.css contra la tabla «Tipografía». */
function revisarTipografia(md: string, tokens: string, familia: string): string[] {
  const errores: string[] = [];
  const tabla = tablaCon(md, ["Token", "Desde 768 px", "Celular"]);
  const theme = declaraciones(tokens, "@theme");
  const celular = new Map(
    todas(bloquesDeCss(tokens).filter((b) => b.cabecera === "@media (width < 48rem)")),
  );

  for (const reinicio of ["--font-*", "--font-weight-*", "--text-*"]) {
    if (theme.get(reinicio) !== "initial") errores.push(`@theme no reinicia ${reinicio}`);
  }
  const fuentes = (theme.get("--font-sans") ?? "").split(",").map((f) => f.trim());
  if (fuentes[0]?.replace(/^["']|["']$/g, "") !== familia) {
    errores.push(`--font-sans no empieza por «${familia}»: ${theme.get("--font-sans")}`);
  }
  for (const generica of fuentes.slice(1)) {
    if (!GENERICAS.has(generica)) errores.push(`--font-sans tiene otra familia: ${generica}`);
  }
  const pesos: [string, string][] = [
    ["--font-weight-normal", "400"],
    ["--font-weight-medium", "500"],
    ["--font-weight-semibold", "600"],
  ];
  for (const [nombre, valor] of pesos) {
    if (theme.get(nombre) !== valor) errores.push(`${nombre} no vale ${valor}`);
  }
  for (const [nombre] of todas(bloquesDeCss(tokens))) {
    if (nombre.startsWith("--font-weight-") && !nombre.endsWith("*")) {
      if (!pesos.some(([permitido]) => permitido === nombre)) {
        errores.push(`peso que la tabla no tiene: ${nombre}`);
      }
    }
  }

  const roles = new Set<string>();
  for (const fila of tabla.filas) {
    const nombre = codigos(fila[0] ?? "")[0] ?? "";
    roles.add(nombre);
    const esperado: [string, string][] = [
      [nombre, valorDeCelda(fila[1] ?? "")],
      [`${nombre}--line-height`, valorDeCelda(fila[3] ?? "")],
      [`${nombre}--letter-spacing`, valorDeCelda(fila[4] ?? "")],
      [`${nombre}--font-weight`, valorDeCelda(fila[5] ?? "")],
    ];
    for (const [propiedad, valor] of esperado) {
      const escrito = theme.get(propiedad);
      if (escrito === undefined) errores.push(`falta ${propiedad}`);
      else if (escrito !== valor)
        errores.push(`${propiedad} vale ${escrito}, la tabla dice ${valor}`);
    }
    const enCelular = valorDeCelda(fila[2] ?? "");
    if (enCelular !== valorDeCelda(fila[1] ?? "")) {
      const escrito = celular.get(nombre);
      if (escrito !== enCelular) {
        errores.push(`${nombre} en celular vale ${escrito}, la tabla dice ${enCelular}`);
      }
    }
  }
  for (const [nombre, valor] of todas(bloquesDeCss(tokens))) {
    if (!nombre.startsWith("--text-") || nombre.endsWith("*")) continue;
    if (/clamp\(|\d(vw|vh)\b/.test(valor)) errores.push(`${nombre} es fluido: ${valor}`);
    const rol = nombre.replace(/--(line-height|letter-spacing|font-weight)$/, "");
    if (!roles.has(rol)) errores.push(`tokens.css define ${nombre}, que la tabla no tiene`);
  }
  return errores;
}

describe("R2: la tipografía es solo de tokens: Inter, tres pesos y ocho roles", () => {
  it("R2: tokens.css tiene la familia de Inter, los pesos y cada rol con su valor de celular", () => {
    expect(revisarTipografia(visualDirection(), tokensCss(), familiaDeInter())).toEqual([]);
  });

  it("R2: la revisión detecta un valor distinto, un rol que falta y un tamaño fluido", () => {
    const md = visualDirection();
    const bueno = tokensCss();
    const familia = familiaDeInter();
    const casos: [string, string, string][] = [
      [
        "un valor distinto",
        bueno.replace(/--text-cuerpo:[^;]+;/, "--text-cuerpo: 0.9rem;"),
        "--text-cuerpo vale 0.9rem",
      ],
      ["un rol que falta", bueno.replace(/--text-kpi:[^;]+;/, ""), "falta --text-kpi"],
      [
        "un tamaño fluido",
        bueno.replace(/--text-hora:[^;]+;/, "--text-hora: clamp(1rem, 2vw, 2rem);"),
        "--text-hora es fluido",
      ],
      [
        "un peso de más",
        bueno.replace("@theme {", "@theme {\n  --font-weight-bold: 700;"),
        "peso que la tabla no tiene: --font-weight-bold",
      ],
    ];
    for (const [caso, tokens, mensaje] of casos) {
      expect(revisarTipografia(md, tokens, familia).join("\n"), caso).toContain(mensaje);
    }
  });
});

/** Las declaraciones de un bloque, buscado en cualquier nivel. */
function declaracionesEn(bloques: BloqueCss[], cabecera: string): Map<string, string> | undefined {
  for (const b of bloques) {
    if (b.cabecera === cabecera) return new Map(b.declaraciones);
    const hallado = declaracionesEn(b.hijos, cabecera);
    if (hallado) return hallado;
  }
  return undefined;
}

/** R3: espaciado, radios, sombras, ancho, marco, movimiento, foco e íconos. */
function revisarForma(md: string, tokens: string): string[] {
  const errores: string[] = [];
  const bloques = bloquesDeCss(tokens);
  const theme = declaraciones(tokens, "@theme");
  const reinicios = [
    "--radius-*",
    "--shadow-*",
    "--inset-shadow-*",
    "--drop-shadow-*",
    "--text-shadow-*",
  ];
  for (const reinicio of reinicios) {
    if (theme.get(reinicio) !== "initial") errores.push(`@theme no reinicia ${reinicio}`);
  }
  const exactos: [string, string][] = [
    ["--spacing", "0.25rem"],
    ["--container-pagina", "110rem"],
    ["--spacing-riel", "5rem"],
    ["--spacing-barra-inferior", "4rem"],
    ["--default-transition-duration", "150ms"],
  ];
  for (const [nombre, valor] of exactos) {
    if (theme.get(nombre) !== valor)
      errores.push(`${nombre} vale ${theme.get(nombre)}, no ${valor}`);
  }
  const curva = theme.get("--default-transition-timing-function");
  if (curva !== "var(--ease-out)" && curva !== "cubic-bezier(0, 0, 0.2, 1)") {
    errores.push(`la transición por defecto no es ease-out: ${curva}`);
  }
  for (const [prefijo, cuales] of [
    ["--radius-", "radios"],
    ["--shadow-", "sombras"],
  ] as const) {
    const tabla = new Map(pares(tablaCon(md, ["Token", "Valor", "Uso"], prefijo)));
    for (const [nombre, valor] of tabla) {
      if (theme.get(nombre) !== valor) {
        errores.push(`${nombre} vale ${theme.get(nombre)}, la tabla de ${cuales} dice ${valor}`);
      }
    }
    for (const [nombre] of todas(bloques)) {
      if (nombre.startsWith(prefijo) && !nombre.endsWith("*") && !tabla.has(nombre)) {
        errores.push(`tokens.css define ${nombre}, que la tabla de ${cuales} no tiene`);
      }
    }
  }
  for (const utilidad of ["@utility relleno-barra-inferior", "@utility barra-segura"]) {
    const valores = [...(declaracionesEn(bloques, utilidad)?.values() ?? [])].join(" ");
    if (!valores.includes("env(safe-area-inset-bottom)")) {
      errores.push(`${utilidad} no suma el área segura`);
    }
  }
  const margen = declaracionesEn(bloques, "@utility margen-barra-inferior")?.get(
    "scroll-margin-bottom",
  );
  if (
    !margen?.includes("var(--spacing-barra-inferior)") ||
    !margen.includes("env(safe-area-inset-bottom)")
  ) {
    errores.push("El foco en celular puede quedar detrás de la barra inferior");
  }
  const foco = declaracionesEn(bloques, "@utility foco");
  if (foco?.get("outline") !== "2px solid var(--color-acento)") {
    errores.push(`la utilidad foco no es un contorno de 2 px en acento: ${foco?.get("outline")}`);
  }
  if (foco?.get("outline-offset") !== "2px") errores.push("la utilidad foco no se separa 2 px");
  if (declaracionesEn(bloques, ".lucide")?.get("stroke-width") !== "1.75") {
    errores.push("los íconos de Lucide no tienen trazo de 1.75");
  }
  return errores;
}

describe("R3: espaciado, marco, radios, sombras, ancho, movimiento, foco y trazo de íconos", () => {
  it("R3: tokens.css tiene la escala, las medidas del marco y las utilidades de visual-direction", () => {
    expect(revisarForma(visualDirection(), tokensCss())).toEqual([]);
  });

  it("R3: la revisión detecta un radio de más, una sombra distinta y un foco sin separar", () => {
    const md = visualDirection();
    const bueno = tokensCss();
    const casos: [string, string, string][] = [
      [
        "un radio de más",
        bueno.replace("@theme {", "@theme {\n  --radius-marco: 28px;"),
        "tokens.css define --radius-marco",
      ],
      [
        "una sombra distinta",
        bueno.replace(/--shadow-modal:[^;]+;/, "--shadow-modal: 0 1px 2px black;"),
        "--shadow-modal vale 0 1px 2px black",
      ],
      [
        "un foco sin separar",
        bueno.replace(/outline-offset: 2px;/, "outline-offset: 0;"),
        "la utilidad foco no se separa 2 px",
      ],
    ];
    for (const [caso, tokens, mensaje] of casos) {
      expect(revisarForma(md, tokens).join("\n"), caso).toContain(mensaje);
    }
  });
});
