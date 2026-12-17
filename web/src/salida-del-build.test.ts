// sistema-de-diseno: lo que tiene que estar (y lo que no) en la salida de
// `vite build`. Inter servida desde la salida (R5), su licencia (R6), el logo
// con el favicon (R43), la muestra fuera (R36) y el presupuesto del bundle
// principal, sin Clerk (R32).
import { existsSync } from "node:fs";
import { mkdtemp, readdir, readFile, rm } from "node:fs/promises";
import { tmpdir } from "node:os";
import { join, relative } from "node:path";

import { build } from "vite";
import { afterAll, beforeAll, describe, expect, it } from "vitest";

import { RAIZ, WEB } from "./styles/prueba/documento";

let salida = "";

/** Un chunk de JavaScript de la salida, con los módulos que lleva. */
interface Trozo {
  archivo: string;
  esEntrada: boolean;
  importa: string[];
  modulos: string[];
  bytes: number;
}
let trozos: Trozo[] = [];

async function archivos(carpeta: string): Promise<string[]> {
  const entradas = await readdir(carpeta, { recursive: true, withFileTypes: true });
  return entradas.filter((e) => e.isFile()).map((e) => join(e.parentPath, e.name));
}

beforeAll(async () => {
  salida = await mkdtemp(join(tmpdir(), "tracker-web-salida-"));
  const antes = { ...process.env };
  process.env["NODE_ENV"] = "production";
  try {
    const resultado = await build({
      root: WEB,
      mode: "production",
      configFile: join(WEB, "vite.config.ts"),
      logLevel: "silent",
      build: { outDir: salida, emptyOutDir: true },
    });
    const salidas = Array.isArray(resultado) ? resultado : [resultado];
    trozos = salidas.flatMap((r) =>
      "output" in r
        ? r.output.flatMap((o) =>
            o.type === "chunk"
              ? [
                  {
                    archivo: o.fileName,
                    esEntrada: o.isEntry,
                    importa: o.imports,
                    modulos: o.moduleIds,
                    bytes: Buffer.byteLength(o.code),
                  },
                ]
              : [],
          )
        : [],
    );
  } finally {
    process.env = antes;
  }
}, 180_000);

afterAll(async () => {
  if (salida) await rm(salida, { recursive: true, force: true });
});

async function cssDeLaSalida(): Promise<string> {
  const css = (await archivos(join(salida, "assets"))).filter((a) => a.endsWith(".css"));
  const textos = await Promise.all(css.map((a) => readFile(a, "utf8")));
  return textos.join("\n");
}

const PROPIEDAD = (bloque: string, nombre: string) =>
  new RegExp(`${nombre}\\s*:\\s*([^;}]+)`).exec(bloque)?.[1]?.trim();

