// sistema-de-diseno, R37: los componentes de shadcn se quedan en
// lib/ui/shadcn/. Solo lib/ui los importa y sus clases semánticas (bg-primary…)
// no salen de esa carpeta; components.json usa Base UI, Lucide y solo el
// registro oficial.
import { readdirSync, readFileSync } from "node:fs";
import { dirname, join, relative, resolve } from "node:path";

import { describe, expect, it } from "vitest";

import { WEB } from "../../styles/prueba/documento";

const SRC = join(WEB, "src");
const UI = join(SRC, "lib/ui");
const SHADCN = join(UI, "shadcn");

/** R37: lo que components.json tiene que declarar. */
function revisarComponentsJson(texto: string | undefined): string[] {
  if (texto === undefined) return ["web/components.json no existe"];
  const config = JSON.parse(texto) as Record<string, unknown>;
  const aliases = (config["aliases"] ?? {}) as Record<string, unknown>;
  const registros = config["registries"] as Record<string, unknown> | undefined;
  const errores: string[] = [];
  const base = config["base"];
  const estilo = config["style"];
  if (base !== "base" && !(typeof estilo === "string" && estilo.startsWith("base-"))) {
    errores.push(`no declara Base UI (base: ${String(base)}, style: ${String(estilo)})`);
  }
  if (config["iconLibrary"] !== "lucide") {
    errores.push(`iconLibrary es ${String(config["iconLibrary"])}, no lucide`);
  }
  if (config["rsc"] !== false) errores.push("rsc no es false");
  if (aliases["ui"] !== "@/lib/ui/shadcn") errores.push(`el alias ui es ${String(aliases["ui"])}`);
  if (aliases["utils"] !== "@/lib/utils") {
    errores.push(`el alias utils es ${String(aliases["utils"])}`);
  }
  for (const nombre of Object.keys(registros ?? {})) {
    errores.push(`declara el registro ${nombre}: solo vale el oficial, que no se declara`);
  }
  return errores;
}

const UTILIDAD_DE_COLOR =
  "(?:bg|text|border|outline|ring|fill|stroke|divide|placeholder|caret|decoration|from|via|to|shadow)";
const SEMANTICO =
  "(?:primary|secondary|muted|accent|destructive|background|foreground|card|popover|border|input|ring)(?:-foreground)?";
const CLASE_SEMANTICA = new RegExp(`(?<![\\w-])${UTILIDAD_DE_COLOR}-${SEMANTICO}(?![\\w-])`, "g");
const IMPORTACION = /(?:from\s+|import\s*\(\s*)["']([^"']+)["']/g;

/** R37: clases semánticas de shadcn e importaciones de lib/ui/shadcn/ fuera de su lugar. */
function revisarArchivo(ruta: string, texto: string): string[] {
  const errores: string[] = [];
  const nombre = relative(WEB, ruta);
  const enShadcn = ruta.startsWith(SHADCN + "/");
  const enUi = ruta.startsWith(UI + "/");
  texto.split("\n").forEach((linea, i) => {
    if (!enShadcn) {
      for (const clase of linea.matchAll(CLASE_SEMANTICA)) {
        errores.push(`${nombre}:${i + 1}: clase semántica de shadcn ${clase[0]}`);
      }
    }
    if (!enUi) {
      for (const [, destino = ""] of linea.matchAll(IMPORTACION)) {
        const absoluto = destino.startsWith("@/")
          ? join(SRC, destino.slice(2))
          : destino.startsWith(".")
            ? resolve(dirname(ruta), destino)
            : "";
        if (absoluto === SHADCN || absoluto.startsWith(SHADCN + "/")) {
          errores.push(
            `${nombre}:${i + 1}: importa ${destino}; solo lib/ui importa de lib/ui/shadcn/`,
          );
        }
      }
    }
  });
  return errores;
}

function archivosDeSrc(): string[] {
  return readdirSync(SRC, { recursive: true, withFileTypes: true })
    .filter((e) => e.isFile() && /\.(ts|tsx)$/.test(e.name) && !/\.test\.tsx?$/.test(e.name))
    .map((e) => join(e.parentPath, e.name));
}

function leerSiExiste(ruta: string): string | undefined {
  try {
    return readFileSync(ruta, "utf8");
  } catch {
    return undefined;
  }
}

describe("R37: límites de shadcn", () => {
  it("R37: web/components.json declara Base UI, Lucide, sin RSC, los alias y sin registros", () => {
    expect(revisarComponentsJson(leerSiExiste(join(WEB, "components.json")))).toEqual([]);
  });

  it("R37: ninguna clase semántica de shadcn ni importación de lib/ui/shadcn/ sale de su lugar", () => {
    const errores = archivosDeSrc().flatMap((ruta) =>
      revisarArchivo(ruta, readFileSync(ruta, "utf8")),
    );
    expect(errores).toEqual([]);
  });

  it("R37: la revisión detecta cada caso prohibido y deja pasar los permitidos", () => {
    // Lo que escribe `shadcn init --preset maia` antes de ajustarlo.
    const delCli = JSON.stringify({
      style: "base-maia",
      rsc: false,
      iconLibrary: "hugeicons",
      aliases: { ui: "@/components/ui", utils: "@/lib/utils" },
      registries: { "@comunidad": "https://ejemplo.invalid/r/{name}.json" },
    });
    expect(revisarComponentsJson(delCli)).toEqual([
      "iconLibrary es hugeicons, no lucide",
      "el alias ui es @/components/ui",
      "declara el registro @comunidad: solo vale el oficial, que no se declara",
    ]);
    expect(revisarComponentsJson(JSON.stringify({ style: "radix-maia" }))[0]).toContain(
      "no declara Base UI",
    );
    expect(revisarComponentsJson(undefined)).toEqual(["web/components.json no existe"]);

    const pantalla = join(SRC, "routes/ejemplo.tsx");
    const prohibido = [
      'import { Button } from "@/lib/ui/shadcn/button";',
      'import { Badge } from "../lib/ui/shadcn/badge";',
      '<p className="text-muted-foreground hover:bg-primary ring-ring/50 border-input" />',
    ].join("\n");
    expect(revisarArchivo(pantalla, prohibido)).toEqual([
      "src/routes/ejemplo.tsx:1: importa @/lib/ui/shadcn/button; solo lib/ui importa de lib/ui/shadcn/",
      "src/routes/ejemplo.tsx:2: importa ../lib/ui/shadcn/badge; solo lib/ui importa de lib/ui/shadcn/",
      "src/routes/ejemplo.tsx:3: clase semántica de shadcn text-muted-foreground",
      "src/routes/ejemplo.tsx:3: clase semántica de shadcn bg-primary",
      "src/routes/ejemplo.tsx:3: clase semántica de shadcn ring-ring",
      "src/routes/ejemplo.tsx:3: clase semántica de shadcn border-input",
    ]);
    const permitido =
      'import { Boton } from "../lib/ui/Boton";\n<p className="text-left bg-tarjeta border-borde-control text-texto" />';
    expect(revisarArchivo(pantalla, permitido)).toEqual([]);
    expect(
      revisarArchivo(join(UI, "Boton.tsx"), 'import { Button } from "./shadcn/button";'),
    ).toEqual([]);
    expect(revisarArchivo(join(SHADCN, "button.tsx"), 'const c = "bg-primary";')).toEqual([]);
  });
});
