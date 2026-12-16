// sistema-de-diseno, R4: ningún color, fuente, tamaño, peso, radio, sombra ni
// espaciado fuera de tokens.css; el lima solo en el logo.
import { existsSync, readdirSync, readFileSync } from "node:fs";
import { join, relative } from "node:path";

import { describe, expect, it } from "vitest";

import { leerTokens } from "../lib/ui/tokens";
import { WEB, tokensCss } from "./prueba/documento";
import { buscarLima, buscarValoresSueltos, type Contexto } from "./valores-sueltos";

// Armado al correr: este archivo tampoco puede llevar el lima escrito.
const LIMA = ["C2", "F6", "49"].join("");

function contextoReal(): Contexto {
  const tokens = leerTokens(tokensCss());
  return {
    definidas: new Set(Object.keys(tokens)),
    espaciadosConNombre: Object.keys(tokens)
      .filter((n) => n.startsWith("--spacing-"))
      .map((n) => n.slice("--spacing-".length)),
  };
}

function archivos(carpeta: string): string[] {
  if (!existsSync(carpeta)) return [];
  return readdirSync(carpeta, { recursive: true, withFileTypes: true })
    .filter((e) => e.isFile())
    .map((e) => join(e.parentPath, e.name));
}

const htmlDeWeb = () =>
  readdirSync(WEB, { withFileTypes: true })
    .filter((e) => e.isFile() && e.name.endsWith(".html"))
    .map((e) => join(WEB, e.name));

/** Lo que recorre la búsqueda de valores sueltos (R4). */
function recorridos(): string[] {
  return [...archivos(join(WEB, "src")), ...htmlDeWeb()].filter((ruta) => {
    const nombre = relative(WEB, ruta);
    if (!/\.(ts|tsx|css|html)$/.test(nombre)) return false;
    if (/\.test\.tsx?$/.test(nombre)) return false;
    return (
      nombre !== "src/styles/tokens.css" &&
      nombre !== "src/routeTree.gen.ts" &&
      !nombre.startsWith("src/lib/auth/prueba/")
    );
  });
}