/** Los problemas de los @font-face de Inter en el CSS construido (R5). */
function revisarInter(css: string, familia: string, existe: (ruta: string) => boolean): string[] {
  const errores: string[] = [];
  const caras = [...css.matchAll(/@font-face\s*\{([^}]*)\}/g)]
    .map(([, cuerpo = ""]) => cuerpo)
    .filter((cuerpo) => PROPIEDAD(cuerpo, "font-family")?.replace(/["']/g, "") === familia);
  if (caras.length === 0) errores.push(`no hay @font-face de ${familia}`);
  for (const cara of caras) {
    const urls = [...cara.matchAll(/url\(\s*["']?([^"')]+)["']?\s*\)/g)].map(([, u = ""]) => u);
    if (urls.length === 0) errores.push("un @font-face no tiene url()");
    for (const url of urls) {
      if (/^[a-z]+:/i.test(url) || url.startsWith("//")) {
        errores.push(`${url} no es del mismo origen`);
      } else if (!url.endsWith(".woff2")) {
        errores.push(`${url} no es .woff2`);
      } else if (!url.startsWith("/assets/") || !existe(url)) {
        errores.push(`${url} no está en dist/assets/`);
      }
    }
    if (PROPIEDAD(cara, "font-display") !== "swap") errores.push("font-display no es swap");
    const pesos = (PROPIEDAD(cara, "font-weight") ?? "").split(/\s+/).map(Number);
    const [desde = NaN, hasta = desde] = pesos;
    if (!(desde <= 400 && hasta >= 600)) {
      errores.push(`el rango de pesos ${pesos.join(" ")} no cubre de 400 a 600`);
    }
  }
  const fontSans = PROPIEDAD(css, "--font-sans")?.replace(/["']/g, "");
  if (!fontSans?.startsWith(familia)) errores.push(`--font-sans es ${fontSans}`);
  return errores;
}

describe("salida del build", () => {
  it("R5: los @font-face de Inter apuntan a .woff2 de dist/assets/, swap y pesos de 400 a 600", async () => {
    const css = await cssDeLaSalida();
    const errores = revisarInter(css, "Inter Variable", (url) => existsSync(join(salida, url)));
    expect(errores).toEqual([]);
  });

  it("R5: ningún archivo de la salida menciona otro origen de fuentes", async () => {
    const menciones: string[] = [];
    for (const archivo of await archivos(salida)) {
      if (/\.(woff2|webp|png|txt)$/.test(archivo)) continue;
      const texto = await readFile(archivo, "utf8");
      for (const origen of ["fonts.googleapis.com", "fonts.gstatic.com"]) {
        if (texto.includes(origen)) menciones.push(`${relative(salida, archivo)}: ${origen}`);
      }
    }
    expect(menciones).toEqual([]);
  });

  it("R5: la revisión detecta una fuente remota, un formato distinto y otra familia", () => {
    const cara = (src: string, extra = "font-display:swap;font-weight:100 900") =>
      `@font-face{font-family:"Inter Variable";src:url(${src}) format("woff2");${extra}}`;
    const existe = (url: string) => url === "/assets/inter-latin.woff2";
    const bien = `${cara("/assets/inter-latin.woff2")}:root{--font-sans:"Inter Variable", sans-serif}`;
    expect(revisarInter(bien, "Inter Variable", existe)).toEqual([]);
    expect(
      revisarInter(
        cara("https://fonts.gstatic.com/s/inter.woff2") +
          cara("/assets/inter.woff") +
          cara("/assets/otra.woff2", "font-display:block;font-weight:500") +
          ":root{--font-sans:Figtree, sans-serif}",
        "Inter Variable",
        existe,
      ),
    ).toEqual([
      "https://fonts.gstatic.com/s/inter.woff2 no es del mismo origen",
      "/assets/inter.woff no es .woff2",
      "/assets/otra.woff2 no está en dist/assets/",
      "font-display no es swap",
      "el rango de pesos 500 no cubre de 400 a 600",
      "--font-sans es Figtree, sans-serif",
    ]);
  });

  it("R6: dist/licencias/inter-OFL.txt es la licencia OFL 1.1 del paquete instalado", async () => {
    const ruta = join(salida, "licencias/inter-OFL.txt");
    expect(existsSync(ruta), "falta dist/licencias/inter-OFL.txt").toBe(true);
    const enSalida = await readFile(ruta, "utf8");
    const delPaquete = await readFile(
      join(WEB, "node_modules/@fontsource-variable/inter/LICENSE"),
      "utf8",
    );
    expect(enSalida).toBe(delPaquete);
    expect(enSalida).toContain("SIL OPEN FONT LICENSE Version 1.1");
  });

  it("R43: el logo está en dist/marca/ idéntico al del prototipo e index.html lo declara como ícono", async () => {
    const ruta = join(salida, "marca/tracker.svg");
    expect(existsSync(ruta), "falta dist/marca/tracker.svg").toBe(true);
    const prototipo = await readFile(
      join(RAIZ, "docs/referencia/prototipo/web/assets/tracker.svg"),
    );
    expect((await readFile(ruta)).equals(prototipo)).toBe(true);
    expect((await readFile(join(WEB, "public/marca/tracker.svg"))).equals(prototipo)).toBe(true);
    const html = await readFile(join(salida, "index.html"), "utf8");
    expect(html).toMatch(
      /<link rel="icon" type="image\/svg\+xml" href="\/marca\/tracker\.svg"\s*\/?>/,
    );
  });

  it("R36: la muestra no llega a la salida: ni muestra.html ni chunks con módulos de src/muestra/", async () => {
    expect(trozos.length).toBeGreaterThan(0);
    const nombres = (await archivos(salida)).map((a) => relative(salida, a));
    expect(nombres.filter((n) => n.includes("muestra"))).toEqual([]);
    const conMuestra = trozos.flatMap((t) =>
      t.modulos.filter((m) => m.includes("/src/muestra/")).map((m) => `${t.archivo}: ${m}`),
    );
    expect(conMuestra).toEqual([]);
  });
});

/** Límite del bundle principal (R32): el aviso de Vite, sobre el código minificado. */
const PRESUPUESTO = 500_000;

/** El chunk de entrada de index.html y los que importa de forma estática, sin repetir. */
export function bundlePrincipal(lista: Trozo[]): Trozo[] {
  const porArchivo = new Map(lista.map((t) => [t.archivo, t]));
  const vistos = new Set<string>();
  const pendientes = lista.filter((t) => t.esEntrada).map((t) => t.archivo);
  for (let archivo = pendientes.pop(); archivo; archivo = pendientes.pop()) {
    if (vistos.has(archivo)) continue;
    vistos.add(archivo);
    pendientes.push(...(porArchivo.get(archivo)?.importa ?? []));
  }
  return lista.filter((t) => vistos.has(t.archivo));
}

/** Lo que incumple R32, en palabras: tamaño, módulos de Clerk y el chunk aparte que falta. */
export function revisarPresupuesto(lista: Trozo[]): string[] {
  const principal = bundlePrincipal(lista);
  const bytes = principal.reduce((suma, t) => suma + t.bytes, 0);
  const deClerk = principal.flatMap((t) => t.modulos.filter((m) => m.includes("/@clerk/")));
  const aparte = lista.some(
    (t) => !principal.includes(t) && t.modulos.some((m) => m.includes("/@clerk/react/")),
  );
  return [
    ...(bytes > PRESUPUESTO
      ? [`el bundle principal pesa ${bytes} bytes (límite ${PRESUPUESTO})`]
      : []),
    ...deClerk.map((m) => `el bundle principal tiene ${m}`),
    ...(aparte ? [] : ["ningún chunk aparte tiene @clerk/react"]),
  ];
}

describe("R18 (19, correccion-4/H1): el HTML de entrada no pide el paquete de Clerk", () => {
  it("correccion-4/H1: index.html (el que sirve /s/<token>) no referencia el chunk de Clerk", async () => {
    const html = await readFile(join(salida, "index.html"), "utf8");
    const deClerk = trozos.filter((t) => t.modulos.some((m) => m.includes("/@clerk/")));
    expect(deClerk.length).toBeGreaterThan(0);
    for (const trozo of deClerk) {
      expect(html).not.toContain(trozo.archivo);
    }
    expect(html).not.toContain("@clerk");
    // Y el chunk de entrada no lo importa de forma estática: Clerk solo
    // llega si la ruta no es la pública (carga perezosa en Aplicacion).
    const principal = bundlePrincipal(trozos);
    for (const trozo of principal) {
      expect(trozo.modulos.some((m) => m.includes("/@clerk/"))).toBe(false);
    }
  });
});

describe("R32: presupuesto del bundle principal", () => {
  it("R32: el bundle principal pesa 500 000 bytes como máximo, sin Clerk, y Clerk va en otro chunk", () => {
    expect(bundlePrincipal(trozos).length).toBeGreaterThan(0);
    expect(revisarPresupuesto(trozos)).toEqual([]);
  });

  it("R32: la revisión dice el tamaño, los módulos de Clerk y si falta el chunk aparte", () => {
    const trozo = (archivo: string, cambios: Partial<Trozo>): Trozo => ({
      archivo,
      esEntrada: false,
      importa: [],
      modulos: [],
      bytes: 1,
      ...cambios,
    });
    const clerk = "/w/node_modules/.pnpm/@clerk+react@6/node_modules/@clerk/react/dist/index.mjs";
    expect(
      revisarPresupuesto([
        trozo("index.js", { esEntrada: true, importa: ["vendor.js"], bytes: 400_000 }),
        trozo("vendor.js", { modulos: [clerk], bytes: 100_001 }),
        trozo("entrar.js", { importa: ["vendor.js"] }),
      ]),
    ).toEqual([
      "el bundle principal pesa 500001 bytes (límite 500000)",
      `el bundle principal tiene ${clerk}`,
      "ningún chunk aparte tiene @clerk/react",
    ]);
    expect(
      revisarPresupuesto([
        trozo("index.js", { esEntrada: true, bytes: 500_000 }),
        trozo("con-clerk.js", { modulos: [clerk] }),
      ]),
    ).toEqual([]);
  });

  it("X2: el bundle principal no contiene DialogoInterno ni shadcn/dialog, y van en un chunk aparte", () => {
    const principal = bundlePrincipal(trozos);
    expect(principal.length).toBeGreaterThan(0);
    for (const trozo of principal) {
      expect(trozo.modulos.some((m) => m.includes("DialogoInterno"))).toBe(false);
      expect(trozo.modulos.some((m) => m.includes("shadcn/dialog"))).toBe(false);
    }
    const chunkDialogo = trozos.find(
      (t) => !principal.includes(t) && t.modulos.some((m) => m.includes("DialogoInterno")),
    );
    expect(chunkDialogo).toBeDefined();
    expect(chunkDialogo?.modulos.some((m) => m.includes("shadcn/dialog"))).toBe(true);
  });
});