describe("R4: valores sueltos fuera de tokens.css", () => {
  it("R4: ningún archivo de web/src ni .html de web/ tiene un valor suelto", () => {
    const contexto = contextoReal();
    const hallazgos = recorridos().flatMap((ruta) =>
      buscarValoresSueltos(relative(WEB, ruta), readFileSync(ruta, "utf8"), contexto),
    );
    expect(hallazgos).toEqual([]);
  });

  it("R4: el lima del logo solo está en web/public/marca/tracker.svg", () => {
    const todos = [...archivos(join(WEB, "src")), ...archivos(join(WEB, "public")), ...htmlDeWeb()];
    const hallazgos = todos
      .filter((ruta) => /\.(ts|tsx|css|html|svg|json)$/.test(ruta))
      .flatMap((ruta) => buscarLima(relative(WEB, ruta), readFileSync(ruta, "utf8")));
    expect(hallazgos).toEqual([]);
  });

  const contexto: Contexto = {
    definidas: new Set(["--color-acento", "--color-fondo", "--text-cuerpo", "--radius-campo"]),
    espaciadosConNombre: ["riel", "barra-inferior"],
  };
  const prohibidos: [string, string][] = [
    ['className="bg-[#fff]"', "bg-[#fff]"],
    ['className="rounded-[10px]"', "rounded-[10px]"],
    ['className="text-[13px] p-[13px]"', "text-[13px]"],
    ['className="max-w-[1770px]"', "max-w-[1770px]"],
    ['className="w-[calc(100%-[2px])]"', "w-[calc(100%-[2px])]"],
    ['className="[color:red]"', "[color:red]"],
    ["const c = '#5B41F2';", "#5B41F2"],
    ["const c = 'rgb(0 0 0)';", "rgb("],
    ["const c = 'oklch(0.5 0.1 20)';", "oklch("],
    ["const c = 'color-mix(in srgb, red, blue)';", "color-mix("],
    ['className="bg-red-500"', "bg-red-500"],
    ['className="text-white"', "text-white"],
    ['className="rounded-lg"', "rounded-lg"],
    ['className="rounded"', "rounded"],
    ['className="rounded-full"', "rounded-full"],
    ['className="rounded-t-md"', "rounded-t-md"],
    ['className="text-sm"', "text-sm"],
    ['className="font-bold"', "font-bold"],
    ['className="font-serif"', "font-serif"],
    ['className="shadow-md"', "shadow-md"],
    ['className="shadow"', "shadow"],
    ['className="drop-shadow-sm"', "drop-shadow-sm"],
    ['className="bg-primary/90"', "bg-primary/90"],
    ['className="bg-acento/10"', "bg-acento/10"],
    ['className="ring-ring/50"', "ring-ring/50"],
    ['className="dark:bg-tarjeta"', "dark:"],
    ['className="p-7"', "p-7"],
    ['className="gap-1.5"', "gap-1.5"],
    ['className="-mt-10"', "-mt-10"],
    ['className="space-y-12"', "space-y-12"],
    ['className="mx-px"', "mx-px"],
    ["fondo: 'var(--color-marco)'", "var(--color-marco)"],
    ["tamano: 'var(--text-gigante)'", "var(--text-gigante)"],
    ["<p style={{ color: 'red' }} />", "style"],
    ["<p style={{ fontSize: 12 }} />", "style"],
    ['<p style="border-radius: 4px"></p>', "style"],
  ];
  const permitidos = [
    'className="text-acento rounded-pildora gap-5 min-h-11 w-0.75 md:pl-riel"',
    'className="[&>svg]:size-5 data-[starting-style]:opacity-0 aria-[invalid=true]:border-retraso"',
    'className="has-data-[icon=inline-start]:pl-4 group-data-[open]:bg-control"',
    'className="has-[[aria-invalid=true]]:border-retraso has-[[data-slot=x]:focus-visible]:foco"',
    'className="[&_[data-slot=input-group-control]]:focus-visible:outline-none"',
    'className="group-data-[disabled=true]/field:text-texto-tenue"',
    'className="bg-tarjeta-acento text-left text-cuerpo font-semibold shadow-none mx-auto -mt-2"',
    'className="p-0 px-4 py-8 gap-x-3 me-auto relleno-barra-inferior h-barra-inferior"',
    '<a href="#contenido">Ir al contenido</a>',
    "const fondo = 'var(--color-acento)'; const t = 'var(--text-cuerpo)';",
    "<div style={{ width: `${avance}%`, transform: 'translateX(2px)' }} />",
    "const indice: { [nombre: string]: number } = {};",
  ];

  it("R4: la búsqueda detecta cada caso prohibido con archivo, línea y valor", () => {
    for (const [linea, valor] of prohibidos) {
      const texto = `// línea de relleno\n${linea}\n`;
      const hallazgos = buscarValoresSueltos("src/ejemplo.tsx", texto, contexto);
      expect(hallazgos.length, `no detectó ${linea}`).toBeGreaterThan(0);
      expect(hallazgos.join("\n"), linea).toContain(`src/ejemplo.tsx:2: ${valor}`);
    }
  });

  it("R4: la búsqueda deja pasar los casos permitidos parecidos", () => {
    for (const linea of permitidos) {
      expect(buscarValoresSueltos("src/ejemplo.tsx", linea, contexto), linea).toEqual([]);
    }
  });

  it("R4: el lima se detecta fuera del logo, sin distinguir mayúsculas", () => {
    expect(buscarLima("src/Logo.tsx", `const lima = "#${LIMA.toLowerCase()}";`)).toEqual([
      `src/Logo.tsx:1: ${LIMA.toLowerCase()} (el lima solo vive en public/marca/tracker.svg)`,
    ]);
    expect(buscarLima("public/marca/tracker.svg", `<circle fill="#${LIMA}" />`)).toEqual([]);
  });
});
